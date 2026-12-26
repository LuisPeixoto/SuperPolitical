//! What a government can be and do, read from `data/government/` and checked before anybody uses it (ARQ-08). A new law, office or ministry is a
//! new line in a file: the engine knows only levers and powers.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::Deserialize;
use sp_core::ONE;
use sp_economy::{Area, Tax};
use sp_society::Service;

/// How many groups of people have a mood of their own.
pub const CROWDS: usize = 8;

macro_rules! names {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $text:literal),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($variant),* }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            pub const COUNT: usize = Self::ALL.len();

            pub fn read(text: &str) -> Option<Self> {
                match text { $($text => Some(Self::$variant),)* _ => None }
            }

            pub const fn text(self) -> &'static str {
                match self { $(Self::$variant => $text),* }
            }
        }
    };
}

names!(
    /// What a law can move. Each one belongs to a system that knows what to do with it.
    Lever {
        IncomeTax = "incomeTax",
        ProfitTax = "profitTax",
        ConsumptionTax = "consumptionTax",
        TradeTax = "tradeTax",
        Contributions = "contributions",
        OtherTax = "otherTax",
        Health = "health",
        Education = "education",
        Assistance = "assistance",
        Infrastructure = "infrastructure",
        Defence = "defence",
        Safety = "safety",
        Administration = "administration",
        Science = "science",
        HealthQuality = "healthQuality",
        EducationQuality = "educationQuality",
        TransportQuality = "transportQuality",
        WaterQuality = "waterQuality",
        EnergyQuality = "energyQuality",
        InternetQuality = "internetQuality",
        SafetyQuality = "safetyQuality",
        HousingQuality = "housingQuality",
        Pension = "pension",
        Wages = "wages",
        Hiring = "hiring",
        Productivity = "productivity",
        Confidence = "confidence",
        Exports = "exports",
        Independence = "independence",
        Violence = "violence",
        Inequality = "inequality",
        Trust = "trust",
        Nature = "nature",
        Readiness = "readiness",
        Works = "works",
        LocalTax = "localTax",
        Spending = "spending",
        Prices = "prices",
        Severity = "severity",
    }
);

impl Lever {
    /// The tax or the area of the budget it changes, when it is one of them.
    pub fn tax(self) -> Option<Tax> {
        Tax::ALL.get(self as usize).copied()
    }

    pub fn area(self) -> Option<Area> {
        (self as usize).checked_sub(Self::Health as usize).and_then(|at| Area::ALL.get(at)).copied()
    }

    pub fn service(self) -> Option<Service> {
        (self as usize).checked_sub(Self::HealthQuality as usize).and_then(|at| Service::ALL.get(at)).copied()
    }
}

names!(
    /// What an office may do.
    Power {
        Propose = "propose",
        Decree = "decree",
        Sanction = "sanction",
        Veto = "veto",
        Appoint = "appoint",
        Dismiss = "dismiss",
        Body = "body",
        Offer = "offer",
        Persuade = "persuade",
        CallVote = "callVote",
        Vote = "vote",
        Budget = "budget",
        Work = "work",
        Crisis = "crisis",
        Negotiate = "negotiate",
        Mediate = "mediate",
        Listen = "listen",
        Inspect = "inspect",
        Obstruct = "obstruct",
        Ordinance = "ordinance",
        Goal = "goal",
    }
);

names!(
    /// Where an office works and a law holds.
    Level { Nation = "nation", Region = "region", Town = "town" }
);

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Texts {
    pub pt: String,
    pub en: String,
}

#[derive(Clone, Debug)]
pub struct Office {
    pub id: String,
    pub level: Level,
    pub least: i32,
    pub elected: bool,
    pub powers: BTreeSet<Power>,
    pub texts: Texts,
}

/// How a kind of law is made.
#[derive(Clone, Debug)]
pub struct Kind {
    pub number: u8,
    pub id: String,
    /// Share of all the members it needs. Zero is most of who votes, and below zero there is no vote.
    pub majority: i64,
    pub houses: u8,
    /// Days of the technical analysis, the committees, the negotiation, the vote of each house, the sanction and the regulation.
    pub days: [u16; 6],
    /// The offices that may start it.
    pub by: BTreeSet<String>,
    pub sanction: bool,
    pub texts: Texts,
    pub notes: Texts,
}

#[derive(Clone, Debug)]
pub struct Parameter {
    pub id: String,
    pub unit: String,
    /// In thousandths of the unit.
    pub least: i64,
    pub most: i64,
    pub step: i64,
    /// Where the country is on the first day.
    pub start: i64,
    /// Growing is less of the law.
    pub against: bool,
    /// What changes when it goes through its whole range, in millionths.
    pub effects: Vec<(Lever, i64)>,
    /// The same for the mood of each group, in thousandths.
    pub moods: [i64; CROWDS],
    pub texts: Texts,
}

#[derive(Clone, Debug)]
pub struct Law {
    pub number: u16,
    pub id: String,
    pub area: usize,
    pub level: Level,
    /// The kinds it can be made with, the usual one first.
    pub kinds: Vec<u8>,
    /// What who wants more of it believes: economy, customs, nature and world, from -100 to 100.
    pub position: [i64; 4],
    /// Months until it is felt.
    pub delay: i64,
    /// How often a court would strike it down, from 0 to 100.
    pub risk: i64,
    pub parameters: Vec<Parameter>,
    pub texts: Texts,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Body {
    pub number: u8,
    pub id: String,
    pub area: String,
    pub share: i64,
    pub goals: Vec<String>,
    pub trade: String,
    #[serde(flatten)]
    pub texts: Texts,
}

impl Body {
    pub fn budget(&self) -> Area {
        Lever::read(&self.area).and_then(Lever::area).unwrap_or(Area::Administration)
    }

    /// The position of the profession that knows this work, in the list of the traits.
    pub fn profession(&self) -> u8 {
        PROFESSIONS.iter().position(|&name| name == self.trade).unwrap_or(5) as u8
    }
}

/// In the order of the traits of a person.
pub const PROFESSIONS: [&str; 15] = [
    "medicine",
    "engineering",
    "law",
    "technology",
    "education",
    "management",
    "economics",
    "farming",
    "industry",
    "commerce",
    "communication",
    "security",
    "politics",
    "diplomacy",
    "research",
];

#[derive(Clone, Debug, Deserialize)]
pub struct Stage {
    pub id: String,
    pub months: u16,
    #[serde(flatten)]
    pub texts: Texts,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WorkKind {
    pub number: u8,
    pub id: String,
    pub service: String,
    pub points: i64,
    pub cost: i64,
    pub least: i64,
    pub months: u16,
    pub tier: String,
    #[serde(flatten)]
    pub texts: Texts,
}

impl WorkKind {
    pub fn service(&self) -> Service {
        service(&self.service).unwrap_or(Service::Transport)
    }

    pub fn level(&self) -> Level {
        Level::read(&self.tier).unwrap_or(Level::Town)
    }
}

fn service(text: &str) -> Option<Service> {
    Lever::read(&format!("{text}Quality")).and_then(Lever::service)
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub id: String,
    pub power: Power,
    /// A part of the production of a year, in millionths. Below zero it saves.
    pub cost: i64,
    pub chance: i64,
    pub mood: i64,
    pub trust: i64,
    pub effects: Vec<(Lever, i64)>,
    pub texts: Texts,
    pub notes: Texts,
}

#[derive(Clone, Debug)]
pub struct CrisisKind {
    pub number: u8,
    pub id: String,
    /// The event it begins with, by its name.
    pub event: String,
    pub days: u16,
    pub ignore: Vec<(Lever, i64)>,
    pub ignore_mood: i64,
    pub ignore_trust: i64,
    pub options: Vec<Choice>,
    pub texts: Texts,
}

/// What happens when somebody says yes or no to what was asked.
#[derive(Clone, Debug, Deserialize)]
pub struct Answer {
    pub cost: i64,
    pub mood: i64,
    pub points: i64,
    #[serde(flatten)]
    pub texts: Texts,
}

/// Something people ask of a city hall, of a state or of a councillor.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskKind {
    pub number: u8,
    pub id: String,
    /// `town`, `region` or `seat`, which is somebody in a council.
    pub level: String,
    pub service: String,
    pub days: u16,
    #[serde(flatten)]
    pub texts: Texts,
    pub note_pt: String,
    pub note_en: String,
    pub yes: Answer,
    pub no: Answer,
}

impl AskKind {
    pub fn service(&self) -> Service {
        service(&self.service).unwrap_or(Service::Transport)
    }
}

#[derive(Deserialize)]
struct Asks {
    asks: Vec<AskKind>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyKind {
    pub number: u8,
    pub short_pt: String,
    pub pt: String,
    pub short_en: String,
    pub en: String,
    pub economy: i64,
    pub customs: i64,
    pub current: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Named {
    pub id: String,
    #[serde(flatten)]
    pub texts: Texts,
}

#[derive(Clone, Debug)]
pub struct Rules {
    pub offices: Vec<Office>,
    pub areas: Vec<Named>,
    pub kinds: Vec<Kind>,
    pub laws: Vec<Law>,
    pub bodies: Vec<Body>,
    /// How many ministries exist when a game begins.
    pub starting: usize,
    pub stages: Vec<Stage>,
    pub works: Vec<WorkKind>,
    pub crises: Vec<CrisisKind>,
    pub asks: Vec<AskKind>,
    pub currents: Vec<Named>,
    pub parties: Vec<PartyKind>,
    /// Members of the lower and of the upper house and how many parties matter, by the code of the country.
    pub houses: BTreeMap<String, [u16; 3]>,
}

/// The files, as text.
pub struct Files<'a> {
    pub offices: &'a str,
    pub laws: &'a str,
    pub bodies: &'a str,
    pub works: &'a str,
    pub crises: &'a str,
    pub asks: &'a str,
    pub parties: &'a str,
    pub parliaments: &'a str,
}

/// The ones that come with the game.
pub const FILES: Files<'static> = Files {
    offices: include_str!("../../../data/government/offices.json"),
    laws: include_str!("../../../data/government/laws.json"),
    bodies: include_str!("../../../data/government/bodies.json"),
    works: include_str!("../../../data/government/works.json"),
    crises: include_str!("../../../data/government/crises.json"),
    asks: include_str!("../../../data/government/asks.json"),
    parties: include_str!("../../../data/government/parties.json"),
    parliaments: include_str!("../../../data/government/parliaments.json"),
};

/// The rules of the game.
///
/// # Panics
///
/// When the files that come with the program are wrong, which a test makes impossible.
pub fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        Rules::read(&FILES).unwrap_or_else(|why| panic!("the rules of the government are wrong: {why}"))
    })
}

type Result<T> = std::result::Result<T, String>;

#[derive(Deserialize)]
struct RawOffice {
    id: String,
    tier: String,
    least: i32,
    chosen: String,
    powers: Vec<String>,
    #[serde(flatten)]
    texts: Texts,
}

#[derive(Deserialize)]
struct Offices {
    offices: Vec<RawOffice>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawKind {
    number: u8,
    id: String,
    majority: i64,
    houses: u8,
    days: [u16; 6],
    by: BTreeSet<String>,
    sanction: bool,
    pt: String,
    en: String,
    note_pt: String,
    note_en: String,
}

#[derive(Deserialize)]
struct RawParameter {
    id: String,
    unit: String,
    least: f64,
    most: f64,
    step: f64,
    start: f64,
    #[serde(default)]
    against: bool,
    effects: BTreeMap<String, f64>,
    moods: BTreeMap<String, i64>,
    #[serde(flatten)]
    texts: Texts,
}

#[derive(Deserialize)]
struct RawLaw {
    number: u16,
    id: String,
    area: String,
    level: String,
    types: Vec<String>,
    position: BTreeMap<String, i64>,
    delay: i64,
    risk: i64,
    parameters: Vec<RawParameter>,
    #[serde(flatten)]
    texts: Texts,
}

#[derive(Deserialize)]
struct Laws {
    areas: Vec<Named>,
    types: Vec<RawKind>,
    laws: Vec<RawLaw>,
}

#[derive(Deserialize)]
struct Bodies {
    starting: usize,
    bodies: Vec<Body>,
}

#[derive(Deserialize)]
struct Works {
    stages: Vec<Stage>,
    works: Vec<WorkKind>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawChoice {
    id: String,
    power: String,
    cost: f64,
    chance: i64,
    mood: i64,
    trust: i64,
    effects: BTreeMap<String, i64>,
    pt: String,
    en: String,
    note_pt: String,
    note_en: String,
}

#[derive(Deserialize)]
struct RawCrisis {
    number: u8,
    id: String,
    event: String,
    days: u16,
    ignore: BTreeMap<String, i64>,
    options: Vec<RawChoice>,
    #[serde(flatten)]
    texts: Texts,
}

#[derive(Deserialize)]
struct Crises {
    crises: Vec<RawCrisis>,
}

#[derive(Deserialize)]
struct Parties {
    currents: Vec<Named>,
    parties: Vec<PartyKind>,
}

#[derive(Deserialize)]
struct Houses {
    houses: BTreeMap<String, [u16; 3]>,
}

const GROUPS: [&str; CROWDS] = ["formal", "informal", "servant", "owner", "farmer", "retired", "student", "idle"];
/// No single law moves anything by more than this.
const STRONGEST: i64 = ONE;

fn file<'a, T: Deserialize<'a>>(name: &str, text: &'a str) -> Result<T> {
    serde_json::from_str(text).map_err(|why| format!("{name}: {why}"))
}

/// A decimal of the file as a whole number of parts.
fn parts(value: f64, of: f64) -> i64 {
    (value * of).round() as i64
}

fn lever(name: &str) -> Result<Lever> {
    Lever::read(name).ok_or_else(|| format!("there is no lever called {name}"))
}

fn unique<K: Ord + std::fmt::Debug>(what: &str, keys: impl Iterator<Item = K>) -> Result<()> {
    let mut seen = BTreeSet::new();
    for key in keys {
        if seen.contains(&key) {
            return Err(format!("two {what} have the same number or name: {key:?}"));
        }
        seen.insert(key);
    }
    Ok(())
}

impl Rules {
    /// Reads and checks every file. What is wrong is said in words.
    pub fn read(files: &Files<'_>) -> Result<Self> {
        let offices: Vec<Office> = file::<Offices>("offices", files.offices)?
            .offices
            .into_iter()
            .map(|raw| {
                let powers = raw
                    .powers
                    .iter()
                    .map(|name| Power::read(name).ok_or_else(|| format!("{}: there is no power called {name}", raw.id)))
                    .collect::<Result<_>>()?;
                Ok(Office {
                    level: Level::read(&raw.tier).ok_or_else(|| format!("{}: {} is not a level", raw.id, raw.tier))?,
                    id: raw.id,
                    least: raw.least,
                    elected: raw.chosen == "vote",
                    powers,
                    texts: raw.texts,
                })
            })
            .collect::<Result<_>>()?;
        unique("offices", offices.iter().map(|office| &office.id))?;

        let raw: Laws = file("laws", files.laws)?;
        let kinds: Vec<Kind> = raw
            .types
            .into_iter()
            .map(|raw| Kind {
                number: raw.number,
                id: raw.id,
                majority: raw.majority,
                houses: raw.houses,
                days: raw.days,
                by: raw.by,
                sanction: raw.sanction,
                texts: Texts { pt: raw.pt, en: raw.en },
                notes: Texts { pt: raw.note_pt, en: raw.note_en },
            })
            .collect();
        unique("kinds of law", kinds.iter().map(|kind| kind.number))?;
        for kind in &kinds {
            if let Some(name) = kind.by.iter().find(|name| !offices.iter().any(|office| office.id == **name)) {
                return Err(format!("{}: there is no office called {name}", kind.id));
            }
            if kind.houses > 2 || kind.majority > ONE || (kind.majority >= 0) == (kind.houses == 0) {
                return Err(format!("{}: its vote makes no sense", kind.id));
            }
        }
        let laws: Vec<Law> =
            raw.laws.into_iter().map(|law| read_law(law, &raw.areas, &kinds)).collect::<Result<_>>()?;
        unique("laws", laws.iter().map(|law| law.number))?;
        unique("laws", laws.iter().map(|law| &law.id))?;

        let bodies: Bodies = file("bodies", files.bodies)?;
        unique("ministries", bodies.bodies.iter().map(|body| body.number))?;
        for body in &bodies.bodies {
            if Lever::read(&body.area).and_then(Lever::area).is_none() {
                return Err(format!("{}: {} is not an area of the budget", body.id, body.area));
            }
            if !PROFESSIONS.contains(&body.trade.as_str()) || !(1..=100).contains(&body.share) {
                return Err(format!("{}: its profession or its share is wrong", body.id));
            }
        }
        if !(1..=bodies.bodies.len()).contains(&bodies.starting) {
            return Err("the first ministries are more than all of them".into());
        }
        let works: Works = file("works", files.works)?;
        unique("works", works.works.iter().map(|work| work.number))?;
        if works.stages.len() < 3 {
            return Err("a work needs a beginning, a construction and an end".into());
        }
        for work in &works.works {
            let fine = service(&work.service).is_some() && Level::read(&work.tier).is_some();
            if !fine || work.months == 0 || work.cost <= 0 || !(1..=100).contains(&work.points) {
                return Err(format!("the work {} is wrong", work.id));
            }
        }
        let crises: Vec<CrisisKind> =
            file::<Crises>("crises", files.crises)?.crises.into_iter().map(read_crisis).collect::<Result<_>>()?;
        unique("crises", crises.iter().map(|crisis| crisis.number))?;
        let asks: Asks = file("asks", files.asks)?;
        unique("asks", asks.asks.iter().map(|ask| ask.number))?;
        for ask in &asks.asks {
            let answers = [&ask.yes, &ask.no];
            let calm =
                answers.iter().all(|a| (0..=100).contains(&a.cost) && a.mood.abs() <= 50 && a.points.abs() <= 20);
            if service(&ask.service).is_none() || !["town", "region", "seat"].contains(&ask.level.as_str()) || !calm {
                return Err(format!("the ask {} is wrong", ask.id));
            }
        }
        let parties: Parties = file("parties", files.parties)?;
        unique("parties", parties.parties.iter().map(|party| party.number))?;
        for party in &parties.parties {
            let known = parties.currents.iter().any(|current| current.id == party.current);
            if !known || !(0..=100).contains(&party.economy) || !(0..=100).contains(&party.customs) {
                return Err(format!("the party {} is wrong", party.en));
            }
        }
        let houses: Houses = file("parliaments", files.parliaments)?;
        for (code, [lower, _, parties_there]) in &houses.houses {
            if *lower == 0 || *parties_there == 0 || usize::from(*parties_there) > parties.parties.len() {
                return Err(format!("the parliament of {code} is wrong"));
            }
        }
        Ok(Self {
            offices,
            areas: raw.areas,
            kinds,
            laws,
            bodies: bodies.bodies,
            starting: bodies.starting,
            stages: works.stages,
            works: works.works,
            crises,
            asks: asks.asks,
            currents: parties.currents,
            parties: parties.parties,
            houses: houses.houses,
        })
    }

    pub fn office(&self, id: &str) -> Option<&Office> {
        self.offices.iter().find(|office| office.id == id)
    }

    pub fn law(&self, number: u16) -> Option<&Law> {
        self.laws.iter().find(|law| law.number == number)
    }

    pub fn kind(&self, number: u8) -> Option<&Kind> {
        self.kinds.iter().find(|kind| kind.number == number)
    }

    pub fn kind_called(&self, id: &str) -> Option<&Kind> {
        self.kinds.iter().find(|kind| kind.id == id)
    }

    pub fn body(&self, number: u8) -> Option<&Body> {
        self.bodies.iter().find(|body| body.number == number)
    }

    pub fn work(&self, number: u8) -> Option<&WorkKind> {
        self.works.iter().find(|work| work.number == number)
    }

    pub fn crisis(&self, number: u8) -> Option<&CrisisKind> {
        self.crises.iter().find(|crisis| crisis.number == number)
    }

    pub fn party(&self, number: u8) -> &PartyKind {
        self.parties.iter().find(|party| party.number == number).unwrap_or(&self.parties[0])
    }

    pub fn laws_of(&self, level: Level) -> impl Iterator<Item = &Law> {
        self.laws.iter().filter(move |law| law.level == level)
    }
}

fn read_law(raw: RawLaw, areas: &[Named], kinds: &[Kind]) -> Result<Law> {
    let id = raw.id;
    let wrong = |what: &str| format!("the law {id}: {what}");
    let level = Level::read(&raw.level).ok_or_else(|| wrong("its level does not exist"))?;
    let area = areas.iter().position(|area| area.id == raw.area).ok_or_else(|| wrong("its area does not exist"))?;
    let kinds: Vec<u8> = raw
        .types
        .iter()
        .map(|name| kinds.iter().find(|kind| kind.id == *name).map(|kind| kind.number))
        .collect::<Option<_>>()
        .filter(|kinds: &Vec<u8>| !kinds.is_empty())
        .ok_or_else(|| wrong("its kinds do not exist"))?;
    let position = ["economy", "customs", "nature", "world"].map(|axis| raw.position.get(axis).copied().unwrap_or(0));
    if position.iter().any(|value| value.abs() > 100)
        || !(1..=600).contains(&raw.delay)
        || !(0..=100).contains(&raw.risk)
    {
        return Err(wrong("its position, its delay or its risk is out of the limits"));
    }
    if raw.parameters.is_empty() || raw.parameters.len() > 6 {
        return Err(wrong("it needs one to six parameters"));
    }
    let parameters = raw
        .parameters
        .into_iter()
        .map(|raw| {
            let effects = raw
                .effects
                .iter()
                .map(|(name, value)| Ok((lever(name)?, parts(*value, ONE as f64))))
                .collect::<Result<Vec<_>>>()
                .map_err(|why| wrong(&why))?;
            let [least, most, step, start] =
                [raw.least, raw.most, raw.step, raw.start].map(|value| parts(value, 1000.0));
            let limits = least < most && step > 0 && (least..=most).contains(&start) && most.abs() < 10_000_000;
            let moods = GROUPS.map(|group| raw.moods.get(group).copied().unwrap_or(0));
            let calm =
                effects.iter().all(|(_, value)| value.abs() <= STRONGEST) && moods.iter().all(|m| m.abs() <= 200);
            if !limits || !calm || raw.moods.keys().any(|group| !GROUPS.contains(&group.as_str())) {
                return Err(wrong(&format!("the parameter {} is out of the limits", raw.id)));
            }
            Ok(Parameter {
                id: raw.id,
                unit: raw.unit,
                least,
                most,
                step,
                start,
                against: raw.against,
                effects,
                moods,
                texts: raw.texts,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Law {
        number: raw.number,
        area,
        level,
        kinds,
        position,
        delay: raw.delay,
        risk: raw.risk,
        parameters,
        texts: raw.texts,
        id,
    })
}

fn read_crisis(raw: RawCrisis) -> Result<CrisisKind> {
    let id = raw.id;
    let mut ignore = Vec::new();
    for (name, value) in raw.ignore.iter().filter(|(name, _)| !matches!(name.as_str(), "mood" | "trust")) {
        ignore.push((lever(name).map_err(|why| format!("the crisis {id}: {why}"))?, *value));
    }
    let options = raw
        .options
        .into_iter()
        .map(|raw| {
            let effects =
                raw.effects.iter().map(|(name, value)| Ok((lever(name)?, *value))).collect::<Result<Vec<_>>>()?;
            if !(0..=100).contains(&raw.chance) || raw.mood.abs() > 200 || raw.trust.abs() > 200 || raw.cost.abs() > 5.0
            {
                return Err(format!("the option {} is out of the limits", raw.id));
            }
            Ok(Choice {
                power: Power::read(&raw.power).ok_or_else(|| format!("there is no power called {}", raw.power))?,
                id: raw.id,
                cost: parts(raw.cost, ONE as f64 / 100.0),
                chance: raw.chance,
                mood: raw.mood,
                trust: raw.trust,
                effects,
                texts: Texts { pt: raw.pt, en: raw.en },
                notes: Texts { pt: raw.note_pt, en: raw.note_en },
            })
        })
        .collect::<Result<Vec<_>>>()
        .map_err(|why| format!("the crisis {id}: {why}"))?;
    if options.len() < 2 || options.len() > 4 || raw.days == 0 {
        return Err(format!("the crisis {id} needs two to four options and some days"));
    }
    Ok(CrisisKind {
        number: raw.number,
        event: raw.event,
        days: raw.days,
        ignore,
        ignore_mood: raw.ignore.get("mood").copied().unwrap_or(0),
        ignore_trust: raw.ignore.get("trust").copied().unwrap_or(0),
        options,
        texts: raw.texts,
        id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_covers_the_twelve_areas_and_every_text_has_two_languages() {
        let rules = rules();
        assert_eq!((rules.areas.len(), rules.kinds.len()), (12, 11));
        for (at, area) in rules.areas.iter().enumerate() {
            let count = rules.laws_of(Level::Nation).filter(|law| law.area == at).count();
            assert!(count >= 3, "{} has {count} laws", area.id);
        }
        let mut texts: Vec<&Texts> = rules.laws.iter().map(|law| &law.texts).collect();
        texts.extend(rules.laws.iter().flat_map(|law| law.parameters.iter().map(|parameter| &parameter.texts)));
        texts.extend(rules.bodies.iter().map(|body| &body.texts));
        texts.extend(rules.works.iter().map(|work| &work.texts));
        texts.extend(rules.crises.iter().flat_map(|crisis| crisis.options.iter().map(|option| &option.texts)));
        assert!(
            texts.iter().all(|text| !text.pt.trim().is_empty() && !text.en.trim().is_empty() && text.pt != text.en
                || text.pt.chars().count() < 12)
        );
        assert!(rules.crises.iter().all(|crisis| crisis.options.iter().any(|option| option.power == Power::Crisis)
            || crisis.options.iter().any(|option| option.power == Power::Budget)));
    }

    /// The promise of the phase: a kind of law and an office that nobody programmed.
    #[test]
    fn a_new_law_and_a_new_office_need_no_new_code() {
        let laws = FILES.laws.replacen(
            "\"laws\": [",
            r#""laws": [{"number": 9001, "id": "four-day-week", "area": "labour", "level": "nation", "types": ["ordinary"],
                "position": {"economy": -40}, "delay": 12, "risk": 10, "pt": "Semana de quatro dias", "en": "Four-day week",
                "parameters": [{"id": "days", "unit": "days", "least": 3, "most": 6, "step": 0.5, "start": 5, "against": true,
                "effects": {"productivity": -0.004}, "moods": {"formal": -30}, "pt": "Dias por semana", "en": "Days a week"}]},"#,
            1,
        );
        let offices = FILES.offices.replacen(
            "\"offices\": [",
            r#""offices": [{"id": "regent", "tier": "nation", "least": 40, "chosen": "appointment", "powers": ["veto"],
                "pt": "Regência", "en": "Regency"},"#,
            1,
        );
        let rules = Rules::read(&Files { laws: &laws, offices: &offices, ..FILES }).unwrap();
        assert_eq!(rules.law(9001).unwrap().parameters[0].start, 5000);
        assert!(rules.office("regent").unwrap().powers.contains(&Power::Veto));
    }

    #[test]
    fn a_wrong_file_is_refused_with_a_reason() {
        for (from, to, expected) in [
            ("\"incomeTax\"", "\"moonTax\"", "no lever called moonTax"),
            ("\"number\": 2,\n   \"id\": \"income-tax\"", "\"number\": 1,\n   \"id\": \"income-tax\"", "same number"),
            ("\"area\": \"housing\"", "\"area\": \"space\"", "its area does not exist"),
        ] {
            let laws = FILES.laws.replacen(from, to, 1);
            assert_ne!(laws, FILES.laws, "{from}");
            let why = Rules::read(&Files { laws: &laws, ..FILES }).unwrap_err();
            assert!(why.contains(expected), "{why}");
        }
        let offices = FILES.offices.replacen("\"decree\"", "\"fly\"", 1);
        assert!(Rules::read(&Files { offices: &offices, ..FILES }).unwrap_err().contains("no power called fly"));
    }
}
