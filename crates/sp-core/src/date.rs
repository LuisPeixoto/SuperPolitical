//! The day is the smallest step of the simulation. No rule depends on the hour (SIM-05).

use std::fmt;

use crate::codec::{Decode, DecodeError, Encode, Reader, Writer};

/// A day of the Gregorian calendar, counted from 1 January 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// How often a system works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence {
    Daily,
    /// On Mondays.
    Weekly,
    /// On the first day of the month.
    Monthly,
    /// On the first day of January, April, July and October.
    Quarterly,
    /// On the first day of January.
    Yearly,
}

pub fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// `None` when the day does not exist, such as 30 February, or is too far away to be meant.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        // Howard Hinnant, "chrono-compatible low-level date algorithms": the year starts in March, so the leap day is the last.
        let (month, day) = (i32::from(month), i32::from(day));
        let year = if month <= 2 { year - 1 } else { year };
        let era = year.div_euclid(400);
        let of_era = year.rem_euclid(400);
        let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
        Some(Self(era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468))
    }

    pub fn from_days(days: i32) -> Self {
        Self(days)
    }

    pub fn days(self) -> i32 {
        self.0
    }

    /// Year, month and day.
    pub fn parts(self) -> (i32, u8, u8) {
        // A damaged file can have any number here, so the sum needs room.
        let z = i64::from(self.0) + 719_468;
        let era = z.div_euclid(146_097) as i32;
        let of_era = z.rem_euclid(146_097) as i32;
        let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * of_year + 2) / 153;
        let day = of_year - (153 * shifted + 2) / 5 + 1;
        let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
        let year = year_of_era + era * 400 + i32::from(month <= 2);
        (year, month as u8, day as u8)
    }

    pub fn year(self) -> i32 {
        self.parts().0
    }

    pub fn weekday(self) -> Weekday {
        use Weekday::{Friday, Monday, Saturday, Sunday, Thursday, Tuesday, Wednesday};
        [Thursday, Friday, Saturday, Sunday, Monday, Tuesday, Wednesday][self.0.rem_euclid(7) as usize]
    }

    #[must_use]
    pub fn plus_days(self, days: i32) -> Self {
        Self(self.0 + days)
    }

    /// The same day of another year. 29 February becomes 28 when the year has none.
    #[must_use]
    pub fn plus_years(self, years: i32) -> Self {
        let (year, month, day) = self.parts();
        let year = (year + years).clamp(1, 9999);
        Self::new(year, month, day.min(days_in_month(year, month))).unwrap_or(self)
    }

    /// Complete years between two days, as people count their age.
    pub fn years_until(self, later: Self) -> i32 {
        let (a, b) = (self.parts(), later.parts());
        b.0 - a.0 - i32::from((b.1, b.2) < (a.1, a.2))
    }

    pub fn is_due(self, cadence: Cadence) -> bool {
        let (_, month, day) = self.parts();
        match cadence {
            Cadence::Daily => true,
            Cadence::Weekly => self.weekday() == Weekday::Monday,
            Cadence::Monthly => day == 1,
            Cadence::Quarterly => day == 1 && month % 3 == 1,
            Cadence::Yearly => day == 1 && month == 1,
        }
    }
}

/// 2026-03-15, the form every program understands. The interface writes dates in the player's language.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.parts();
        write!(f, "{year:04}-{month:02}-{day:02}")
    }
}

impl std::str::FromStr for Date {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let wrong = || format!("“{text}” is not a date. Write it as 2026-03-15.");
        let mut parts = text.splitn(3, '-');
        let mut next = || parts.next().and_then(|part| part.parse::<u16>().ok()).ok_or_else(wrong);
        let (year, month, day) = (next()?, next()?, next()?);
        let small = |value: u16| u8::try_from(value).map_err(|_| wrong());
        Self::new(i32::from(year), small(month)?, small(day)?).ok_or_else(wrong)
    }
}

impl Encode for Date {
    fn encode(&self, out: &mut Writer) {
        self.0.encode(out);
    }
}

impl Decode for Date {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        i32::decode(from).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        text.parse().unwrap()
    }

    #[test]
    fn the_days_of_a_damaged_file_do_not_stop_the_program() {
        assert!(Date::from_days(i32::MAX).year() > 9000);
        assert!(Date::from_days(i32::MIN).year() < 0);
    }

    #[test]
    fn every_day_of_eight_centuries_goes_and_comes_back() {
        let mut day = date("1600-01-01");
        let mut expected = (1600, 1, 1);
        while expected.0 < 2400 {
            assert_eq!(day.parts(), expected);
            assert_eq!(Date::new(expected.0, expected.1, expected.2), Some(day));
            day = day.plus_days(1);
            expected.2 += 1;
            if expected.2 > days_in_month(expected.0, expected.1) {
                expected = if expected.1 == 12 { (expected.0 + 1, 1, 1) } else { (expected.0, expected.1 + 1, 1) };
            }
        }
    }

    #[test]
    fn known_days_fall_on_the_right_weekday() {
        for (text, weekday) in [
            ("1970-01-01", Weekday::Thursday),
            ("2026-01-01", Weekday::Thursday),
            ("2026-03-15", Weekday::Sunday),
            ("2026-10-04", Weekday::Sunday),
            ("1889-11-15", Weekday::Friday),
        ] {
            assert_eq!(date(text).weekday(), weekday, "{text}");
        }
    }

    #[test]
    fn days_that_do_not_exist_are_refused() {
        for text in [
            "2026-02-29",
            "2026-13-01",
            "2026-00-10",
            "2026-04-31",
            "0000-01-01",
            "2026-1",
            "",
            "today",
            "2026-01-300",
            "-5-01-01",
        ] {
            assert!(text.parse::<Date>().is_err(), "{text:?} was accepted");
        }
        assert!("2028-02-29".parse::<Date>().is_ok());
    }

    #[test]
    fn ages_change_on_the_birthday() {
        let birth = date("1983-08-20");
        assert_eq!(birth.years_until(date("2026-08-19")), 42);
        assert_eq!(birth.years_until(date("2026-08-20")), 43);
        assert_eq!(date("2028-02-29").plus_years(1), date("2029-02-28"));
    }

    #[test]
    fn a_leap_year_has_each_cadence_the_right_number_of_times() {
        let count = |cadence| (0..366).filter(|&d| date("2028-01-01").plus_days(d).is_due(cadence)).count();
        let all = [Cadence::Daily, Cadence::Weekly, Cadence::Monthly, Cadence::Quarterly, Cadence::Yearly].map(count);
        assert_eq!(all, [366, 52, 12, 4, 1]);
    }
}
