//! When each country votes, when who won takes office, and when its fiscal year starts (SIM-04).
//!
//! The rules are data. They are written in a short notation, such as `4@2026 oct sun1`: every four years counting from 2026, on the first
//! Sunday of October.

use std::str::FromStr;

use crate::codec;
use crate::codec::{Decode, DecodeError, Encode, Reader, Writer};
use crate::date::{Date, Weekday, days_in_month};

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
const WEEKDAYS: [(&str, Weekday); 7] = [
    ("mon", Weekday::Monday),
    ("tue", Weekday::Tuesday),
    ("wed", Weekday::Wednesday),
    ("thu", Weekday::Thursday),
    ("fri", Weekday::Friday),
    ("sat", Weekday::Saturday),
    ("sun", Weekday::Sunday),
];

/// A day inside any year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// 1 January. A day the month does not have means its last day.
    Fixed { month: u8, day: u8 },
    /// The first Sunday of October; with `after`, the first one later than that day of the month. Zero as `nth` is the last.
    Weekday { month: u8, weekday: u8, nth: u8, after: u8 },
}

impl Moment {
    pub fn in_year(self, year: i32) -> Date {
        match self {
            Self::Fixed { month, day } => {
                Date::new(year, month, day.min(days_in_month(year, month))).unwrap_or(Date::from_days(0))
            }
            Self::Weekday { month, weekday, nth, after } => {
                let wanted = i32::from(weekday);
                let of = |day: Date| day.weekday() as i32;
                if nth == 0 {
                    let last = Date::new(year, month, days_in_month(year, month)).unwrap_or(Date::from_days(0));
                    return last.plus_days(-(of(last) - wanted).rem_euclid(7));
                }
                let from = Date::new(year, month, 1).unwrap_or(Date::from_days(0)).plus_days(i32::from(after));
                from.plus_days((wanted - of(from)).rem_euclid(7) + 7 * (i32::from(nth) - 1))
            }
        }
    }
}

/// `jan 1`, `oct sun1`, `nov tue1>1` (the first Tuesday after the 1st) or `may sun-1` (the last Sunday).
impl FromStr for Moment {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let wrong = || format!("“{text}” is not a day of the year. Write “jan 1” or “oct sun1”.");
        let (month, day) = text.trim().split_once(' ').ok_or_else(wrong)?;
        let month = MONTHS.iter().position(|&m| m == month).ok_or_else(wrong)? as u8 + 1;
        if let Ok(day) = day.parse::<u8>() {
            return if (1..=31).contains(&day) { Ok(Self::Fixed { month, day }) } else { Err(wrong()) };
        }
        let (day, after) = match day.split_once('>') {
            Some((day, after)) => (day, after.parse::<u8>().map_err(|_| wrong())?),
            None => (day, 0),
        };
        let weekday = WEEKDAYS.iter().position(|(name, _)| day.starts_with(name)).ok_or_else(wrong)?;
        let nth = match &day[3..] {
            "-1" => 0,
            nth => nth.parse::<u8>().map_err(|_| wrong())?,
        };
        let real = if nth == 0 { day.ends_with("-1") && after == 0 } else { nth <= 4 && after <= 21 };
        if real { Ok(Self::Weekday { month, weekday: weekday as u8, nth, after }) } else { Err(wrong()) }
    }
}

/// Something that repeats after a number of years.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cycle {
    pub every: u8,
    pub from: i32,
    pub on: Moment,
}

impl Cycle {
    pub fn happens_in(self, year: i32) -> bool {
        (year - self.from).rem_euclid(i32::from(self.every.max(1))) == 0
    }

    pub fn is_on(self, day: Date) -> bool {
        let year = day.year();
        self.happens_in(year) && self.on.in_year(year) == day
    }

    /// The last time up to a day, counting it.
    pub fn latest(self, day: Date) -> Option<Date> {
        let year = day.year();
        (year - 2 * i32::from(self.every.max(1))..=year)
            .rev()
            .filter(|&y| self.happens_in(y))
            .map(|y| self.on.in_year(y))
            .find(|&date| date <= day)
    }

    /// The first time strictly after a day.
    pub fn after(self, day: Date) -> Date {
        let year = day.year();
        (year..=year + 2 * i32::from(self.every.max(1)))
            .filter(|&y| self.happens_in(y))
            .map(|y| self.on.in_year(y))
            .find(|&date| date > day)
            .unwrap_or(day)
    }
}

/// `4@2026 oct sun1`
impl FromStr for Cycle {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let wrong = || format!("“{text}” is not a cycle. Write “4@2026 oct sun1”.");
        let (when, on) = text.trim().split_once(' ').ok_or_else(wrong)?;
        let (every, from) = when.split_once('@').ok_or_else(wrong)?;
        let every = every.parse().ok().filter(|n| (1..=12).contains(n)).ok_or_else(wrong)?;
        let from = from.parse().ok().filter(|y| (1900..=2100).contains(y)).ok_or_else(wrong)?;
        Ok(Self { every, from, on: on.parse()? })
    }
}

/// How an office is filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OfficeRule {
    /// `None` when nobody votes: the office passes on when its holder dies or leaves.
    pub vote: Option<Cycle>,
    /// The day the winner takes office, and how many years after the vote.
    pub start: Moment,
    pub start_years: u8,
    /// Consecutive terms one person may serve. Zero is no limit.
    pub limit: u8,
}

impl OfficeRule {
    /// The first day of the term won in a vote. It is never before the vote.
    pub fn starts_after(self, vote: Date) -> Date {
        let year = vote.year() + i32::from(self.start_years);
        let start = self.start.in_year(year);
        if start > vote { start } else { self.start.in_year(year + 1) }
    }
}

impl Encode for Moment {
    fn encode(&self, out: &mut Writer) {
        let parts = match *self {
            Self::Fixed { month, day } => [0, month, day, 0, 0],
            Self::Weekday { month, weekday, nth, after } => [1, month, weekday, nth, after],
        };
        out.bytes(&parts);
    }
}

impl Decode for Moment {
    const LEAST: usize = 5;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match *from.take(5)? {
            [0, month @ 1..=12, day @ 1..=31, 0, 0] => Ok(Self::Fixed { month, day }),
            [1, month @ 1..=12, weekday @ 0..=6, nth @ 0..=4, after @ 0..=21] => {
                Ok(Self::Weekday { month, weekday, nth, after })
            }
            _ => Err(DecodeError::Invalid("day of the year")),
        }
    }
}

codec!(Cycle { every, from, on });
codec!(OfficeRule { vote, start, start_years, limit });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::{decode, encode};

    fn on(rule: &str, year: i32) -> String {
        rule.parse::<Moment>().unwrap().in_year(year).to_string()
    }

    #[test]
    fn real_elections_fall_on_their_real_days() {
        for (rule, year, day) in [
            ("oct sun1", 2022, "2022-10-02"),
            ("oct sun1", 2024, "2024-10-06"),
            ("oct sun1", 2026, "2026-10-04"),
            ("nov tue1>1", 2024, "2024-11-05"),
            ("nov tue1>1", 2022, "2022-11-08"),
            ("nov tue1>1", 2016, "2016-11-08"),
            ("may sat3", 2025, "2025-05-17"),
            ("may sun-1", 2026, "2026-05-31"),
            ("feb 31", 2028, "2028-02-29"),
        ] {
            assert_eq!(on(rule, year), day, "{rule}");
        }
    }

    #[test]
    fn a_cycle_finds_the_next_time() {
        let cycle: Cycle = "4@2026 oct sun1".parse().unwrap();
        let after = |day: &str| cycle.after(day.parse().unwrap()).to_string();
        assert_eq!(after("2026-01-01"), "2026-10-04");
        assert_eq!(after("2026-10-04"), "2030-10-06");
        assert_eq!(after("2027-05-05"), "2030-10-06");
        let latest = |day: &str| cycle.latest(day.parse().unwrap()).unwrap().to_string();
        assert_eq!((latest("2026-10-03"), latest("2026-10-04")), ("2022-10-02".into(), "2026-10-04".into()));
        assert!(cycle.is_on("2022-10-02".parse().unwrap()));
        assert!(!cycle.is_on("2024-10-06".parse().unwrap()));
    }

    #[test]
    fn a_term_starts_after_the_vote() {
        let rule =
            |start: &str, start_years| OfficeRule { vote: None, start: start.parse().unwrap(), start_years, limit: 2 };
        let vote = "2026-10-04".parse().unwrap();
        assert_eq!(rule("jan 5", 1).starts_after(vote).to_string(), "2027-01-05");
        assert_eq!(rule("jan 5", 0).starts_after(vote).to_string(), "2027-01-05");
        assert_eq!(rule("dec 1", 0).starts_after(vote).to_string(), "2026-12-01");
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        for text in [
            "",
            "oct",
            "oct 0",
            "oct 32",
            "out sun1",
            "oct sun5",
            "oct sun0",
            "oct sol1",
            "oct sun1>40",
            "oct é",
            "oct sun",
        ] {
            assert!(text.parse::<Moment>().is_err(), "{text:?} was accepted");
        }
        for text in ["oct sun1", "0@2026 oct sun1", "4@26 oct sun1", "4@2026", "x@2026 oct 1"] {
            assert!(text.parse::<Cycle>().is_err(), "{text:?} was accepted");
        }
        assert!(decode::<Moment>(&[1, 13, 0, 1, 0]).is_err());
    }

    #[test]
    fn rules_survive_the_package() {
        let rule = OfficeRule {
            vote: Some("5@2027 apr sun2".parse().unwrap()),
            start: "may 13".parse().unwrap(),
            start_years: 0,
            limit: 2,
        };
        assert_eq!(decode::<OfficeRule>(&encode(&rule)), Ok(rule));
    }
}
