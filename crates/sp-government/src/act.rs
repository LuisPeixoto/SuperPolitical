//! What the player can decide. Each action asks the same questions as the ones of everybody else: whether the office may do it, whether there is
//! strength left to do it, and what it costs. What was refused changes nothing (GOV-01, SIM-06).

use std::fmt;

use serde::{Deserialize, Serialize};
use sp_core::codec;
use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventId, EventKind, MunicipalityId, News, PersonId, Place, Random, RegionId,
    Topic, scale, toward,
};
use sp_economy::Area;
use sp_geo::Geography;
use sp_society::Service;

use crate::law::{self, Bill, NEGOTIATION, SANCTION, Step, VOTE};
use crate::parliament::{Parliament, Tally};
use crate::rules::{Law, Level, Office, Power, Rules};
use crate::run::{Scene, price_of_votes, skill_for};
use crate::state::{Government, Governments, Ministry, byte_of, value_of};

/// The office of the player and what goes with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Me {
    pub person: PersonId,
    /// Its name in the rules.
    pub office: String,
    pub place: Place,
    pub since: Date,
    /// How much they can still ask of others, from 0 to 100,000. It comes back every month.
    pub capital: i64,
    /// What people of the place think of them, in thousandths.
    pub fame: i64,
    /// The position of their party in the parliament of the country.
    pub party: Option<u8>,
    /// The assembly of a region or the council of a city.
    pub council: Option<Parliament>,
    /// Who runs each part of a region or a city.
    pub team: Vec<Ministry>,
    pub asks: Vec<Ask>,
    pub shortlist: Vec<Candidate>,
    pub talks: Vec<Talk>,
    /// How much each area of the budget was already moved this year, in thousandths.
    pub moved: Vec<i64>,
    /// What was found when looking at the accounts of the city: contract, how strange, and when.
    pub found: Vec<Finding>,
}

codec!(Me { person, office, place, since, capital, fame, party, council, team, asks, shortlist, talks, moved, found });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    pub number: u32,
    pub kind: u8,
    pub since: Date,
    pub due: Date,
}

codec!(Ask { number, kind, since, due });

/// Somebody who would take a place in the government.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub body: u8,
    pub person: PersonId,
    pub party: Option<u8>,
}

codec!(Candidate { body, person, party });

/// Something a region and the capital are talking about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Talk {
    pub region: u32,
    /// Its position in `TOPICS`.
    pub topic: u8,
    pub since: Date,
    /// 0 is open, 1 agreed and 2 refused.
    pub state: u8,
}

codec!(Talk { region, topic, since, state });

/// What regions and the capital talk about: debt, money for works and help with safety.
pub const TALKS: [&str; 3] = ["debt", "works", "police"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finding {
    pub contract: u8,
    /// From 0 (clean) to 100.
    pub strange: u8,
    pub day: Date,
}

codec!(Finding { contract, strange, day });

/// Contracts of a city hall that a councillor can look at.
pub const CONTRACTS: [&str; 6] = ["meals", "theatre", "payroll", "rubbish", "buses", "medicines"];

/// What a decision was meant to move and what happened (REL-05).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub number: u32,
    pub day: Date,
    /// What was done, as it was asked.
    pub act: String,
    pub event: EventId,
    pub metric: u8,
    /// How much it was meant to move, in the unit of the metric, and in how many months.
    pub expected: i64,
    pub months: u16,
    pub before: i64,
    /// How much it moved, when the day came.
    pub seen: Option<i64>,
}

codec!(Decision { number, day, act, event, metric, expected, months, before, seen });

/// What can be measured before and after a decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[repr(u8)]
pub enum Metric {
    Approval,
    Inflation,
    Idle,
    Debt,
    /// Votes of the parties of the government in the lower house.
    Votes,
    Violence,
    Trust,
    Service,
    Fame,
    Nothing,
}

impl Metric {
    pub const ALL: [Self; 10] = [
        Self::Approval,
        Self::Inflation,
        Self::Idle,
        Self::Debt,
        Self::Votes,
        Self::Violence,
        Self::Trust,
        Self::Service,
        Self::Fame,
        Self::Nothing,
    ];
}

/// Everything the player can do with an office.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "camelCase", deny_unknown_fields)]
pub enum Act {
    /// Brings a law, a decree or a repeal.
    Propose {
        law: u16,
        kind: u8,
        values: Vec<i64>,
    },
    Sign {
        bill: u32,
    },
    Veto {
        bill: u32,
    },
    /// The vote happens tomorrow.
    CallVote {
        bill: u32,
    },
    /// Two more weeks to negotiate.
    Postpone {
        bill: u32,
    },
    Withdraw {
        bill: u32,
    },
    /// A conversation with who leads a party.
    Persuade {
        bill: u32,
        party: u8,
    },
    /// Money for the works a party asks for.
    Offer {
        bill: u32,
        party: u8,
    },
    /// How somebody with a seat votes.
    Vote {
        bill: u32,
        yes: bool,
    },
    /// Looks for people who could run a ministry.
    Search {
        body: u8,
    },
    Appoint {
        body: u8,
        person: u32,
    },
    Dismiss {
        body: u8,
    },
    Power {
        body: u8,
        power: u8,
    },
    Create {
        body: u8,
    },
    Merge {
        body: u8,
        into: u8,
    },
    Close {
        body: u8,
    },
    Invite {
        party: u8,
    },
    Expel {
        party: u8,
    },
    /// Two ministers do not agree: somebody listens to both.
    Mediate {
        body: u8,
    },
    /// More or less money for an area of the budget, in thousandths.
    Budget {
        area: u8,
        change: i64,
    },
    /// How a city divides its money, out of 250.
    Divide {
        shares: Vec<u8>,
    },
    Build {
        work: u8,
        town: u32,
    },
    /// What to do with a work that stopped: 0 talk to the workers, 1 change the company, 2 build it directly, 3 investigate.
    Unblock {
        work: u32,
        how: u8,
    },
    Decide {
        choice: u8,
    },
    Negotiate {
        region: u32,
        topic: u8,
    },
    Answer {
        ask: u32,
        yes: bool,
    },
    Inspect {
        contract: u8,
    },
}

/// Why something cannot be done. The interface has the words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Refusal {
    /// There is no office.
    NoOffice,
    /// The office does not have this power.
    NotYourPower,
    /// This law belongs to another level of government.
    OtherLevel,
    /// This kind of law cannot be started by this office.
    WrongKind,
    /// Too little strength left this month.
    NoCapital,
    /// There is no money for it.
    NoMoney,
    /// What was asked for does not exist, or is over.
    Gone,
    /// It was already done.
    Already,
    /// The values are out of the limits.
    OutOfLimits,
    /// It is not the time for it.
    NotNow,
    /// The law asks for more years of life.
    TooYoung,
    /// Nobody runs without a party here.
    NoParty,
    /// The party prefers somebody else.
    NotWanted,
    /// The law does not allow another term.
    NoMoreTerms,
    /// A court or a parliament does not let them run.
    Barred,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "refused: {self:?}")
    }
}

type Done = Result<EventId, Refusal>;

impl Act {
    pub fn power(&self) -> Power {
        match self {
            Self::Propose { .. } => Power::Propose,
            Self::Sign { .. } => Power::Sanction,
            Self::Veto { .. } => Power::Veto,
            Self::CallVote { .. } | Self::Postpone { .. } => Power::CallVote,
            Self::Withdraw { .. } => Power::Propose,
            Self::Persuade { .. } => Power::Persuade,
            Self::Offer { .. } | Self::Invite { .. } | Self::Expel { .. } => Power::Offer,
            Self::Vote { .. } => Power::Vote,
            Self::Search { .. } | Self::Appoint { .. } => Power::Appoint,
            Self::Dismiss { .. } => Power::Dismiss,
            Self::Power { .. } => Power::Appoint,
            Self::Create { .. } | Self::Merge { .. } | Self::Close { .. } => Power::Body,
            Self::Mediate { .. } => Power::Mediate,
            Self::Budget { .. } | Self::Divide { .. } => Power::Budget,
            Self::Build { .. } | Self::Unblock { .. } => Power::Work,
            Self::Decide { .. } => Power::Crisis,
            Self::Negotiate { .. } => Power::Negotiate,
            Self::Answer { .. } => Power::Listen,
            Self::Inspect { .. } => Power::Inspect,
        }
    }

    /// How much strength it takes, out of 100.
    pub fn price(&self) -> i64 {
        match self {
            Self::Propose { .. } => 6,
            Self::Veto { .. } | Self::Create { .. } | Self::Merge { .. } | Self::Close { .. } => 8,
            Self::Persuade { .. } | Self::Mediate { .. } | Self::Negotiate { .. } | Self::Inspect { .. } => 4,
            Self::CallVote { .. } | Self::Postpone { .. } | Self::Expel { .. } | Self::Dismiss { .. } => 3,
            Self::Unblock { .. } | Self::Build { .. } => 3,
            Self::Offer { .. } | Self::Invite { .. } => 2,
            _ => 0,
        }
    }
}

impl Me {
    pub fn rule<'r>(&self, rules: &'r Rules) -> Option<&'r Office> {
        rules.office(&self.office)
    }

    /// Whether they are the head of a place, and not one of many with a seat.
    pub fn governs(&self, rules: &Rules) -> bool {
        self.rule(rules).is_some_and(|office| office.powers.contains(&Power::Sanction))
    }

    pub fn level(&self) -> Level {
        match self.place {
            Place::Region(_) => Level::Region,
            Place::Municipality(_) => Level::Town,
            _ => Level::Nation,
        }
    }

    pub fn country(&self, geography: &Geography) -> CountryId {
        match self.place {
            Place::Country(id) => id,
            Place::Region(id) => geography.regions[id.index()].country,
            Place::Municipality(id) => geography.country_of(id),
            Place::World | Place::Locality(_) => CountryId(0),
        }
    }

    pub fn fits(&self, geography: &Geography, rules: &Rules, people: usize) -> bool {
        let place = match self.place {
            Place::Country(id) => id.index() < geography.countries.len(),
            Place::Region(id) => id.index() < geography.regions.len(),
            Place::Municipality(id) => id.index() < geography.municipalities.names.len(),
            Place::World | Place::Locality(_) => false,
        };
        place
            && self.person.index() < people
            && self.rule(rules).is_some()
            && (0..=100_000).contains(&self.capital)
            && (0..=1000).contains(&self.fame)
            && self.council.as_ref().is_none_or(|council| council.fits(rules, people))
            && self.team.iter().all(|post| post.minister.index() < people && rules.body(post.body).is_some())
            && self.asks.iter().all(|ask| rules.asks.iter().any(|kind| kind.number == ask.kind))
            && self.shortlist.iter().all(|one| one.person.index() < people)
            && self.talks.iter().all(|talk| (talk.region as usize) < geography.regions.len() && talk.topic < 3)
            && self.moved.len() == Area::COUNT
    }
}

/// How many sit in the council of a city or in the assembly of a region.
pub fn council_size(level: Level, people: u64) -> u16 {
    let steps: &[(u64, u16)] = if level == Level::Town {
        &[(15_000, 9), (50_000, 13), (120_000, 17), (300_000, 21), (600_000, 25), (1_200_000, 33), (3_000_000, 41)]
    } else {
        &[(1_000_000, 24), (3_000_000, 36), (8_000_000, 48), (17_500_000, 70)]
    };
    steps.iter().find(|(most, _)| people <= *most).map_or(if level == Level::Town { 55 } else { 94 }, |(_, size)| *size)
}

/// Areas a city or a region has somebody for.
const TEAM: [&str; 5] = ["civil", "health", "education", "transport", "justice"];

impl Governments {
    /// The player takes an office. Their party is the one they are closest to, unless they already have one.
    pub fn take_office(&mut self, scene: &mut Scene<'_>, person: PersonId, office: &str, place: Place, cause: EventId) {
        let country = match place {
            Place::Country(id) => id,
            Place::Region(id) => scene.geography.regions[id.index()].country,
            Place::Municipality(id) => scene.geography.country_of(id),
            Place::World | Place::Locality(_) => return,
        };
        let party = self.me.as_ref().and_then(|me| me.party).or_else(|| {
            let traits = scene.traits(person);
            self.nations[country.index()].parliament.natural(scene.seed, person, &traits).map(|at| at as u8)
        });
        let mut me = Me {
            person,
            office: office.into(),
            place,
            since: scene.day,
            capital: 60_000,
            fame: 450,
            party,
            council: None,
            team: Vec::new(),
            asks: Vec::new(),
            shortlist: Vec::new(),
            talks: Vec::new(),
            moved: vec![0; Area::COUNT],
            found: Vec::new(),
        };
        let level = me.level();
        if level != Level::Nation {
            me.council = Some(self.new_council(scene, country, place, level, party));
            if me.governs(scene.rules) {
                let government = &self.nations[country.index()];
                for body in TEAM.iter().filter_map(|id| scene.rules.bodies.iter().find(|body| body.id == *id)) {
                    let post = government.name_minister(scene, country, body.number, None, cause, true);
                    me.team.push(post);
                }
            }
        }
        self.me = Some(me);
        if level == Level::Nation && self.is_mine(country) {
            self.nations[country.index()].form(scene, country, cause, false);
            if let Some(party) = party {
                self.nations[country.index()].head = Some(party);
            }
        }
    }

    /// The parties of the country in a smaller room, with the luck of the place.
    fn new_council(
        &self,
        scene: &mut Scene<'_>,
        country: CountryId,
        place: Place,
        level: Level,
        mine: Option<u8>,
    ) -> Parliament {
        let (people, entity) = match place {
            Place::Region(id) => {
                (scene.population.of_towns(scene.geography.municipalities_of_region(id)), id.0 | 1 << 30)
            }
            Place::Municipality(id) => (scene.population.of(id), id.0 | 1 << 29),
            _ => (0, 0),
        };
        let national = &self.nations[country.index()].parliament;
        let mut random = scene.random(stream::PARTIES, entity);
        let size = council_size(level, people);
        let weights: Vec<u64> = national
            .parties
            .iter()
            .map(|party| party.liked as u64 / 1000 * u64::from(300 + random.below(1_400)) + 1)
            .collect();
        let seats = sp_core::apportion(u64::from(size), &weights).into_iter().map(|seats| seats as u16).collect();
        let mut council = Parliament {
            parties: national.parties.clone(),
            seats: [seats, vec![0; national.parties.len()]],
            legislature: entity,
        };
        let own = mine.and_then(|at| national.parties.get(usize::from(at))).cloned();
        for (at, party) in council.parties.iter_mut().enumerate() {
            let close = own.as_ref().map_or(55, |own| party.close_to(own));
            party.bond = (close * 8 - 60 + i64::from(random.below(101)) - 50).clamp(50, 950);
            party.inside = Some(at as u8) == mine || party.bond > 640;
            party.leader = None;
        }
        council
    }

    /// Whether the player may do something now. Nothing changes.
    pub fn may(&self, scene: &Scene<'_>, act: &Act) -> Result<(), Refusal> {
        let me = self.me.as_ref().ok_or(Refusal::NoOffice)?;
        let office = me.rule(scene.rules).ok_or(Refusal::NoOffice)?;
        if !office.powers.contains(&act.power()) {
            return Err(Refusal::NotYourPower);
        }
        if me.capital < act.price() * 1000 {
            return Err(Refusal::NoCapital);
        }
        if let Act::Propose { law, kind, values } = act {
            let law = scene.rules.law(*law).ok_or(Refusal::Gone)?;
            let kind = scene.rules.kind(*kind).ok_or(Refusal::WrongKind)?;
            if law.level != me.level() {
                return Err(Refusal::OtherLevel);
            }
            let fits = law.kinds.contains(&kind.number) || kind.id == "repeal";
            if !fits || !kind.by.contains(&office.id) {
                return Err(Refusal::WrongKind);
            }
            if kind.houses == 0 && !office.powers.contains(&Power::Decree) {
                return Err(Refusal::NotYourPower);
            }
            let values = law::check(law, values).map_err(|_| Refusal::OutOfLimits)?;
            let today = self.values_here(scene, law);
            if values == today {
                return Err(Refusal::Already);
            }
            let bills = if me.level() == Level::Nation {
                &self.nations[me.country(scene.geography).index()].bills
            } else {
                &self.local_bills
            };
            if bills.iter().any(|bill| bill.law == law.number && bill.author == me.person) {
                return Err(Refusal::Already);
            }
        }
        if let Act::Decide { choice } = act {
            let crisis = self.nations[me.country(scene.geography).index()].crisis.ok_or(Refusal::Gone)?;
            let option = scene.rules.crisis(crisis.kind).and_then(|kind| kind.options.get(usize::from(*choice)));
            if !office.powers.contains(&option.ok_or(Refusal::Gone)?.power) {
                return Err(Refusal::NotYourPower);
            }
        }
        Ok(())
    }

    /// Where a law is today in the place of the player.
    pub fn values_here(&self, scene: &Scene<'_>, law: &Law) -> Vec<i64> {
        let Some(me) = &self.me else { return law::starting(law) };
        match me.place {
            Place::Region(id) => vec![self.local_value(scene, Level::Region, id.index(), law)],
            Place::Municipality(id) => vec![self.local_value(scene, Level::Town, id.index(), law)],
            _ => self.nations[me.country(scene.geography).index()].values(law),
        }
    }

    fn local_value(&self, scene: &Scene<'_>, level: Level, place: usize, law: &Law) -> i64 {
        let at = scene.rules.laws_of(level).position(|line| line.number == law.number).unwrap_or(0);
        value_of(law, self.local.of(scene.rules, level, place)[at])
    }

    /// Does it, when it may be done.
    pub fn act(&mut self, scene: &mut Scene<'_>, act: &Act) -> Done {
        self.may(scene, act)?;
        let country = self.me.as_ref().ok_or(Refusal::NoOffice)?.country(scene.geography);
        let metric = self.measure_for(scene, act);
        let before = self.measure(scene, metric.0);
        let event = self.carry_out(scene, country, act)?;
        let me = self.me.as_mut().ok_or(Refusal::NoOffice)?;
        me.capital = (me.capital - act.price() * 1000).max(0);
        if !matches!(act, Act::Search { .. } | Act::Power { .. }) {
            self.decisions.push(Decision {
                number: self.decisions.len() as u32 + 1,
                day: scene.day,
                act: serde_json::to_string(act).unwrap_or_default(),
                event,
                metric: metric.0 as u8,
                expected: metric.1,
                months: metric.2,
                before,
                seen: None,
            });
        }
        Ok(event)
    }

    fn carry_out(&mut self, scene: &mut Scene<'_>, country: CountryId, act: &Act) -> Done {
        let me = self.me.clone().ok_or(Refusal::NoOffice)?;
        let governs = me.governs(scene.rules);
        match act {
            Act::Propose { law, kind, values } => {
                let law = scene.rules.law(*law).ok_or(Refusal::Gone)?;
                let kind = scene.rules.kind(*kind).ok_or(Refusal::WrongKind)?;
                let values = law::check(law, values).map_err(|_| Refusal::OutOfLimits)?;
                let party_kind =
                    me.party.map(|at| self.nations[country.index()].parliament.parties[usize::from(at)].kind);
                let party = if governs { None } else { party_kind };
                let cause = decided(scene, &me, country, EffectKind::Law, i64::from(law.number));
                if me.level() == Level::Nation {
                    self.nations[country.index()].propose(
                        scene,
                        country,
                        law,
                        kind,
                        values,
                        me.person,
                        party,
                        Some(cause),
                    );
                } else {
                    let before = self.values_here(scene, law);
                    let government = &mut self.nations[country.index()];
                    let number = government.next;
                    government.next += 1;
                    self.local_bills.push(Bill::new(
                        number, law, kind, me.place, before, values, me.person, party, scene.day, cause,
                    ));
                }
                Ok(cause)
            }
            Act::Sign { bill } => {
                let day = scene.day;
                let rules = scene.rules;
                let bill =
                    self.bill_mut(&me, country, *bill).filter(|bill| bill.stage == SANCTION).ok_or(Refusal::Gone)?;
                let kind = rules.kind(bill.kind).ok_or(Refusal::Gone)?;
                bill.sign(kind, day);
                let (law, event) = (bill.law, bill.event);
                Ok(decided_because(scene, &me, country, EffectKind::Law, i64::from(law), event))
            }
            Act::Veto { bill } => {
                let bills = self.bills_mut(&me, country);
                let at =
                    bills.iter().position(|one| one.number == *bill && one.stage == SANCTION).ok_or(Refusal::Gone)?;
                let bill = bills.remove(at);
                let event = decided_because(scene, &me, country, EffectKind::Law, i64::from(bill.law), bill.event);
                if me.level() == Level::Nation {
                    self.nations[country.index()].veto(scene, country, bill);
                }
                Ok(event)
            }
            Act::CallVote { bill } | Act::Postpone { bill } => {
                let day = scene.day;
                let now = matches!(act, Act::CallVote { .. });
                let bill = self
                    .bill_mut(&me, country, *bill)
                    .filter(|bill| matches!(bill.stage, NEGOTIATION | VOTE))
                    .ok_or(Refusal::NotNow)?;
                bill.stage = if now { VOTE } else { NEGOTIATION };
                bill.due = day.plus_days(if now { 1 } else { 14 });
                let (law, event) = (bill.law, bill.event);
                Ok(decided_because(scene, &me, country, EffectKind::Law, i64::from(law), event))
            }
            Act::Withdraw { bill } => {
                let person = me.person;
                let bills = self.bills_mut(&me, country);
                let at =
                    bills.iter().position(|one| one.number == *bill && one.author == person).ok_or(Refusal::Gone)?;
                let bill = bills.remove(at);
                Ok(decided_because(scene, &me, country, EffectKind::Law, i64::from(bill.law), bill.event))
            }
            Act::Persuade { bill, party } => self.persuade(scene, &me, country, *bill, usize::from(*party)),
            Act::Offer { bill, party } => self.offer(scene, &me, country, *bill, usize::from(*party)),
            Act::Vote { bill, yes } => {
                let count = self.nations[country.index()].parliament.parties.len();
                let at = usize::from(me.party.ok_or(Refusal::NotNow)?);
                let bill = self.bill_mut(&me, country, *bill).filter(|bill| bill.stage <= VOTE).ok_or(Refusal::Gone)?;
                bill.offers.resize(count, 0);
                // One vote, and the friends who follow it.
                bill.offers[at] = (bill.offers[at] + if *yes { 6 } else { -6 }).clamp(-90, 90);
                let (law, event) = (bill.law, bill.event);
                Ok(decided_because(scene, &me, country, EffectKind::Law, i64::from(law), event))
            }
            Act::Search { body } => self.search(scene, &me, country, *body),
            Act::Appoint { body, person } => self.appoint(scene, &me, country, *body, *person),
            Act::Dismiss { body } => {
                if me.level() == Level::Nation {
                    let government = &mut self.nations[country.index()];
                    let at = government.post(*body)?;
                    let event = government.dismiss(scene, country, at);
                    if let Some(party) = government.ministries[at].party.map(usize::from) {
                        let party = &mut government.parliament.parties[party];
                        party.bond = (party.bond - 70).max(0);
                    }
                    let next = government.name_minister(scene, country, *body, None, event, true);
                    // Until somebody is chosen, a civil servant keeps the ministry open.
                    government.ministries[at] = Ministry { record: next.record.min(45), power: 20, ..next };
                    Ok(event)
                } else {
                    let post = self.team_post(*body)?;
                    let event = decided(scene, &me, country, EffectKind::Body, i64::from(*body));
                    let next = self.nations[country.index()].name_minister(scene, country, *body, None, event, true);
                    self.me.as_mut().ok_or(Refusal::NoOffice)?.team[post] = Ministry { record: 40, power: 20, ..next };
                    Ok(event)
                }
            }
            Act::Power { body, power } => {
                if *power > 100 {
                    return Err(Refusal::OutOfLimits);
                }
                let event = scene.memory.of(Some(country), Topic::Government);
                if me.level() == Level::Nation {
                    let government = &mut self.nations[country.index()];
                    let at = government.post(*body)?;
                    government.ministries[at].power = *power;
                } else {
                    let at = self.team_post(*body)?;
                    self.me.as_mut().ok_or(Refusal::NoOffice)?.team[at].power = *power;
                }
                Ok(event)
            }
            Act::Create { body } | Act::Close { body } | Act::Merge { body, .. } => {
                self.change_bodies(scene, &me, country, act, *body)
            }
            Act::Invite { party } => {
                let government = &mut self.nations[country.index()];
                let at = usize::from(*party);
                let line = government.parliament.parties.get(at).ok_or(Refusal::Gone)?;
                if line.inside {
                    return Err(Refusal::Already);
                }
                if line.bond < 330 {
                    return Err(Refusal::NotNow);
                }
                let post = (0..government.ministries.len())
                    .filter(|&at| government.ministries[at].party.is_none())
                    .min_by_key(|&at| government.ministries[at].record);
                let cause = decided(
                    scene,
                    &me,
                    country,
                    EffectKind::Party,
                    i64::from(self.nations[country.index()].parliament.parties[at].kind),
                );
                self.nations[country.index()].join(scene, country, at, post, cause);
                Ok(cause)
            }
            Act::Expel { party } => {
                let at = usize::from(*party);
                let government = &mut self.nations[country.index()];
                if Some(*party) == government.head
                    || !government.parliament.parties.get(at).is_some_and(|line| line.inside)
                {
                    return Err(Refusal::Gone);
                }
                let cause = decided(
                    scene,
                    &me,
                    country,
                    EffectKind::Party,
                    i64::from(self.nations[country.index()].parliament.parties[at].kind),
                );
                let government = &mut self.nations[country.index()];
                government.parliament.parties[at].bond = 200;
                let mut always = Random::new(scene.seed, stream::CABINET, 0, scene.day);
                for _ in 0..40 {
                    government.lose_friends(scene, country, cause, &mut always);
                    if !government.parliament.parties[at].inside {
                        break;
                    }
                }
                government.parliament.parties[at].inside = false;
                Ok(cause)
            }
            Act::Mediate { body } => {
                let team = if me.level() == Level::Nation {
                    &mut self.nations[country.index()].ministries
                } else {
                    &mut self.me.as_mut().ok_or(Refusal::NoOffice)?.team
                };
                let at = team.iter().position(|post| post.body == *body).ok_or(Refusal::Gone)?;
                team[at].loyalty = (team[at].loyalty + 12).min(98);
                Ok(decided(scene, &me, country, EffectKind::Body, i64::from(*body)))
            }
            Act::Budget { area, change } => self.move_budget(scene, &me, country, usize::from(*area), *change),
            Act::Divide { shares } => {
                let Place::Municipality(town) = me.place else { return Err(Refusal::NotYourPower) };
                let sum: u32 = shares.iter().map(|&share| u32::from(share)).sum();
                // The law asks for a part to health and to education.
                if shares.len() != Service::COUNT || sum != 250 || shares[0] < 37 || shares[1] < 62 {
                    return Err(Refusal::OutOfLimits);
                }
                scene.society.towns[town.index()].choice = std::array::from_fn(|at| shares[at]);
                Ok(decided(scene, &me, country, EffectKind::Topic, Topic::Budget as i64))
            }
            Act::Build { work, town } => self.build(scene, &me, country, *work, *town),
            Act::Unblock { work, how } => self.unblock(scene, &me, country, *work, *how),
            Act::Decide { choice } => {
                let government = &mut self.nations[country.index()];
                let (event, _) =
                    government.decide_crisis(scene, country, Some(usize::from(*choice))).ok_or(Refusal::Gone)?;
                Ok(event)
            }
            Act::Negotiate { region, topic } => self.negotiate(scene, &me, country, *region, *topic),
            Act::Answer { ask, yes } => self.answer(scene, &me, country, *ask, *yes),
            Act::Inspect { contract } => {
                if usize::from(*contract) >= CONTRACTS.len() {
                    return Err(Refusal::Gone);
                }
                let mut random = scene.random(stream::LAWS, u32::from(*contract) | me.person.0 << 3);
                let strange = (random.below(60) * random.below(60) / 36) as u8;
                let mine = self.me.as_mut().ok_or(Refusal::NoOffice)?;
                mine.found.retain(|one| one.contract != *contract);
                mine.found.insert(0, Finding { contract: *contract, strange, day: scene.day });
                mine.fame = (mine.fame + i64::from(strange) / 12).min(1000);
                Ok(decided(scene, &me, country, EffectKind::Topic, Topic::Government as i64))
            }
        }
    }

    pub fn bills_mut(&mut self, me: &Me, country: CountryId) -> &mut Vec<Bill> {
        if me.level() == Level::Nation { &mut self.nations[country.index()].bills } else { &mut self.local_bills }
    }

    fn bill_mut(&mut self, me: &Me, country: CountryId, number: u32) -> Option<&mut Bill> {
        self.bills_mut(me, country).iter_mut().find(|bill| bill.number == number)
    }

    fn team_post(&self, body: u8) -> Result<usize, Refusal> {
        self.me.as_ref().and_then(|me| me.team.iter().position(|post| post.body == body)).ok_or(Refusal::Gone)
    }

    /// The room where the bills of the player are voted.
    pub fn room<'a>(&'a self, me: &'a Me, country: CountryId) -> &'a Parliament {
        me.council.as_ref().unwrap_or(&self.nations[country.index()].parliament)
    }

    fn persuade(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, number: u32, party: usize) -> Done {
        let room = self.room(me, country);
        let line = room.parties.get(party).ok_or(Refusal::Gone)?;
        let (count, kind, bond) = (room.parties.len(), line.kind, line.bond);
        let speech = i64::from(scene.traits(me.person).skills[0] / 2 + scene.traits(me.person).skills[1] / 2);
        let mut random = scene.random(stream::VOTES, number << 5 | party as u32 | 1 << 29);
        // Somebody close listens. Somebody far hears and stays where they were.
        let points = (speech / 6 + (bond - 400) / 40 + i64::from(random.below(9)) - 4).clamp(-3, 24) as i16;
        let bill = self.bill_mut(me, country, number).filter(|bill| bill.stage <= VOTE).ok_or(Refusal::NotNow)?;
        bill.offers.resize(count, 0);
        bill.offers[party] = (bill.offers[party] + points).clamp(-90, 90);
        let event = bill.event;
        Ok(decided_because(scene, me, country, EffectKind::Party, i64::from(kind), event))
    }

    fn offer(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, number: u32, party: usize) -> Done {
        if me.level() == Level::Nation {
            let government = &mut self.nations[country.index()];
            let kind = government.parliament.parties.get(party).ok_or(Refusal::Gone)?.kind;
            let at = government
                .bills
                .iter()
                .position(|bill| bill.number == number && bill.stage <= VOTE)
                .ok_or(Refusal::NotNow)?;
            let mut bill = government.bills.remove(at);
            if bill.offers.get(party).is_some_and(|&points| points >= 60) {
                government.bills.insert(at, bill);
                return Err(Refusal::Already);
            }
            government.promise(scene, country, &mut bill, party, 22);
            let event = bill.event;
            government.bills.insert(at, bill);
            return Ok(decided_because(scene, me, country, EffectKind::Party, i64::from(kind), event));
        }
        // In a city or a region it is a work in the neighbourhood of who votes.
        let room = self.room(me, country);
        let (seats, members, count) =
            (*room.seats[0].get(party).ok_or(Refusal::Gone)?, room.members(0), room.parties.len());
        let kind = room.parties[party].kind;
        let year = 12 * self.purse(scene, me).0;
        let amount = price_of_votes(year * 6, seats, members, 22);
        self.spend(scene, me, amount)?;
        let bill = self.bill_mut(me, country, number).filter(|bill| bill.stage <= VOTE).ok_or(Refusal::NotNow)?;
        bill.offers.resize(count, 0);
        bill.offers[party] = (bill.offers[party] + 22).min(90);
        let event = bill.event;
        if let Some(council) = self.me.as_mut().and_then(|me| me.council.as_mut()) {
            council.parties[party].bond = (council.parties[party].bond + 25).min(1000);
        }
        Ok(decided_because(scene, me, country, EffectKind::Party, i64::from(kind), event))
    }

    /// Spending of a month and money in the bank of the city or the region of the player.
    pub fn purse(&self, scene: &Scene<'_>, me: &Me) -> (i64, i64) {
        match me.place {
            Place::Region(id) => (scene.economy.regions.spending[id.index()], scene.economy.regions.cash[id.index()]),
            Place::Municipality(id) => (scene.economy.towns.spending[id.index()], scene.economy.towns.cash[id.index()]),
            _ => (0, 0),
        }
    }

    /// Takes money from the bank of a city or a region: companies receive it, as in any purchase.
    fn spend(&mut self, scene: &mut Scene<'_>, me: &Me, amount: i64) -> Result<(), Refusal> {
        use sp_economy::{Flow, Holder};
        let (_, cash) = self.purse(scene, me);
        if amount > cash {
            return Err(Refusal::NoMoney);
        }
        let country = me.country(scene.geography);
        let (column, at, holder) = match me.place {
            Place::Region(id) => (&mut scene.economy.regions.cash, id.index(), Holder::Regions),
            Place::Municipality(id) => (&mut scene.economy.towns.cash, id.index(), Holder::Towns),
            _ => return Err(Refusal::NotYourPower),
        };
        column[at] -= amount;
        scene.economy.nations[country.index()].book.pay(Flow::Purchases, holder, Holder::Companies, amount);
        Ok(())
    }

    fn search(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, body: u8) -> Done {
        if scene.rules.body(body).is_none() {
            return Err(Refusal::Gone);
        }
        let origin = scene.memory.of(Some(country), Topic::Government);
        let mut random = scene.random(stream::CABINET, me.person.0 << 5 | u32::from(body));
        let inside: Vec<Option<u8>> = std::iter::once(None)
            .chain(
                self.room(me, country)
                    .parties
                    .iter()
                    .enumerate()
                    .filter(|(_, party)| party.inside)
                    .map(|(at, _)| Some(at as u8)),
            )
            .collect();
        let mut list = Vec::new();
        for at in 0..4 {
            let person = scene.people.invent(scene.geography, country, (32, 68), scene.day, origin, &mut random);
            // The first one has no party.
            let party = if at == 0 { None } else { random.pick(&inside).copied().flatten() };
            list.push(Candidate { body, person, party });
        }
        let mine = self.me.as_mut().ok_or(Refusal::NoOffice)?;
        mine.shortlist.retain(|one| one.body != body);
        mine.shortlist.extend(list);
        Ok(origin)
    }

    fn appoint(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, body: u8, person: u32) -> Done {
        let chosen =
            *me.shortlist.iter().find(|one| one.body == body && one.person.0 == person).ok_or(Refusal::Gone)?;
        if !scene.people.is_alive(chosen.person) {
            return Err(Refusal::Gone);
        }
        let cause = decided(scene, me, country, EffectKind::Body, i64::from(body));
        let party = if me.level() == Level::Nation { chosen.party } else { None };
        let post = self.nations[country.index()].seat_minister(
            scene,
            country,
            body,
            chosen.person,
            party,
            cause,
            me.level() != Level::Nation,
        );
        let event = post.event;
        if me.level() == Level::Nation {
            let government = &mut self.nations[country.index()];
            let at = government.post(body)?;
            let before = government.ministries[at].party;
            government.ministries[at] = post;
            for (party, points) in [(before, -60), (chosen.party, 90)] {
                if let Some(party) = party.filter(|_| before != chosen.party) {
                    let party = &mut government.parliament.parties[usize::from(party)];
                    party.bond = (party.bond + points).clamp(0, 1000);
                }
            }
        } else {
            let at = self.team_post(body)?;
            let mine = self.me.as_mut().ok_or(Refusal::NoOffice)?;
            mine.team[at] = Ministry { party: chosen.party, ..post };
            if let (Some(council), Some(party)) = (mine.council.as_mut(), chosen.party) {
                let party = &mut council.parties[usize::from(party)];
                party.bond = (party.bond + 120).min(1000);
                party.inside = true;
            }
        }
        self.me.as_mut().ok_or(Refusal::NoOffice)?.shortlist.retain(|one| one.body != body);
        Ok(event)
    }

    fn change_bodies(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, act: &Act, body: u8) -> Done {
        if me.level() != Level::Nation {
            return Err(Refusal::NotYourPower);
        }
        let government = &mut self.nations[country.index()];
        let exists = government.post(body);
        let changed = |scene: &mut Scene<'_>, how: i64| {
            scene.write(
                News::of(EventKind::MinistryChanged, country)
                    .because(Because::Of(Topic::Government))
                    .person(me.person)
                    .with(EffectKind::Body, i64::from(body))
                    .with(EffectKind::Choice, how),
            )
        };
        match act {
            Act::Create { .. } => {
                if exists.is_ok() {
                    return Err(Refusal::Already);
                }
                scene.rules.body(body).ok_or(Refusal::Gone)?;
                let event = changed(scene, 0);
                let post = government.name_minister(scene, country, body, None, event, false);
                government.ministries.push(post);
                // A new door has its own bill.
                let nation = &mut scene.economy.nations[country.index()];
                let more = nation.areas[Area::Administration.index()] / 60;
                nation.areas[Area::Administration.index()] += more;
                Ok(event)
            }
            Act::Merge { into, .. } => {
                let (from, to) = (exists?, government.post(*into)?);
                if from == to || government.ministries.len() < 4 {
                    return Err(Refusal::NotNow);
                }
                let event = changed(scene, 1);
                government.ministries[to].record = government.ministries[to].record.saturating_sub(8);
                government.dismiss(scene, country, from);
                government.ministries.remove(from);
                less_offices(scene, country);
                Ok(event)
            }
            _ => {
                let at = exists?;
                if government.ministries.len() < 4 {
                    return Err(Refusal::NotNow);
                }
                let event = changed(scene, 2);
                government.dismiss(scene, country, at);
                government.ministries.remove(at);
                less_offices(scene, country);
                government.said[2] = (government.said[2] - 12).max(-150);
                Ok(event)
            }
        }
    }

    /// Up to 15% of an area in a year, with what the parliament approved as the middle.
    fn move_budget(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, area: usize, change: i64) -> Done {
        if me.level() != Level::Nation {
            return Err(Refusal::NotYourPower);
        }
        let mine = self.me.as_mut().ok_or(Refusal::NoOffice)?;
        let moved = mine.moved.get_mut(area).ok_or(Refusal::Gone)?;
        if change == 0 || (*moved + change).abs() > 150 {
            return Err(Refusal::OutOfLimits);
        }
        *moved += change;
        let money = &mut scene.economy.nations[country.index()].areas[area];
        *money += *money * change / 1000;
        let crowd = [5, 6, 7, 1, 3, 0, 2, 6][area];
        let government = &mut self.nations[country.index()];
        government.said[crowd] = (government.said[crowd] + change / 12).clamp(-150, 150);
        Ok(decided(scene, me, country, EffectKind::Topic, Topic::Budget as i64))
    }

    fn build(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, work: u8, town: u32) -> Done {
        let kind = scene.rules.work(work).ok_or(Refusal::Gone)?;
        let id = MunicipalityId(town);
        if id.index() >= scene.geography.municipalities.names.len() || scene.geography.country_of(id) != country {
            return Err(Refusal::Gone);
        }
        let reach = match me.place {
            Place::Region(region) => {
                scene.geography.municipalities.regions[id.index()] == region && kind.level() != Level::Nation
            }
            Place::Municipality(mine) => mine == id && kind.level() == Level::Town,
            _ => true,
        };
        if !reach {
            return Err(Refusal::OtherLevel);
        }
        let level = match me.level() {
            Level::Nation => 0,
            Level::Region => 1,
            Level::Town => 2,
        };
        let government = &mut self.nations[country.index()];
        if government.works.iter().filter(|work| work.level == level).count() >= 12 {
            return Err(Refusal::NoMoney);
        }
        let cause = decided(scene, me, country, EffectKind::Work, i64::from(work));
        let mut random = scene.random(stream::WORKS, town | 1 << 29);
        let mut work =
            government.new_work(scene, country, work, town, level, cause, &mut random).ok_or(Refusal::Gone)?;
        Ok(government.start_work(scene, country, &mut work))
    }

    fn unblock(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, number: u32, how: u8) -> Done {
        let mut random = scene.random(stream::WORKS, number | 1 << 28);
        let year = scene.economy.nations[country.index()].year();
        let government = &mut self.nations[country.index()];
        let work = government.works.iter_mut().find(|work| work.number == number).ok_or(Refusal::Gone)?;
        if work.trouble < 2 {
            return Err(Refusal::NotNow);
        }
        match how {
            // Seven in ten times the workers come back.
            0 => work.trouble = if random.chance(7, 10) { 0 } else { work.trouble },
            1 => {
                work.trouble = 0;
                work.late += 9;
                work.extra = (work.extra - work.cost / 20).max(0);
                work.company = None;
            }
            2 => {
                work.trouble = 0;
                work.extra += work.cost / 6;
                work.company = None;
            }
            3 => {
                work.extra = work.extra * 6 / 10;
                work.late += 2;
                government.trust = (government.trust + 4).min(150);
            }
            _ => return Err(Refusal::Gone),
        }
        if work.cost + work.extra > year {
            return Err(Refusal::NoMoney);
        }
        let (kind, event) = (work.kind, work.event);
        Ok(decided_because(scene, me, country, EffectKind::Work, i64::from(kind), event))
    }

    /// The capital and a region sit at the same table.
    fn negotiate(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, region: u32, topic: u8) -> Done {
        let mine = match me.place {
            Place::Region(id) => id.0 == region,
            _ => scene.geography.regions_of(country).contains(&(region as usize)),
        };
        if !mine || usize::from(topic) >= TALKS.len() {
            return Err(Refusal::Gone);
        }
        let own = self.me.as_mut().ok_or(Refusal::NoOffice)?;
        if own
            .talks
            .iter()
            .any(|talk| talk.region == region && talk.topic == topic && scene.day.days() - talk.since.days() < 330)
        {
            return Err(Refusal::Already);
        }
        let bond = i64::from(self.local.bonds[region as usize]);
        let speech = i64::from(scene.people.traits(scene.geography, scene.seed, me.person).skills[1]);
        let mut random = scene.random(stream::PARTIES, region | u32::from(topic) << 14 | 1 << 26);
        let agreed = random.chance((bond / 14 + speech / 3).clamp(8, 92) as u32, 100);
        own.talks.insert(0, Talk { region, topic, since: scene.day, state: if agreed { 1 } else { 2 } });
        own.talks.truncate(24);
        self.local.bonds[region as usize] = (bond + if agreed { 120 } else { -60 }).clamp(0, 1000) as u16;
        if agreed {
            self.settle(scene, me, country, region as usize, topic);
        }
        let mut news = News::of(if agreed { EventKind::LevelsAgreed } else { EventKind::LevelsClashed }, country)
            .because(Because::Of(Topic::Budget))
            .because(Because::Of(Topic::Government))
            .person(me.person)
            .with(EffectKind::Choice, i64::from(topic));
        news.place = Place::Region(RegionId(region));
        Ok(scene.write(news))
    }

    fn settle(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, region: usize, topic: u8) {
        use sp_economy::{Flow, Holder};
        let month = scene.economy.regions.spending[region];
        match topic {
            // The capital gives money at once, which pays debts or works.
            0 | 1 => {
                let amount = month * if topic == 0 { 2 } else { 1 };
                scene.economy.regions.cash[region] += amount;
                scene.economy.nations[country.index()].book.pay(
                    Flow::RegionTransfers,
                    Holder::Nation,
                    Holder::Regions,
                    amount,
                );
            }
            _ => {
                let gangs = &mut scene.society.gangs[region];
                *gangs = (u32::from(*gangs) * 82 / 100).max(200) as u16;
            }
        }
        if me.level() == Level::Region
            && let Some(own) = self.me.as_mut()
        {
            own.fame = (own.fame + 12).min(1000);
        }
    }

    fn answer(&mut self, scene: &mut Scene<'_>, me: &Me, country: CountryId, number: u32, yes: bool) -> Done {
        let at = me.asks.iter().position(|ask| ask.number == number).ok_or(Refusal::Gone)?;
        let kind = scene.rules.asks.iter().find(|kind| kind.number == me.asks[at].kind).ok_or(Refusal::Gone)?;
        let answer = if yes { &kind.yes } else { &kind.no };
        if answer.cost > 0 {
            let amount = self.purse(scene, me).0 * answer.cost / 1000;
            self.spend(scene, me, amount)?;
        }
        self.after_ask(scene, me, kind.service(), answer.mood, answer.points);
        let own = self.me.as_mut().ok_or(Refusal::NoOffice)?;
        own.asks.remove(at);
        Ok(decided(scene, me, country, EffectKind::Topic, Topic::Mood as i64))
    }

    /// What an answer changes for who lives there.
    fn after_ask(&mut self, scene: &mut Scene<'_>, me: &Me, service: Service, mood: i64, points: i64) {
        let towns = match me.place {
            Place::Region(id) => scene.geography.municipalities_of_region(id),
            Place::Municipality(id) => id.index()..id.index() + 1,
            _ => 0..0,
        };
        for town in &mut scene.society.towns[towns] {
            town.content = (i64::from(town.content) + mood).clamp(40, 960) as u16;
            let offer = &mut town.offer[service.index()];
            *offer = (i64::from(*offer) + points).clamp(15, 995) as u16;
        }
        if let Some(own) = self.me.as_mut() {
            own.fame = (own.fame + mood * 3 / 2).clamp(0, 1000);
        }
    }

    /// The steps of the bills of the city or the region of the player.
    pub(crate) fn advance_my_bills(&mut self, scene: &mut Scene<'_>) {
        let Some(me) = self.me.clone() else {
            self.local_bills.clear();
            return;
        };
        let country = me.country(scene.geography);
        let Some(council) = me.council.clone() else {
            self.local_bills.clear();
            return;
        };
        let due: Vec<u32> =
            self.local_bills.iter().filter(|bill| bill.due <= scene.day).map(|bill| bill.number).collect();
        for number in due {
            let Some(at) = self.local_bills.iter().position(|bill| bill.number == number) else { continue };
            let mut bill = self.local_bills.remove(at);
            let (Some(law), Some(kind)) = (scene.rules.law(bill.law), scene.rules.kind(bill.kind)) else { continue };
            let step = {
                let floor = scene.floor(&council, country);
                bill.advance(&floor)
            };
            match step {
                Step::Moved | Step::Voted { passed: true, .. } => self.local_bills.push(bill),
                Step::Waits => {
                    bill.sign(kind, scene.day);
                    self.local_bills.push(bill);
                }
                Step::Voted { passed: false, tally, .. } => {
                    self.tell_vote(scene, &me, country, &bill, tally, EventKind::LawRejected);
                }
                Step::Rejected => {}
                Step::Holds => {
                    let place = match me.place {
                        Place::Region(id) => id.index(),
                        Place::Municipality(id) => id.index(),
                        _ => continue,
                    };
                    self.local.set(scene.rules, me.level(), place, bill.law, byte_of(law, bill.values[0]));
                    self.refresh(scene, country);
                    let shares = law::shares(law, &bill.before, &bill.values);
                    let mood = crate::parliament::streets(law, &shares, &scene.society.climates[country.index()].sizes);
                    self.after_ask(scene, &me, Service::Health, mood / 2, 0);
                    self.tell_vote(scene, &me, country, &bill, bill.tallies[0], EventKind::LawPassed);
                }
            }
        }
    }

    fn tell_vote(
        &mut self,
        scene: &mut Scene<'_>,
        me: &Me,
        country: CountryId,
        bill: &Bill,
        tally: Tally,
        kind: EventKind,
    ) {
        let mut news = News::of(kind, country)
            .because(Because::Event(bill.event))
            .because(Because::Of(Topic::Government))
            .person(bill.author)
            .with(EffectKind::Law, i64::from(bill.law))
            .with(EffectKind::Tier, i64::from(bill.kind))
            .with(EffectKind::Yes, i64::from(tally.yes))
            .with(EffectKind::No, i64::from(tally.no));
        news.place = me.place;
        scene.write(news);
    }

    /// A month in the life of the player: strength comes back, people ask for things and old decisions show what they did.
    pub(crate) fn my_month(&mut self, scene: &mut Scene<'_>) {
        self.look_back(scene);
        // A seat dies with who had it.
        let Some(mut me) = self.me.take().filter(|me| scene.people.is_alive(me.person)) else { return };
        let country = me.country(scene.geography);
        if me.party.is_some_and(|at| usize::from(at) >= self.nations[country.index()].parliament.parties.len()) {
            me.party = None;
        }
        let approval = self.approval_here(scene, &me);
        let ease = if me.level() == Level::Nation { self.nations[country.index()].governability(approval) } else { 50 };
        me.capital = (me.capital + 9_000 + approval / 45 + ease * 60).min(100_000);
        me.fame = toward(me.fame, approval / 1000, 10);
        if scene.day.parts().1 == 1 {
            me.moved = vec![0; Area::COUNT];
        }
        if let Some(council) = &mut me.council {
            for party in &mut council.parties {
                let goal = 350 + (approval - 400_000) / 1500 + if party.inside { 220 } else { 0 };
                party.bond = toward(party.bond, goal.clamp(50, 950), 16);
            }
        }
        for post in &mut me.team {
            let work = i64::from(post.skill) * 7 / 10 + i64::from(post.power) / 6 + 12;
            post.record = toward(i64::from(post.record), work, 8).clamp(1, 99) as u8;
            post.loyalty = toward(i64::from(post.loyalty), 40 + approval / 20_000, 14).clamp(1, 99) as u8;
        }
        let level = if me.governs(scene.rules) { me.level().text() } else { "seat" };
        let kinds: Vec<_> = scene.rules.asks.iter().filter(|kind| kind.level == level).collect();
        for at in 0..3_u32 {
            let mut random = scene.random(stream::LAWS, at | me.person.0 << 2 | 1 << 31);
            if me.asks.len() >= 4 || !random.chance(3, 5) {
                continue;
            }
            if let Some(kind) = random.pick(&kinds).filter(|kind| !me.asks.iter().any(|ask| ask.kind == kind.number)) {
                let government = &mut self.nations[country.index()];
                let number = government.next;
                government.next += 1;
                let due = scene.day.plus_days(i32::from(kind.days) + 21);
                me.asks.push(Ask { number, kind: kind.number, since: scene.day, due });
            }
        }
        self.me = Some(me);
    }

    /// Something said in public changes what people and the own party think of who governs.
    pub fn hear_answer(&mut self, country: CountryId, points: &[i64], base: i64) {
        if !self.is_mine(country) {
            return;
        }
        let government = &mut self.nations[country.index()];
        for (said, &points) in government.said.iter_mut().zip(points) {
            *said = (*said + points).clamp(-150, 150);
        }
        if let Some(head) = government.head.map(usize::from) {
            for (_, party) in government
                .parliament
                .parties
                .iter_mut()
                .enumerate()
                .filter(|&(at, ref party)| at != head && party.inside)
            {
                party.bond = (party.bond + base / 2).clamp(0, 1000);
            }
        }
    }

    /// The people chosen before the first day begin with the player.
    pub fn bring(&mut self, scene: &mut Scene<'_>, country: CountryId, picks: &[Candidate], cause: EventId) {
        let Some(me) = self.me.clone() else { return };
        for one in picks {
            if !scene.people.is_alive(one.person) {
                continue;
            }
            let nation = me.level() == Level::Nation;
            let party = one.party.filter(|_| nation);
            let post =
                self.nations[country.index()].seat_minister(scene, country, one.body, one.person, party, cause, true);
            let list = if nation {
                &mut self.nations[country.index()].ministries
            } else if let Some(me) = &mut self.me {
                &mut me.team
            } else {
                return;
            };
            if let Some(at) = list.iter().position(|post| post.body == one.body) {
                list[at] = post;
            }
            if let Some(party) = party {
                let party = &mut self.nations[country.index()].parliament.parties[usize::from(party)];
                party.inside = true;
                party.bond = (party.bond + 80).min(1000);
            }
        }
    }

    /// What the player let pass. Who waits for an answer that never came remembers it.
    pub(crate) fn my_day(&mut self, scene: &mut Scene<'_>) {
        let Some(me) = self.me.as_mut().filter(|me| me.asks.iter().any(|ask| ask.due < scene.day)) else { return };
        let late: Vec<Ask> = me.asks.iter().filter(|ask| ask.due < scene.day).copied().collect();
        me.asks.retain(|ask| ask.due >= scene.day);
        let me = me.clone();
        for ask in late {
            if let Some(kind) = scene.rules.asks.iter().find(|kind| kind.number == ask.kind) {
                self.after_ask(scene, &me, kind.service(), kind.no.mood - 3, kind.no.points);
            }
        }
    }

    /// How many approve the player where they work, in millionths.
    pub fn approval_here(&self, scene: &Scene<'_>, me: &Me) -> i64 {
        let country = me.country(scene.geography);
        let towns = match me.place {
            Place::Region(id) => scene.geography.municipalities_of_region(id),
            Place::Municipality(id) => id.index()..id.index() + 1,
            _ => return scene.approval(country),
        };
        let months = i64::from(scene.day.days() - me.since.days()) / 30;
        let charm = i64::from(scene.traits(me.person).nature[4]);
        scene.society.approval_of(scene.population, towns, country, months, charm)
    }

    /// What a decision is meant to move, how much and when.
    fn measure_for(&self, scene: &Scene<'_>, act: &Act) -> (Metric, i64, u16) {
        let national = self.me.as_ref().is_some_and(|me| me.level() == Level::Nation);
        match act {
            Act::Propose { law, values, .. } => {
                let Some(law) = scene.rules.law(*law) else { return (Metric::Nothing, 0, 1) };
                let shares = law::shares(law, &self.values_here(scene, law), values);
                let country = self.me.as_ref().map_or(CountryId(0), |me| me.country(scene.geography));
                let mood = crate::parliament::streets(law, &shares, &scene.society.climates[country.index()].sizes);
                (Metric::Approval, mood * 1_500, 8)
            }
            Act::Persuade { .. } | Act::Offer { .. } | Act::Invite { .. } if national => (Metric::Votes, 0, 2),
            Act::Expel { party } if national => {
                let country = self.me.as_ref().map_or(CountryId(0), |me| me.country(scene.geography));
                let seats =
                    self.nations[country.index()].parliament.seats[0].get(usize::from(*party)).copied().unwrap_or(0);
                (Metric::Votes, -i64::from(seats), 1)
            }
            Act::Budget { change, .. } => (Metric::Debt, change * 8, 12),
            Act::Decide { choice } => {
                let country = self.me.as_ref().map_or(CountryId(0), |me| me.country(scene.geography));
                let option = self.nations[country.index()]
                    .crisis
                    .and_then(|crisis| scene.rules.crisis(crisis.kind))
                    .and_then(|kind| kind.options.get(usize::from(*choice)));
                (Metric::Approval, option.map_or(0, |option| option.mood * 700), 3)
            }
            Act::Appoint { .. } | Act::Dismiss { .. } | Act::Build { .. } => (Metric::Trust, 0, 12),
            Act::Answer { yes, .. } => (Metric::Fame, if *yes { 8 } else { -6 }, 2),
            Act::Inspect { .. } => (Metric::Fame, 3, 2),
            _ => (Metric::Nothing, 0, 1),
        }
    }

    /// The value of a metric today, in millionths, votes or thousandths.
    pub fn measure(&self, scene: &Scene<'_>, metric: Metric) -> i64 {
        let Some(me) = &self.me else { return 0 };
        let country = me.country(scene.geography);
        let nation = &scene.economy.nations[country.index()];
        let climate = &scene.society.climates[country.index()];
        match metric {
            Metric::Approval => self.approval_here(scene, me),
            Metric::Inflation => nation.inflation(),
            Metric::Idle => nation.idle(),
            Metric::Debt => nation.debt_share(),
            Metric::Votes => i64::from(self.nations[country.index()].parliament.inside(0)),
            Metric::Violence => i64::from(climate.average.violence),
            Metric::Trust => climate.trust * 1000,
            Metric::Service => i64::from(sp_society::services::quality(&climate.average.offer)),
            Metric::Fame => me.fame,
            Metric::Nothing => 0,
        }
    }

    fn look_back(&mut self, scene: &Scene<'_>) {
        for at in 0..self.decisions.len() {
            let decision = &self.decisions[at];
            let due =
                decision.seen.is_none() && scene.day.days() - decision.day.days() >= i32::from(decision.months) * 30;
            if due && let Some(&metric) = Metric::ALL.get(usize::from(decision.metric)) {
                let seen = self.measure(scene, metric) - decision.before;
                self.decisions[at].seen = Some(seen);
            }
        }
    }
}

impl Government {
    fn post(&self, body: u8) -> Result<usize, Refusal> {
        self.ministries.iter().position(|ministry| ministry.body == body).ok_or(Refusal::Gone)
    }
}

fn less_offices(scene: &mut Scene<'_>, country: CountryId) {
    let nation = &mut scene.economy.nations[country.index()];
    nation.areas[Area::Administration.index()] -= nation.areas[Area::Administration.index()] / 70;
}

/// Writes down that the player decided something.
fn decided(scene: &mut Scene<'_>, me: &Me, country: CountryId, what: EffectKind, amount: i64) -> EventId {
    let cause = scene.memory.of(Some(country), Topic::Government);
    decided_because(scene, me, country, what, amount, cause)
}

fn decided_because(
    scene: &mut Scene<'_>,
    me: &Me,
    country: CountryId,
    what: EffectKind,
    amount: i64,
    cause: EventId,
) -> EventId {
    let mut news =
        News::of(EventKind::PlayerDecided, country).because(Because::Event(cause)).person(me.person).with(what, amount);
    news.place = me.place;
    scene.write(news)
}

/// How good somebody of the list would be, for the screen that shows it.
pub fn candidate_skill(scene: &Scene<'_>, one: &Candidate) -> u8 {
    let skill = skill_for(scene.rules, one.body, &scene.traits(one.person));
    if one.party.is_none() { skill.saturating_add(14).min(100) } else { skill }
}

/// A share of a whole, in thousandths.
pub fn per_thousand(part: i64, whole: i64) -> i64 {
    scale(part, 1000, whole.max(1))
}
