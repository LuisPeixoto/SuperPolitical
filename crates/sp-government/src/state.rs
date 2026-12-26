//! What a government is on a day: who runs each ministry, what it is building, what it has to decide and which laws hold.

use sp_core::codec;
use sp_core::{CountryId, Date, EventId, ONE, PersonId};
use sp_geo::Geography;
use sp_society::Service;

use crate::act::{Decision, Me};
use crate::law::{Bill, InForce, starting};
use crate::parliament::Parliament;
use crate::rules::{CROWDS, Law, Level, Lever, Rules};

/// Somebody in charge of a part of the government (GOV-02 to GOV-04).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ministry {
    pub body: u8,
    pub minister: PersonId,
    /// The position of the party that named them, when a party did.
    pub party: Option<u8>,
    /// What they know about the work, from 0 to 100.
    pub skill: u8,
    pub loyalty: u8,
    /// How well the ministry works, from 0 to 100.
    pub record: u8,
    /// Freedom to decide alone, from 0 to 100. More of it gives better work and less control.
    pub power: u8,
    /// Part of the usual money, in thousandths.
    pub money: u16,
    pub since: Date,
    pub event: EventId,
}

codec!(Ministry { body, minister, party, skill, loyalty, record, power, money, since, event });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trouble {
    None,
    /// It goes slower than it should.
    Late,
    /// Workers stopped.
    Strike,
    /// The company and the government do not agree about money.
    Contract,
    /// Nature or neighbours are in the way.
    Licence,
}

impl Trouble {
    pub const ALL: [Self; 5] = [Self::None, Self::Late, Self::Strike, Self::Contract, Self::Licence];
}

/// A public work on its way (INF-01 to INF-03).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Work {
    pub number: u32,
    pub kind: u8,
    pub town: u32,
    /// Who is building it: 0 the nation, 1 a region, 2 a town.
    pub level: u8,
    /// The position among the stages of the rules.
    pub stage: u8,
    /// Months left in this stage, when it is not the construction.
    pub left: u16,
    /// How much of the construction is done, in millionths.
    pub done: i64,
    /// What it should cost and what was added, in cents.
    pub cost: i64,
    pub extra: i64,
    pub paid: i64,
    pub late: u16,
    pub trouble: u8,
    pub since: Date,
    /// People who will use it.
    pub served: i64,
    /// The company that builds it, by its number.
    pub company: Option<u32>,
    pub event: EventId,
}

codec!(Work {
    number,
    kind,
    town,
    level,
    stage,
    left,
    done,
    cost,
    extra,
    paid,
    late,
    trouble,
    since,
    served,
    company,
    event
});

/// A work that opened. Without maintenance it stops helping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opened {
    pub kind: u8,
    pub town: u32,
    pub since: Date,
    /// From 0 to 100.
    pub condition: u8,
}

codec!(Opened { kind, town, since, condition });

/// Something that cannot wait (GOV-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crisis {
    pub kind: u8,
    pub event: EventId,
    pub since: Date,
    pub due: Date,
}

codec!(Crisis { kind, event, since, due });

/// Money promised for a time, in cents of a year. When the day comes it leaves the budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relief {
    pub until: Date,
    pub amount: i64,
}

codec!(Relief { until, amount });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Government {
    pub parliament: Parliament,
    /// The position of the party of who governs.
    pub head: Option<u8>,
    pub ministries: Vec<Ministry>,
    pub laws: Vec<InForce>,
    pub bills: Vec<Bill>,
    pub works: Vec<Work>,
    pub opened: Vec<Opened>,
    pub crisis: Option<Crisis>,
    pub relief: Vec<Relief>,
    /// What the laws moved until last month, so that only what is new changes the budget.
    pub applied: Vec<i64>,
    /// What people think of what was decided lately, by group, in thousandths. It fades in a year and a half.
    pub said: [i64; CROWDS],
    /// Trust won or lost by decisions, in thousandths. It fades more slowly.
    pub trust: i64,
    /// Violence that an operation holds back for some months, in millionths.
    pub calm: i64,
    pub next: u32,
    /// The party of who won the last vote, for the day they begin.
    pub coming: Option<u8>,
    /// The seats of the next parliament, from its election to its first day.
    pub elected: Option<[Vec<u16>; 2]>,
    /// Nobody votes while who took the power by force is there.
    pub suspended: bool,
}

codec!(Government {
    parliament,
    head,
    ministries,
    laws,
    bills,
    works,
    opened,
    crisis,
    relief,
    applied,
    said,
    trust,
    calm,
    next,
    coming,
    elected,
    suspended
});

/// The rules of each region and of each town, in bytes: where each local law is between its least (0) and its most (200).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    pub regions: Vec<u8>,
    pub towns: Vec<u8>,
    /// How each region gets along with the capital, in thousandths.
    pub bonds: Vec<u16>,
}

codec!(Local { regions, towns, bonds });

/// Every government of the world, and the one of the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Governments {
    pub nations: Vec<Government>,
    pub local: Local,
    /// Bills of regions and towns that somebody looks at one by one: the ones of the player.
    pub local_bills: Vec<Bill>,
    pub me: Option<Me>,
    /// Countries that other people of the same world govern. Nobody decides for them while they are here.
    pub guests: Vec<CountryId>,
    pub decisions: Vec<Decision>,
}

codec!(Governments { nations, local, local_bills, me, guests, decisions });

/// The byte of a value of a parameter.
pub fn byte_of(law: &Law, value: i64) -> u8 {
    let parameter = &law.parameters[0];
    ((value - parameter.least) * 200 / (parameter.most - parameter.least)).clamp(0, 200) as u8
}

/// The value a byte stands for, on a step of the law.
pub fn value_of(law: &Law, byte: u8) -> i64 {
    let parameter = &law.parameters[0];
    let exact = (parameter.most - parameter.least) * i64::from(byte.min(200)) / 200;
    parameter.least + (exact + parameter.step / 2) / parameter.step * parameter.step
}

impl Local {
    pub fn new(geography: &Geography, rules: &Rules) -> Self {
        let line = |level: Level| -> Vec<u8> {
            rules.laws_of(level).map(|law| byte_of(law, law.parameters[0].start)).collect()
        };
        Self {
            regions: line(Level::Region).repeat(geography.regions.len()),
            towns: line(Level::Town).repeat(geography.municipalities.names.len()),
            bonds: vec![550; geography.regions.len()],
        }
    }

    fn column(&self, level: Level) -> &[u8] {
        if level == Level::Region { &self.regions } else { &self.towns }
    }

    /// The rules of a place, in the order of the laws of its level.
    pub fn of(&self, rules: &Rules, level: Level, place: usize) -> &[u8] {
        let count = rules.laws_of(level).count();
        &self.column(level)[place * count..][..count]
    }

    pub fn set(&mut self, rules: &Rules, level: Level, place: usize, law: u16, byte: u8) {
        let count = rules.laws_of(level).count();
        if let Some(at) = rules.laws_of(level).position(|line| line.number == law) {
            let column = if level == Level::Region { &mut self.regions } else { &mut self.towns };
            column[place * count + at] = byte.min(200);
        }
    }

    /// What the rules of a place move against the first day.
    pub fn effects(&self, rules: &Rules, level: Level, place: usize) -> [i64; Lever::COUNT] {
        let mut sums = [0; Lever::COUNT];
        for (law, &byte) in rules.laws_of(level).zip(self.of(rules, level, place)) {
            let parameter = &law.parameters[0];
            let start = i64::from(byte_of(law, parameter.start));
            for &(lever, full) in &parameter.effects {
                sums[lever as usize] += full * (i64::from(byte) - start) / 200;
            }
        }
        sums
    }

    pub fn fits(&self, geography: &Geography, rules: &Rules) -> bool {
        let (regions, towns) = (geography.regions.len(), geography.municipalities.names.len());
        self.regions.len() == regions * rules.laws_of(Level::Region).count()
            && self.towns.len() == towns * rules.laws_of(Level::Town).count()
            && self.bonds.len() == regions
            && self.regions.iter().chain(&self.towns).all(|&byte| byte <= 200)
            && self.bonds.iter().all(|&bond| bond <= 1000)
    }
}

impl Government {
    pub fn empty(parliament: Parliament) -> Self {
        Self {
            parliament,
            head: None,
            ministries: Vec::new(),
            laws: Vec::new(),
            bills: Vec::new(),
            works: Vec::new(),
            opened: Vec::new(),
            crisis: None,
            relief: Vec::new(),
            applied: vec![0; Lever::COUNT],
            said: [0; CROWDS],
            trust: 0,
            calm: 0,
            coming: None,
            elected: None,
            suspended: false,
            next: 1,
        }
    }

    /// Where each parameter of a law is today.
    pub fn values(&self, law: &Law) -> Vec<i64> {
        self.laws.iter().find(|line| line.law == law.number).map_or_else(|| starting(law), |line| line.values.clone())
    }

    /// Ministries of each party, by its position.
    pub fn posts(&self) -> Vec<u16> {
        let mut posts = vec![0; self.parliament.parties.len()];
        for party in self.ministries.iter().filter_map(|ministry| ministry.party) {
            if let Some(count) = posts.get_mut(usize::from(party)) {
                *count += 1;
            }
        }
        posts
    }

    /// How easy it is to govern, from 0 to 100: friends in the parliament and how close they are.
    pub fn governability(&self, approval: i64) -> i64 {
        let share = |house: usize| {
            let all = i64::from(self.parliament.members(house));
            if all == 0 { 60 } else { i64::from(self.parliament.inside(house)) * 100 / all }
        };
        let seats = (share(0) * 2 + share(1)) / 3;
        (seats * 5 / 10 + self.cohesion() * 3 / 10 + approval / 10_000 * 2 / 10 + 5).clamp(0, 100)
    }

    /// How close the parties of the government are to it, from 0 to 100, by their seats.
    pub fn cohesion(&self) -> i64 {
        let (mut sum, mut seats) = (0, 0);
        for (party, &count) in self.parliament.parties.iter().zip(&self.parliament.seats[0]).filter(|(p, _)| p.inside) {
            sum += party.bond * i64::from(count);
            seats += i64::from(count);
        }
        if seats == 0 { 0 } else { sum / seats / 10 }
    }

    /// What the ministries of a service do to its quality, in points, by how well they work.
    pub fn work_of_ministries(&self, rules: &Rules) -> [i64; Service::COUNT] {
        let mut points = [0; Service::COUNT];
        for ministry in &self.ministries {
            let Some(body) = rules.body(ministry.body) else { continue };
            for goal in &body.goals {
                if let Some(service) = goal
                    .strip_suffix("Service")
                    .and_then(|name| Lever::read(&format!("{name}Quality")))
                    .and_then(Lever::service)
                {
                    points[service.index()] += (i64::from(ministry.record) - 55) * 7 / 10;
                }
            }
        }
        points
    }

    pub fn fits(&self, rules: &Rules, people: usize, towns: usize, next: EventId) -> bool {
        let person = |person: PersonId| person.index() < people;
        let line = |law: u16, values: &[i64], before: &[i64]| {
            rules.law(law).is_some_and(|law| {
                values.len() == law.parameters.len()
                    && before.len() == values.len()
                    && values
                        .iter()
                        .chain(before)
                        .zip(law.parameters.iter().cycle())
                        .all(|(&value, parameter)| (parameter.least..=parameter.most).contains(&value))
            })
        };
        self.parliament.fits(rules, people)
            && self.applied.len() == Lever::COUNT
            && self.applied.iter().all(|amount| amount.abs() <= 5 * ONE)
            && self.head.is_none_or(|head| usize::from(head) < self.parliament.parties.len())
            && self.said.iter().all(|said| said.abs() <= 1000)
            && self.trust.abs() <= 1000
            && self.calm.abs() <= ONE
            && self.coming.is_none_or(|party| usize::from(party) < self.parliament.parties.len())
            && self.elected.as_ref().is_none_or(|houses| {
                houses
                    .iter()
                    .all(|seats| seats.len() == self.parliament.parties.len() && seats.iter().all(|&s| s < 4_096))
            })
            && self.ministries.iter().all(|ministry| {
                rules.body(ministry.body).is_some()
                    && person(ministry.minister)
                    && ministry.event < next
                    && ministry.party.is_none_or(|party| usize::from(party) < self.parliament.parties.len())
                    && [ministry.skill, ministry.loyalty, ministry.record, ministry.power].iter().all(|&v| v <= 100)
            })
            && self.laws.iter().all(|l| {
                line(l.law, &l.values, &l.before)
                    && l.event < next
                    && (0..=ONE).contains(&l.felt)
                    && rules.kind(l.kind).is_some()
            })
            && self
                .bills
                .iter()
                .all(|bill| fits_bill(rules, bill, people, next) && line(bill.law, &bill.values, &bill.before))
            && self.works.iter().all(|work| {
                rules.work(work.kind).is_some()
                    && (work.town as usize) < towns
                    && usize::from(work.stage) < rules.stages.len()
                    && usize::from(work.trouble) < Trouble::ALL.len()
                    && (0..=ONE).contains(&work.done)
                    && [work.cost, work.extra, work.paid, work.served].iter().all(|v| (0..1 << 56).contains(v))
                    && work.level < 3
                    && work.event < next
            })
            && self
                .opened
                .iter()
                .all(|work| rules.work(work.kind).is_some() && (work.town as usize) < towns && work.condition <= 100)
            && self.crisis.is_none_or(|crisis| rules.crisis(crisis.kind).is_some() && crisis.event < next)
            && self.relief.iter().all(|relief| relief.amount.abs() < 1 << 56)
    }
}

pub(crate) fn fits_bill(rules: &Rules, bill: &Bill, people: usize, next: EventId) -> bool {
    rules.kind(bill.kind).is_some()
        && rules
            .law(bill.law)
            .is_some_and(|law| law.parameters.len() == bill.values.len() && bill.before.len() == bill.values.len())
        && bill.author.index() < people
        && bill.stage < 10
        && bill.house < 2
        && bill.event < next
        && bill.offers.iter().all(|offer| offer.abs() <= 200)
}

impl Governments {
    pub fn of(&self, country: CountryId) -> &Government {
        &self.nations[country.index()]
    }

    pub fn fits(&self, geography: &Geography, rules: &Rules, people: usize, next: EventId) -> bool {
        let towns = geography.municipalities.names.len();
        self.nations.len() == geography.countries.len()
            && self.nations.iter().all(|government| government.fits(rules, people, towns, next))
            && self.local.fits(geography, rules)
            && self.local_bills.iter().all(|bill| fits_bill(rules, bill, people, next))
            && self.guests.iter().all(|country| country.index() < self.nations.len())
            && self.me.as_ref().is_none_or(|me| me.fits(geography, rules, people))
            && self.decisions.iter().all(|decision| decision.event < next)
    }
}
