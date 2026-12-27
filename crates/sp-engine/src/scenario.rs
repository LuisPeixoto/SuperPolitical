//! A world that somebody prepared (MOD-06): when it begins, what is different, who governs and what there is to reach. It is only data. Everything it
//! changes goes through the same tools of a free world, with the same limits, so a scenario of a stranger can do nothing that a player could not.

use serde::{Deserialize, Serialize};
use sp_core::{CountryId, Date, EventId, PersonId, Topic, codec};
use sp_geo::Geography;
use sp_geo::past::PastYear;
use sp_geopolitics::state::regime;
use sp_government::Refusal;
use sp_people::{NewPlayer, Sex};

use crate::World;
use crate::sandbox::Tool;

pub const FORMAT: u32 = 1;
/// A scenario is a small text. A larger one is refused before it is read.
pub const LARGEST: usize = 256 * 1024;
const MOST_CHANGES: usize = 400;
const MOST_GOALS: usize = 8;

/// Places go by their codes and names, so the same file works with other versions of the data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Scenario {
    pub format: u32,
    pub name: String,
    #[serde(default)]
    pub story: String,
    #[serde(default)]
    pub author: String,
    /// The luck of this world. Parties and people come from it, so everybody who has the file has the same ones.
    pub seed: String,
    /// As in 2040-01-01.
    pub start: String,
    /// `today`, or the name of a past year.
    pub base: String,
    #[serde(default)]
    pub changes: Vec<Change>,
    #[serde(default)]
    pub goals: Vec<Goal>,
    /// Scenes for the life of who plays, as in `data/story`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenes: Vec<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "change", rename_all = "camelCase", deny_unknown_fields)]
pub enum Change {
    /// What a country makes, in percent of how it would begin.
    Product {
        country: String,
        percent: i64,
    },
    /// Tenths of a percent.
    Inflation {
        country: String,
        value: i64,
    },
    Idle {
        country: String,
        value: i64,
    },
    Approval {
        country: String,
        value: i64,
    },
    Forces {
        country: String,
        people: i64,
    },
    /// 0 votes, 1 no vote and 2 a junta.
    Regime {
        country: String,
        regime: u8,
    },
    Bloc {
        country: String,
        bloc: u8,
        joins: bool,
    },
    /// A region, as in “BR/Acre”, governed by another country.
    Border {
        region: String,
        country: String,
    },
    War {
        one: String,
        other: String,
    },
    /// From 0 to 1000.
    Trust {
        one: String,
        other: String,
        value: i16,
    },
    Law {
        country: String,
        law: u16,
        values: Vec<i64>,
    },
    /// The price of a product in the world, in percent.
    Price {
        product: u8,
        percent: i64,
    },
    /// Somebody with a name governs a country from the first day.
    Head {
        country: String,
        given: String,
        family: String,
        female: bool,
        age: i32,
    },
    /// How many people like a party, in tenths of a percent. The others share the rest.
    Party {
        country: String,
        at: u8,
        liked: i64,
    },
}

/// Something to reach.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Goal {
    pub kind: GoalKind,
    #[serde(default)]
    pub country: Option<String>,
    /// The organization of `bloc`.
    #[serde(default)]
    pub bloc: Option<u8>,
    /// In tenths of a percent, or thousandths of a degree for the warming.
    #[serde(default)]
    pub value: i64,
    /// Below the value, and not above it.
    #[serde(default)]
    pub below: bool,
    /// For how many years it has to hold.
    pub years: u32,
    /// The others are extra.
    #[serde(default)]
    pub main: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[repr(u8)]
pub enum GoalKind {
    Inflation,
    Idle,
    Approval,
    Growth,
    Poverty,
    /// The country is in no open conflict.
    Peace,
    /// The country belongs to an organization.
    Bloc,
    /// The world is not warmer than this.
    Warming,
    /// The country has votes.
    Votes,
}

/// A goal in a game that is going on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aim {
    pub kind: u8,
    pub country: Option<CountryId>,
    pub bloc: u8,
    pub value: i64,
    pub below: bool,
    pub years: u32,
    pub main: bool,
    /// Months in a row that it holds.
    pub months: u32,
    pub done: Option<Date>,
}

codec!(Aim { kind, country, bloc, value, below, years, main, months, done });

/// What a game keeps of its scenario.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quest {
    pub name: String,
    pub story: String,
    pub aims: Vec<Aim>,
}

codec!(Quest { name, story, aims });

/// Something of a scenario that cannot be, and in which change or goal it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub what: &'static str,
    pub change: Option<usize>,
    pub goal: Option<usize>,
}

fn problem(what: &'static str) -> Problem {
    Problem { what, change: None, goal: None }
}

fn country(geography: &Geography, code: &str) -> Option<u32> {
    geography.country_by_code(code).map(|country| country.0)
}

/// A region by the code of its country and its name.
fn region(geography: &Geography, path: &str) -> Option<u32> {
    let (code, name) = path.split_once('/')?;
    let country = geography.country_by_code(code)?;
    geography.regions_of(country).find(|&at| geography.regions[at].name == name).map(|at| at as u32)
}

impl Scenario {
    /// Reads a file of anybody. What is not a scenario is refused in words.
    pub fn read(text: &str) -> Result<Self, String> {
        if text.len() > LARGEST {
            return Err("This file is too large for a scenario.".into());
        }
        let one: Self = serde_json::from_str(text).map_err(|why| format!("This is not a scenario: {why}."))?;
        if one.format != FORMAT {
            return Err(format!("This scenario has format {} and this program reads format {FORMAT}.", one.format));
        }
        let long = |text: &str, most: usize| {
            text.chars().count() > most || text.chars().any(|one| one.is_control() && one != '\n')
        };
        if one.name.trim().is_empty()
            || long(&one.name, 60)
            || long(&one.story, 600)
            || long(&one.author, 60)
            || long(&one.seed, 60)
            || one.seed.trim().is_empty()
        {
            return Err("The name, the story, the author or the seed of this scenario is not right.".into());
        }
        if one.changes.len() > MOST_CHANGES || one.goals.len() > MOST_GOALS {
            return Err("This scenario has too many changes or goals.".into());
        }
        Ok(one)
    }

    pub fn past(&self) -> Option<&'static PastYear> {
        sp_geo::past::past_year(&self.base)
    }

    pub fn start(&self) -> Option<Date> {
        self.start.parse().ok().filter(|day: &Date| (1945..=2100).contains(&day.year()))
    }

    /// The text of its scenes, as a game keeps it.
    pub fn pack(&self) -> Option<String> {
        (!self.scenes.is_empty()).then(|| serde_json::to_string(&self.scenes).unwrap_or_default())
    }

    /// What is wrong with its scenes, in words.
    pub fn scene_faults(&self) -> Vec<String> {
        self.pack().and_then(|text| sp_story::packs::install(&text).err()).unwrap_or_default()
    }

    /// What can be known without making the world.
    pub fn problems(&self, geography: &Geography) -> Vec<Problem> {
        let mut found = Vec::new();
        if !self.scene_faults().is_empty() {
            found.push(problem("scenes"));
        }
        if self.start().is_none() {
            found.push(problem("start"));
        }
        if self.base != "today" && self.past().is_none() {
            found.push(problem("base"));
        }
        for (at, change) in self.changes.iter().enumerate() {
            let what = match change {
                Change::Border { region: path, country: code } => {
                    let there = region(geography, path).is_some();
                    if !there { Some("region") } else { country(geography, code).is_none().then_some("country") }
                }
                Change::War { one, other } | Change::Trust { one, other, .. } => {
                    [one, other].into_iter().any(|code| country(geography, code).is_none()).then_some("country")
                }
                Change::Price { .. } => None,
                Change::Head { country: code, given, family, age, .. } => {
                    let named = [given, family].iter().all(|name| {
                        !name.trim().is_empty() && name.chars().count() <= 24 && !name.chars().any(char::is_control)
                    });
                    if country(geography, code).is_none() {
                        Some("country")
                    } else {
                        (!named || !(18..=95).contains(age)).then_some("person")
                    }
                }
                Change::Product { country: code, .. }
                | Change::Inflation { country: code, .. }
                | Change::Idle { country: code, .. }
                | Change::Approval { country: code, .. }
                | Change::Forces { country: code, .. }
                | Change::Regime { country: code, .. }
                | Change::Bloc { country: code, .. }
                | Change::Law { country: code, .. }
                | Change::Party { country: code, .. } => country(geography, code).is_none().then_some("country"),
            };
            found.extend(what.map(|what| Problem { what, change: Some(at), goal: None }));
        }
        for (at, goal) in self.goals.iter().enumerate() {
            let needs = !matches!(goal.kind, GoalKind::Warming);
            let there = goal.country.as_ref().is_some_and(|code| country(geography, code).is_some());
            let bloc = goal.kind != GoalKind::Bloc
                || goal.bloc.is_some_and(|bloc| sp_geopolitics::rules::world_rules().organization(bloc).is_some());
            if (needs && !there) || !bloc || goal.years > 100 {
                found.push(Problem { what: "goal", change: None, goal: Some(at) });
            }
        }
        found
    }
}

impl World {
    /// The world of a past year: how countries were governed, who was in which organization and who trusted who.
    pub fn begin_in_the_past(&mut self, year: &PastYear) {
        let geography = self.shared_geography();
        let codes = |codes: &[String]| -> Vec<CountryId> {
            codes
                .iter()
                .filter_map(|code| geography.country_by_code(code))
                .filter(|&id| self.state().economy.nations[id.index()].active)
                .collect()
        };
        let regimes = [(codes(&year.no_votes), regime::NO_VOTE), (codes(&year.juntas), regime::JUNTA)];
        let friends: Vec<Vec<CountryId>> = year.friends.iter().map(|group| codes(group)).collect();
        let rivals: Vec<_> = year.rivals.iter().map(|one| (codes(&one.0), codes(&one.1), one.2)).collect();
        let members: Vec<_> = year.organizations.iter().map(|one| (one.number, codes(&one.members))).collect();
        self.with_affairs(|affairs, governments, scene| {
            for (countries, regime) in regimes {
                for country in countries {
                    if affairs.postures[country.index()].regime != regime {
                        affairs.change_regime(scene, governments, country, regime, EventId(0));
                    }
                }
            }
            for (number, members) in members {
                affairs.set_members(number, members);
            }
            for group in &friends {
                for (at, &one) in group.iter().enumerate() {
                    for &other in &group[at + 1..] {
                        affairs.ties.begin(one, other, 760, 40);
                    }
                }
            }
            for (these, those, tension) in rivals {
                for &one in &these {
                    for &other in those.iter().filter(|&&other| other != one) {
                        affairs.ties.begin(one, other, (1_000 - tension) / 2, tension);
                    }
                }
            }
        });
        self.state_mut().progress.begin_at(year.warming);
    }

    /// Puts a scenario in a world that was just made. The answer has what could not be done.
    pub fn begin_scenario(&mut self, scenario: &Scenario) -> Vec<Problem> {
        let geography = self.shared_geography();
        let mut problems = scenario.problems(&geography);
        let free = self.state().free;
        self.set_free();
        if let Some(text) = scenario.pack()
            && self.add_scenes(&text).is_err()
            && !problems.iter().any(|one| one.what == "scenes")
        {
            problems.push(problem("scenes"));
        }
        let broken: Vec<usize> = problems.iter().filter_map(|problem| problem.change).collect();
        for (at, change) in scenario.changes.iter().enumerate().filter(|(at, _)| !broken.contains(at)) {
            if let Err(why) = self.put(&geography, change) {
                let what = if why == Refusal::OutOfLimits { "limits" } else { "refused" };
                problems.push(Problem { what, change: Some(at), goal: None });
            }
        }
        let aims = scenario
            .goals
            .iter()
            .map(|goal| Aim {
                kind: goal.kind as u8,
                country: goal.country.as_ref().and_then(|code| geography.country_by_code(code)),
                bloc: goal.bloc.unwrap_or(0),
                value: goal.value,
                below: goal.below,
                years: goal.years,
                main: goal.main,
                months: 0,
                done: None,
            })
            .collect();
        let state = self.state_mut();
        state.quest = Some(Quest { name: scenario.name.clone(), story: scenario.story.clone(), aims });
        // The hand that prepared the world is not a decision of who plays in it.
        state.free = free;
        state.orders.clear();
        problems
    }

    fn put(&mut self, geography: &Geography, change: &Change) -> Result<(), Refusal> {
        let id = |code: &String| country(geography, code).ok_or(Refusal::Gone);
        let tool = match change {
            Change::Product { country, percent } => Tool::Product { country: id(country)?, percent: *percent },
            Change::Inflation { country, value } => Tool::Inflation { country: id(country)?, value: *value },
            Change::Idle { country, value } => Tool::Idle { country: id(country)?, value: *value },
            Change::Approval { country, value } => Tool::Approval { country: id(country)?, value: *value },
            Change::Forces { country, people } => Tool::Forces { country: id(country)?, people: *people },
            Change::Regime { country, regime } => {
                let country = id(country)?;
                if self.state().affairs.postures[country as usize].regime == *regime {
                    return Ok(());
                }
                Tool::Regime { country, regime: *regime }
            }
            Change::Bloc { country, bloc, joins } => Tool::Bloc { country: id(country)?, bloc: *bloc, joins: *joins },
            Change::Border { region: path, country } => {
                Tool::Border { region: region(geography, path).ok_or(Refusal::Gone)?, country: id(country)? }
            }
            Change::War { one, other } => Tool::War { one: id(one)?, other: id(other)? },
            Change::Law { country, law, values } => {
                Tool::Law { country: id(country)?, law: *law, values: values.clone() }
            }
            Change::Price { product, percent } => Tool::Price { product: *product, percent: *percent },
            Change::Trust { one, other, value } => {
                if !(0..=1000).contains(value) || one == other {
                    return Err(Refusal::OutOfLimits);
                }
                let (one, other) = (CountryId(id(one)?), CountryId(id(other)?));
                self.with_affairs(|affairs, _, _| affairs.ties.begin(one, other, *value, 1_000 - *value));
                return Ok(());
            }
            Change::Party { country, at, liked } => {
                let country = CountryId(id(country)?);
                if !(0..=950).contains(liked) {
                    return Err(Refusal::OutOfLimits);
                }
                let parties = &mut self.state_mut().governments.nations[country.index()].parliament.parties;
                let one = usize::from(*at);
                if one >= parties.len() {
                    return Err(Refusal::Gone);
                }
                let others: i64 =
                    parties.iter().enumerate().filter(|&(at, _)| at != one).map(|(_, one)| one.liked).sum();
                for (at, party) in parties.iter_mut().enumerate() {
                    party.liked = if at == one {
                        liked * 1_000
                    } else {
                        sp_core::scale(1_000_000 - liked * 1_000, party.liked, others.max(1))
                    };
                }
                return Ok(());
            }
            Change::Head { country, given, family, female, age } => {
                return self.put_head(CountryId(id(country)?), given, family, *female, *age);
            }
        };
        self.shape(&tool).map(|_| ())
    }

    /// Somebody with a name of their own governs a country from the first day.
    fn put_head(
        &mut self,
        country: CountryId,
        given: &str,
        family: &str,
        female: bool,
        age: i32,
    ) -> Result<(), Refusal> {
        let geography = self.shared_geography();
        if !self.state().economy.nations[country.index()].active {
            return Err(Refusal::Gone);
        }
        let home = geography.municipalities_of(country).start;
        let holder =
            self.state().offices.holder(&geography, sp_core::Place::Country(country)).map(|(person, ..)| person);
        let like = holder.unwrap_or(PersonId(0));
        let traits = self.state().people.traits(&geography, self.seed(), like);
        let new = NewPlayer {
            given: given.trim().into(),
            family: family.trim().into(),
            sex: if female { Sex::Female } else { Sex::Male },
            birth: self.today().plus_years(-age).plus_days(-150),
            home: sp_core::MunicipalityId::from_index(home),
            traits,
            mortal: true,
            office: None,
        };
        let person = self.state_mut().people.cast(&geography, new, EventId(0));
        let cause = self.state().memory.of(Some(country), Topic::Government);
        self.replace_head(country, Some(person), cause);
        Ok(())
    }

    /// Looks at the goals once in a month.
    pub(crate) fn follow_quest(&mut self) {
        let Some(mut quest) = self.state_mut().quest.take() else { return };
        let today = self.today();
        for aim in quest.aims.iter_mut().filter(|aim| aim.done.is_none()) {
            aim.months = if self.holds(aim) { aim.months + 1 } else { 0 };
            if aim.months > aim.years * 12 {
                aim.done = Some(today);
            }
        }
        self.state_mut().quest = Some(quest);
    }

    /// The number a goal looks at today, in its own unit. None is a goal that is only true or not.
    pub fn measure_of(&self, aim: &Aim) -> Option<i64> {
        use crate::statistics::Series;
        let state = self.state();
        if aim.kind == GoalKind::Warming as u8 {
            return Some(state.progress.warming);
        }
        let country = aim.country?;
        let now = |series| state.statistics.ago(series, country, 0) / 1_000;
        match aim.kind {
            kind if kind == GoalKind::Inflation as u8 => Some(now(Series::Inflation)),
            kind if kind == GoalKind::Idle as u8 => Some(state.economy.nations[country.index()].idle() / 1_000),
            kind if kind == GoalKind::Approval as u8 => Some(state.society.climates[country.index()].approval / 1_000),
            kind if kind == GoalKind::Growth as u8 => Some(state.economy.nations[country.index()].growth() / 1_000),
            kind if kind == GoalKind::Poverty as u8 => Some(now(Series::Poverty)),
            _ => None,
        }
    }

    pub fn holds(&self, aim: &Aim) -> bool {
        if let Some(now) = self.measure_of(aim) {
            return if aim.below { now <= aim.value } else { now >= aim.value };
        }
        let Some(country) = aim.country else { return false };
        let affairs = &self.state().affairs;
        match aim.kind {
            kind if kind == GoalKind::Peace as u8 => {
                !affairs.conflicts.iter().any(|one| one.is_open() && one.side_of(country).is_some())
            }
            kind if kind == GoalKind::Bloc as u8 => {
                affairs.bloc(aim.bloc).is_some_and(|bloc| bloc.members.binary_search(&country).is_ok())
            }
            _ => affairs.postures[country.index()].regime == regime::VOTES,
        }
    }
}
