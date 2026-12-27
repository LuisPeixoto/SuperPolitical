//! The challenge of the week: the same world for everybody, without a server that says which one. The week of the calendar is the seed.

use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::Date;

use crate::{Result, Session};

/// The name that the challenge of now has among the scenarios.
pub const WEEK: &str = "week";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Challenge {
    id: String,
    pt: String,
    en: String,
    story_pt: String,
    story_en: String,
    country: String,
    office: String,
    /// One of the starts that were written before.
    opening: Option<u8>,
    changes: Vec<Value>,
    goals: Vec<Value>,
}

fn challenges() -> &'static [Challenge] {
    static ALL: OnceLock<Vec<Challenge>> = OnceLock::new();
    ALL.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/story/goals/weeks.json")).expect("the challenges are valid")
    })
}

/// Year and week of a day, as in the calendar of ISO 8601: a week belongs to the year of its Thursday.
fn week_of(day: Date) -> (i32, i32) {
    let since_monday = (day.days() + 3).rem_euclid(7);
    let thursday = Date::from_days(day.days() - since_monday + 3);
    let first = Date::new(thursday.year(), 1, 1).map_or(thursday.days(), Date::days);
    (thursday.year(), (thursday.days() - first) / 7 + 1)
}

fn today() -> Date {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs());
    Date::from_days((since / 86_400) as i32)
}

fn of(day: Date) -> (&'static Challenge, String) {
    let (year, week) = week_of(day);
    let all = challenges();
    (&all[(year * 53 + week).rem_euclid(all.len() as i32) as usize], format!("{year}-W{week:02}"))
}

/// The scenario of a day, as the text of a file.
fn text(day: Date) -> String {
    let (one, week) = of(day);
    json!({ "format": 1, "name": format!("{} {week}", one.pt), "story": one.story_pt, "author": "Superpolitical", "seed": format!("week-{week}"),
        "start": "2026-01-01", "base": "today", "changes": one.changes, "goals": one.goals })
    .to_string()
}

pub fn text_now() -> String {
    text(today())
}

impl Session {
    pub(crate) fn week(&self) -> Result<Value> {
        let day = today();
        let (one, week) = of(day);
        let geography = &self.data()?.geography;
        let country = geography.country_by_code(&one.country).map(|country| country.0);
        let next = day.days() - (day.days() + 3).rem_euclid(7) + 7;
        Ok(json!({
            "week": week, "seed": format!("week-{week}"), "id": one.id, "name": { "pt": one.pt, "en": one.en }, "story": { "pt": one.story_pt, "en": one.story_en },
            "country": country, "office": one.office, "opening": one.opening, "until": next,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sp_engine::scenario::Scenario;

    #[test]
    fn the_week_is_the_one_of_the_calendar() {
        let week = |text: &str| week_of(text.parse().unwrap());
        assert_eq!(week("2026-12-27"), (2026, 52));
        assert_eq!(week("2026-12-28"), (2026, 53));
        assert_eq!(week("2027-01-03"), (2026, 53));
        assert_eq!(week("2027-01-04"), (2027, 1));
        assert_eq!(week("2024-12-30"), (2025, 1));
    }

    #[test]
    fn every_challenge_is_a_scenario_that_can_be_read() {
        let mut seen = std::collections::BTreeSet::new();
        for week in 0..60 {
            let day = Date::from_days(20_800 + week * 7);
            let one = Scenario::read(&text(day)).unwrap();
            assert!(one.start().is_some() && !one.goals.is_empty(), "{}", one.name);
            seen.insert(of(day).0.id.as_str());
        }
        assert_eq!(seen.len(), challenges().len(), "each one has its week");
    }
}
