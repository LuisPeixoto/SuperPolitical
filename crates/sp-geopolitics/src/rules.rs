//! What the files say about organizations, treaties, disputes, conflicts, energy and resources. The shape is data, and none of it names a guilty
//! country.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sp_core::CountryId;
use sp_geo::Geography;

pub const SOURCES: usize = 8;
pub const RESOURCES: usize = 13;
const RESOURCE_IDS: [&str; RESOURCES] = [
    "oil",
    "gas",
    "coal",
    "uranium",
    "iron",
    "gold",
    "copper",
    "lithium",
    "rareEarths",
    "water",
    "farmland",
    "forests",
    "fish",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Voting {
    TwoThirds,
    /// One against is enough to stop it.
    Consensus,
    /// Most of the countries with most of the people.
    Qualified,
    /// By the size of each economy, and 85% are needed.
    Weighted,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Organization {
    pub number: u8,
    pub id: String,
    pub short_pt: String,
    pub short_en: String,
    pub pt: String,
    pub en: String,
    members: Members,
    except: Vec<String>,
    pub rule: Voting,
    pub veto: Vec<String>,
    pub motions: Vec<String>,
    /// In millionths of the production of a member, each year.
    pub fee: i64,
    pub bond: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
enum Members {
    All(String),
    Some(Vec<String>),
}

impl Organization {
    /// Who belongs to it on the first day.
    pub fn first_members(&self, geography: &Geography) -> Vec<CountryId> {
        geography
            .country_ids()
            .filter(|&id| {
                let country = geography.country(id);
                match &self.members {
                    Members::All(_) => {
                        country.standing == sp_geo::Standing::Sovereign && !self.except.contains(&country.code)
                    }
                    Members::Some(codes) => codes.contains(&country.code),
                }
            })
            .collect()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Named {
    #[serde(default)]
    pub number: u8,
    pub id: String,
    pub pt: String,
    pub en: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Clause {
    pub number: u8,
    pub id: String,
    pub kinds: Vec<String>,
    pub pt: String,
    pub en: String,
    pub note_pt: String,
    pub note_en: String,
    pub gives: i64,
    pub gets: i64,
    pub sector: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionKind {
    pub number: u8,
    pub id: String,
    pub pt: String,
    pub en: String,
    pub note_pt: String,
    pub note_en: String,
    /// Market, tradition, nature and world.
    pub position: [i64; 4],
    pub force: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisputeKind {
    pub number: u8,
    pub id: String,
    pub pt: String,
    pub en: String,
    pub note_pt: String,
    pub note_en: String,
    pub icon: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ConflictKind {
    pub number: u8,
    pub id: String,
    pub pt: String,
    pub en: String,
    pub countries: u8,
    pub icon: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderKind {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub note_pt: String,
    pub note_en: String,
    pub hits: i64,
    pub loses: i64,
    pub support: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Program {
    pub number: u8,
    pub id: String,
    pub pt: String,
    pub en: String,
    /// 0 army, 1 navy, 2 air force.
    pub force: usize,
    pub months: i64,
    /// Part of the money for equipment in a year, in hundredths.
    pub cost: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Source {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// Grams of carbon for each kilowatt hour.
    pub carbon: i64,
    /// Dollars for each megawatt hour.
    pub price: i64,
    pub tone: String,
    /// Millions of dollars for each gigawatt, and how long it takes.
    pub build: i64,
    pub months: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Resource {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub unit: String,
    pub price: i64,
    pub cost: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WorldRules {
    pub goals: Vec<Named>,
    pub treaties: Vec<Named>,
    pub clauses: Vec<Clause>,
    pub motions: Vec<MotionKind>,
    pub disputes: Vec<DisputeKind>,
    pub conflicts: Vec<ConflictKind>,
    pub orders: Vec<OrderKind>,
    pub programs: Vec<Program>,
    pub sources: Vec<Source>,
    pub resources: Vec<Resource>,
    #[serde(default)]
    pub organizations: Vec<Organization>,
    #[serde(skip)]
    energy: BTreeMap<String, Mix>,
    #[serde(skip)]
    forces: BTreeMap<String, Armed>,
    #[serde(skip)]
    landlocked: Vec<String>,
    #[serde(skip)]
    reserves: BTreeMap<String, BTreeMap<String, [i64; 2]>>,
}

#[derive(Clone, Debug, Deserialize)]
struct Mix {
    capacity: i64,
    mix: [i64; SOURCES],
    #[serde(default)]
    places: Vec<String>,
}

/// People in thousands: army, navy and air force.
#[derive(Clone, Debug, Deserialize)]
pub struct Armed {
    pub active: [i64; 3],
    pub reserve: i64,
    pub service: u8,
    pub ports: Vec<String>,
}

#[derive(Deserialize)]
struct Forces {
    landlocked: Vec<String>,
    countries: BTreeMap<String, Armed>,
}

#[derive(Deserialize)]
struct Organizations {
    organizations: Vec<Organization>,
}

#[derive(Deserialize)]
struct Mixes {
    countries: BTreeMap<String, Mix>,
}

#[derive(Deserialize)]
struct Reserves {
    countries: BTreeMap<String, BTreeMap<String, [i64; 2]>>,
}

impl WorldRules {
    fn read() -> Result<Self, String> {
        let wrong = |name: &str, why: serde_json::Error| format!("{name}.json: {why}");
        let mut rules: Self = serde_json::from_str(include_str!("../../../data/geopolitics/rules.json"))
            .map_err(|why| wrong("rules", why))?;
        let Organizations { organizations } =
            serde_json::from_str(include_str!("../../../data/geopolitics/organizations.json"))
                .map_err(|why| wrong("organizations", why))?;
        let Mixes { countries: energy } = serde_json::from_str(include_str!("../../../data/geopolitics/energy.json"))
            .map_err(|why| wrong("energy", why))?;
        let Reserves { countries: reserves } =
            serde_json::from_str(include_str!("../../../data/geopolitics/resources.json"))
                .map_err(|why| wrong("resources", why))?;
        let Forces { landlocked, countries: forces } =
            serde_json::from_str(include_str!("../../../data/geopolitics/forces.json"))
                .map_err(|why| wrong("forces", why))?;
        if let Some((code, _)) = energy.iter().find(|(_, mix)| mix.mix.iter().sum::<i64>() != 100) {
            return Err(format!("the energy of {code} is not a hundred"));
        }
        if let Some(id) = reserves.values().flat_map(BTreeMap::keys).find(|id| !RESOURCE_IDS.contains(&id.as_str())) {
            return Err(format!("there is no resource called {id}"));
        }
        for one in &organizations {
            if let Some(id) = one.motions.iter().find(|id| !rules.motions.iter().any(|kind| kind.id == **id)) {
                return Err(format!("{}: there is no resolution called {id}", one.id));
            }
        }
        if rules.sources.len() != SOURCES || rules.resources.len() != RESOURCES || rules.orders.len() != 4 {
            return Err("sources, resources or orders are missing".into());
        }
        (rules.organizations, rules.energy, rules.reserves) = (organizations, energy, reserves);
        (rules.forces, rules.landlocked) = (forces, landlocked);
        Ok(rules)
    }

    pub fn motion(&self, number: u8) -> Option<&MotionKind> {
        self.motions.iter().find(|kind| kind.number == number)
    }

    pub fn organization(&self, number: u8) -> Option<&Organization> {
        self.organizations.iter().find(|one| one.number == number)
    }

    pub fn clause(&self, number: u8) -> Option<&Clause> {
        self.clauses.iter().find(|one| one.number == number)
    }

    /// Capacity in megawatts and the mix in thousandths, when it is known.
    pub fn energy_of(&self, code: &str) -> Option<(i64, [i64; SOURCES])> {
        self.energy.get(code).map(|mix| (mix.capacity * 1000, mix.mix.map(|share| share * 10)))
    }

    /// The name of the region with the largest part of a source, where it is known.
    pub fn place_of(&self, code: &str, source: usize) -> Option<&str> {
        self.energy.get(code)?.places.get(source).map(String::as_str).filter(|name| !name.is_empty())
    }

    pub fn forces_of(&self, code: &str) -> Option<&Armed> {
        self.forces.get(code)
    }

    pub fn has_sea(&self, code: &str) -> bool {
        !self.landlocked.iter().any(|one| one == code)
    }

    /// What is left and what is taken in a year of each resource. Zero is unknown or very little.
    pub fn reserves_of(&self, code: &str) -> [[i64; 2]; RESOURCES] {
        std::array::from_fn(|at| {
            self.reserves.get(code).and_then(|all| all.get(RESOURCE_IDS[at])).copied().unwrap_or([0, 0])
        })
    }
}

/// The rules of the world.
///
/// # Panics
///
/// When the files that come with the program are wrong, which a test makes impossible.
pub fn world_rules() -> &'static WorldRules {
    static RULES: OnceLock<WorldRules> = OnceLock::new();
    RULES.get_or_init(|| WorldRules::read().unwrap_or_else(|why| panic!("the rules of the world are wrong: {why}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_are_right() {
        let rules = world_rules();
        assert_eq!(rules.organizations.len(), 10);
        assert_eq!(rules.conflicts.len(), 12);
        assert!(rules.energy_of("BR").unwrap().1[0] > 500);
        assert!(rules.reserves_of("VE")[0][0] > rules.reserves_of("BR")[0][0]);
        assert_eq!(rules.reserves_of("LU"), [[0, 0]; RESOURCES]);
    }
}
