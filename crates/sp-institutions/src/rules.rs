//! What the files say about institutions: forms of corruption, outlets, groups, agencies and what a service of intelligence does.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// Audit court, comptroller, press, investigative police, prosecutors and inquiry of the parliament.
pub const WATCHERS: usize = 6;
pub mod watcher {
    pub const AUDIT: u8 = 0;
    pub const COMPTROLLER: u8 = 1;
    pub const PRESS: u8 = 2;
    pub const POLICE: u8 = 3;
    pub const PROSECUTORS: u8 = 4;
    pub const INQUIRY: u8 = 5;
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Named {
    pub pt: String,
    pub en: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Practice {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// How much of a trail it leaves, from 0 to 100.
    pub trail: i64,
    /// How good each watcher is at finding it.
    pub found: [i64; WATCHERS],
    /// The ministries where it happens. None is any of them.
    pub bodies: Vec<u8>,
    /// Its size, in hundred-thousandths of the budget of the area.
    pub size: i64,
    pub company: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OutletKind {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// People it reaches, in thousandths of who lives there.
    pub reach: i64,
    /// How much it is believed at first, from 0 to 100.
    pub credit: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OutletName {
    pub pt: String,
    pub en: String,
    pub kind: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PostKind {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub reach: i64,
    pub risk: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ToneRule {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub mean: i64,
    pub spread: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RumourRule {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub person: bool,
    pub harm: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct GroupRule {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// The position of its sector, and of the group of voters it speaks for.
    pub sector: usize,
    pub crowd: usize,
    /// Economy, customs, nature and world, as the ideas of a person.
    pub ideas: [u8; 4],
    pub weight: i64,
    /// What it offers for a yes, and for a second one.
    pub offers: [u8; 2],
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgencyKind {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// How free it is from who governs, from 0 to 100.
    pub free: i64,
    /// Years of a term. Zero is as long as who governs wants.
    pub term: i32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgencyRule {
    pub number: u8,
    pub pt: String,
    pub en: String,
    pub body: u8,
    pub kind: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct GoalRule {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// Millions of dollars for a country of middle size, and how hard it is, from 0 to 100.
    pub cost: i64,
    pub hard: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InstitutionRules {
    pub watchers: Vec<Named>,
    pub evidence: Vec<Named>,
    pub practices: Vec<Practice>,
    #[serde(rename = "outletKinds")]
    pub outlet_kinds: Vec<OutletKind>,
    pub outlets: Vec<OutletName>,
    pub posts: Vec<PostKind>,
    pub tones: Vec<ToneRule>,
    pub rumours: Vec<RumourRule>,
    pub handles: Vec<String>,
    pub groups: Vec<GroupRule>,
    pub offers: Vec<Named>,
    pub limits: Vec<Named>,
    #[serde(rename = "agencyKinds")]
    pub agency_kinds: Vec<AgencyKind>,
    pub agencies: Vec<AgencyRule>,
    pub reports: Vec<Named>,
    pub goals: Vec<GoalRule>,
    pub guards: Vec<Named>,
    pub threats: Vec<Named>,
    pub names: Vec<String>,
}

impl InstitutionRules {
    pub fn outlet_kind(&self, name: usize) -> &OutletKind {
        let kind = self.outlets.get(name).map_or("", |outlet| outlet.kind.as_str());
        self.outlet_kinds.iter().find(|one| one.id == kind).unwrap_or(&self.outlet_kinds[0])
    }

    pub fn agency_kind(&self, agency: &AgencyRule) -> &AgencyKind {
        self.agency_kinds.iter().find(|one| one.id == agency.kind).unwrap_or(&self.agency_kinds[0])
    }

    pub fn agency(&self, number: u8) -> Option<&AgencyRule> {
        self.agencies.iter().find(|one| one.number == number)
    }
}

#[derive(Deserialize)]
struct Practices {
    watchers: Vec<Named>,
    evidence: Vec<Named>,
    practices: Vec<Practice>,
}

#[derive(Deserialize)]
struct Media {
    kinds: Vec<OutletKind>,
    outlets: Vec<OutletName>,
    posts: Vec<PostKind>,
    tones: Vec<ToneRule>,
    rumours: Vec<RumourRule>,
    handles: Vec<String>,
}

#[derive(Deserialize)]
struct Lobby {
    groups: Vec<GroupRule>,
    offers: Vec<Named>,
    limits: Vec<Named>,
}

#[derive(Deserialize)]
struct Agencies {
    kinds: Vec<AgencyKind>,
    agencies: Vec<AgencyRule>,
}

#[derive(Deserialize)]
struct Intelligence {
    reports: Vec<Named>,
    goals: Vec<GoalRule>,
    guards: Vec<Named>,
    threats: Vec<Named>,
    names: Vec<String>,
}

pub const GROUPS: usize = 10;
pub const GUARDS: usize = 4;
pub const THREATS: usize = 5;

/// The rules of institutions.
///
/// # Panics
///
/// When a file that comes with the program is wrong, which a test makes impossible.
pub fn institution_rules() -> &'static InstitutionRules {
    static RULES: OnceLock<InstitutionRules> = OnceLock::new();
    RULES.get_or_init(|| {
        let wrong = "the rules of institutions are wrong";
        let acts: Practices =
            serde_json::from_str(include_str!("../../../data/institutions/practices.json")).expect(wrong);
        let media: Media = serde_json::from_str(include_str!("../../../data/institutions/media.json")).expect(wrong);
        let lobby: Lobby = serde_json::from_str(include_str!("../../../data/institutions/lobby.json")).expect(wrong);
        let linked: Agencies =
            serde_json::from_str(include_str!("../../../data/institutions/agencies.json")).expect(wrong);
        let service: Intelligence =
            serde_json::from_str(include_str!("../../../data/institutions/intelligence.json")).expect(wrong);
        let rules = InstitutionRules {
            watchers: acts.watchers,
            evidence: acts.evidence,
            practices: acts.practices,
            outlet_kinds: media.kinds,
            outlets: media.outlets,
            posts: media.posts,
            tones: media.tones,
            rumours: media.rumours,
            handles: media.handles,
            groups: lobby.groups,
            offers: lobby.offers,
            limits: lobby.limits,
            agency_kinds: linked.kinds,
            agencies: linked.agencies,
            reports: service.reports,
            goals: service.goals,
            guards: service.guards,
            threats: service.threats,
            names: service.names,
        };
        assert!(rules.watchers.len() == WATCHERS && rules.practices.len() == 12, "{wrong}");
        assert!(rules.practices.iter().all(|one| (1..=100).contains(&one.trail)), "{wrong}");
        assert!(rules.outlets.iter().all(|one| rules.outlet_kinds.iter().any(|kind| kind.id == one.kind)), "{wrong}");
        assert!(rules.agencies.iter().all(|one| rules.agency_kinds.iter().any(|kind| kind.id == one.kind)), "{wrong}");
        assert!(rules.groups.len() == GROUPS && rules.guards.len() == GUARDS && rules.threats.len() == THREATS);
        assert!(rules.groups.iter().all(|one| one.sector < 9 && one.crowd < 8 && one.offers.iter().all(|&o| o < 6)));
        rules
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_files_are_right() {
        assert_eq!(super::institution_rules().reports.len(), 8);
    }
}
