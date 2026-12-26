//! What the file says about faiths, visitors, sport and culture.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sp_geo::Country;

pub const FAITHS: usize = 8;
pub const SECTORS: usize = 4;
/// Nobody speaks for who has no religion.
pub const NONE: usize = 6;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Faith {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// What its leaders usually think about customs, from liberal (-100) to traditional (100).
    pub custom: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Sector {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// People who live from it, for each ten thousand, in a country that spends half of what it could.
    pub jobs: i64,
    pub pride: i64,
    pub visits: i64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Cup {
    pub first: i32,
    pub every: i32,
    pub month: u8,
    pub day: u8,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Clubs {
    pub pt: Vec<String>,
    pub en: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct Entry {
    code: String,
    faiths: Option<[i64; FAITHS]>,
    /// In thousands a year.
    visitors: Option<i64>,
    team: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
struct ByContinent(std::collections::BTreeMap<String, [i64; FAITHS]>);

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CultureRules {
    pub faiths: Vec<Faith>,
    pub sectors: Vec<Sector>,
    pub cup: Cup,
    pub clubs: Clubs,
    #[serde(skip_serializing)]
    by_continent: ByContinent,
    #[serde(skip_serializing)]
    countries: Vec<Entry>,
}

impl CultureRules {
    fn entry(&self, code: &str) -> Option<&Entry> {
        self.countries.binary_search_by(|one| one.code.as_str().cmp(code)).ok().map(|at| &self.countries[at])
    }

    /// The share of each faith on the first day, in thousandths.
    pub fn faiths_of(&self, country: &Country) -> [i64; FAITHS] {
        let near = || self.by_continent.0.get(&country.continent).copied();
        let nobody = [125; FAITHS];
        self.entry(&country.code).and_then(|one| one.faiths).or_else(near).unwrap_or(nobody)
    }

    /// Visitors in a year, when the file knows.
    pub fn visitors_of(&self, code: &str) -> Option<i64> {
        self.entry(code)?.visitors.map(|thousands| thousands * 1000)
    }

    pub fn team_of(&self, code: &str) -> Option<i64> {
        self.entry(code)?.team
    }
}

/// The rules of life outside politics.
///
/// # Panics
///
/// When the file that comes with the program is wrong, which a test makes impossible.
pub fn culture_rules() -> &'static CultureRules {
    static READ: OnceLock<CultureRules> = OnceLock::new();
    READ.get_or_init(|| {
        let wrong = "the rules of culture are wrong";
        let rules: CultureRules =
            serde_json::from_str(include_str!("../../../data/culture/culture.json")).expect(wrong);
        assert!(rules.faiths.len() == FAITHS && rules.sectors.len() == SECTORS, "{wrong}");
        assert!(rules.faiths[NONE].id == "none" && rules.cup.every > 0, "{wrong}");
        assert!(rules.countries.is_sorted_by(|a, b| a.code < b.code), "{wrong}");
        let whole = |faiths: &[i64; FAITHS]| faiths.iter().sum::<i64>() == 1000;
        assert!(rules.countries.iter().filter_map(|one| one.faiths.as_ref()).all(whole), "{wrong}");
        assert!(rules.by_continent.0.keys().eq(["AF", "AN", "AS", "EU", "NA", "OC", "SA"]), "{wrong}");
        assert!(rules.by_continent.0.values().all(whole), "{wrong}");
        rules
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_file_is_right() {
        let rules = super::culture_rules();
        assert_eq!(rules.visitors_of("BR"), Some(6_600_000));
        assert_eq!(rules.team_of("XX"), None);
    }
}
