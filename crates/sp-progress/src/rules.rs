//! What the files say about technologies, dangers of nature, diseases and what a government can do about the environment.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub const TECHNOLOGIES: usize = 18;
pub const DANGERS: usize = 7;
pub const RULES: usize = 5;
pub const ANSWERS: usize = 5;

pub mod danger {
    pub const FLOOD: u8 = 0;
    pub const DROUGHT: u8 = 1;
    pub const FIRE: u8 = 2;
    pub const SLIDE: u8 = 3;
    pub const HEAT: u8 = 4;
    pub const STORM: u8 = 5;
    pub const QUAKE: u8 = 6;
}

pub mod rule {
    pub const INSPECTORS: usize = 0;
    pub const FINE: usize = 1;
    pub const LICENCE: usize = 2;
    pub const REPLANT: usize = 3;
    pub const WASTE: usize = 4;
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Named {
    pub id: String,
    pub pt: String,
    pub en: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Technology {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub note_pt: String,
    pub note_en: String,
    pub area: String,
    /// Where it is drawn, from what comes first to what comes last.
    pub column: u8,
    pub needs: Vec<String>,
    /// The position of the sector it changes.
    pub sector: usize,
    /// Months of research of the best countries, and the first year it can be ready.
    pub months: i64,
    pub year: i32,
    /// What it adds to what a country can produce, in hundred-thousandths.
    pub gain: i64,
    /// Jobs of the sector that it replaces, and emissions it takes, in thousandths.
    pub jobs: i64,
    pub carbon: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Danger {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// The name of the kind of event it writes.
    pub event: String,
    pub icon: String,
    /// How frequent it is where no zone says otherwise, from 0 to 100.
    pub base: i64,
    /// How much more frequent each degree makes it, in percent.
    pub heats: i64,
    /// Dead for each million people of the region, and the part of a year of its production, in thousandths, at full strength.
    pub dead: i64,
    pub damage: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Illness {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// How many people each one makes ill when nothing is done, in thousandths.
    pub pace: i64,
    /// Dead for each hundred thousand who get ill.
    pub dead: i64,
    /// Between which latitudes it spreads.
    #[serde(rename = "where")]
    pub place: [i64; 2],
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Answer {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// In hundred-thousandths of a year of production.
    pub cost: i64,
    /// Part of the spread it stops, in percent.
    pub cut: i64,
    pub mood: i64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Zone(pub String, pub i64, pub i64, pub i64, pub i64, pub i64);

#[derive(Clone, Debug, Deserialize)]
pub struct Forest(pub i64, pub i64, pub i64, pub i64, pub i64);

#[derive(Clone, Debug, Serialize)]
pub struct ProgressRules {
    pub areas: Vec<Named>,
    pub technologies: Vec<Technology>,
    pub dangers: Vec<Danger>,
    pub illnesses: Vec<Illness>,
    pub answers: Vec<Answer>,
    pub rules: Vec<Named>,
    #[serde(skip)]
    pub zones: Vec<Zone>,
    #[serde(skip)]
    pub forests: Vec<Forest>,
}

impl ProgressRules {
    pub fn technology(&self, id: &str) -> Option<usize> {
        self.technologies.iter().position(|one| one.id == id)
    }
}

#[derive(Deserialize)]
struct Science {
    areas: Vec<Named>,
    technologies: Vec<Technology>,
}

#[derive(Deserialize)]
struct Nature {
    dangers: Vec<Danger>,
    zones: Vec<Zone>,
    forests: Vec<Forest>,
    illnesses: Vec<Illness>,
    answers: Vec<Answer>,
    rules: Vec<Named>,
}

/// The rules of science and nature.
///
/// # Panics
///
/// When a file that comes with the program is wrong, which a test makes impossible.
pub fn progress_rules() -> &'static ProgressRules {
    static READ: OnceLock<ProgressRules> = OnceLock::new();
    READ.get_or_init(|| {
        let wrong = "the rules of science and nature are wrong";
        let science: Science =
            serde_json::from_str(include_str!("../../../data/progress/technology.json")).expect(wrong);
        let nature: Nature = serde_json::from_str(include_str!("../../../data/progress/nature.json")).expect(wrong);
        let rules = ProgressRules {
            areas: science.areas,
            technologies: science.technologies,
            dangers: nature.dangers,
            illnesses: nature.illnesses,
            answers: nature.answers,
            rules: nature.rules,
            zones: nature.zones,
            forests: nature.forests,
        };
        assert!(rules.technologies.len() == TECHNOLOGIES && rules.dangers.len() == DANGERS, "{wrong}");
        assert!(rules.rules.len() == RULES && rules.answers.len() == ANSWERS, "{wrong}");
        // What something needs is always before it, so the list can be read once.
        for (at, one) in rules.technologies.iter().enumerate() {
            assert!(one.sector < 9 && one.months > 0 && rules.areas.iter().any(|area| area.id == one.area), "{wrong}");
            assert!(one.needs.iter().all(|need| rules.technology(need).is_some_and(|need| need < at)), "{wrong}");
        }
        assert!(rules.zones.iter().all(|zone| rules.dangers.iter().any(|one| one.id == zone.0)), "{wrong}");
        rules
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_files_are_right() {
        assert_eq!(super::progress_rules().illnesses.len(), 4);
    }
}
