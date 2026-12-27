//! What is written in `data/planet`: the texts and the numbers of everything in this crate.

use std::sync::LazyLock;

use serde::Deserialize;
use sp_geo::Geography;
use sp_geopolitics::brief::Brief;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Swan {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub sign_pt: String,
    pub sign_en: String,
    pub came_pt: String,
    pub came_en: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub days: i32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clause {
    pub id: String,
    pub pt: String,
    pub en: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub clauses: Vec<Clause>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Gauge {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub start: i16,
    /// What people say when there is almost nothing of it left.
    pub low_pt: String,
    pub low_en: String,
}

/// Something that only makes sense in one country.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Gesture {
    pub pt: String,
    pub en: String,
    pub hint_pt: String,
    pub hint_en: String,
    pub gauges: [i16; 4],
    /// What people think of it, and what who invests thinks of it, in thousandths.
    pub said: i64,
    pub trust: i64,
    pub price: i64,
    /// Trust of the other countries.
    pub abroad: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Own {
    pub id: String,
    #[serde(default)]
    pub codes: Vec<String>,
    #[serde(default)]
    pub kind: String,
    pub pt: String,
    pub en: String,
    pub sub_pt: String,
    pub sub_en: String,
    pub gauges: Vec<Gauge>,
    pub acts: Vec<Gesture>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanetRules {
    #[serde(rename = "$comment")]
    _comment: String,
    pub swans: Vec<Swan>,
    pub projects: Vec<Project>,
    pub themes: Vec<Theme>,
    pub own: Vec<Own>,
}

pub fn planet_rules() -> &'static PlanetRules {
    static RULES: LazyLock<PlanetRules> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../data/planet/planet.json"))
            .expect("the rules of the planet are valid")
    });
    &RULES
}

impl PlanetRules {
    /// What a country has of its own. Who has no page written has the one of the countries that live as it does.
    pub fn own_of(&self, geography: &Geography, country: sp_core::CountryId, brief: &Brief) -> usize {
        let code = &geography.country(country).code;
        let each = if brief.people > 0 { brief.product / brief.people } else { 0 };
        let kind = match () {
            () if brief.people < 1_300_000 && each < 4_000_000 => "island",
            () if brief.fuel > 120 && each > 700_000 => "oil",
            () if each < 200_000 => "poor",
            () if each > 2_600_000 => "rich",
            () => "any",
        };
        let find = |test: &dyn Fn(&Own) -> bool| self.own.iter().position(test);
        find(&|own| own.codes.contains(code)).or_else(|| find(&|own| own.kind == kind)).unwrap_or(0)
    }
}
