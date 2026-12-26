//! Groups that try to change decisions (MID-08), and the bodies linked to ministries, with somebody of their own at the head (GOV-09).

use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, PersonId, Topic, codec, ratio, toward};
use sp_government::law;
use sp_government::run::wish;

use crate::rules::{GROUPS, institution_rules};
use crate::{Hands, Institutions};

pub mod answer {
    pub const WAITING: u8 = 0;
    pub const RECEIVED: u8 = 1;
    pub const REFUSED: u8 = 2;
    pub const PROMISED: u8 = 3;
}

/// A group in front of the player: who speaks for it, what it asks and what it gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    pub kind: u8,
    pub person: PersonId,
    pub company: Option<u32>,
    /// How it sees the government, from -100 to 100.
    pub bond: i64,
    /// The law it wants moved, and whether it wants more (1) or less (-1) of it.
    pub law: u16,
    pub way: i16,
    pub offer: u8,
    pub since: Date,
    pub answer: u8,
    /// The day it asks for something else.
    pub until: Date,
}

codec!(Group { kind, person, company, bond, law, way, offer, since, answer, until });

/// A gift that is not only a gift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gift {
    pub group: u8,
    /// 0 a dinner and 1 a donation.
    pub kind: u8,
    pub amount: i64,
    pub until: Date,
    /// 0 waiting, 1 refused and 2 taken.
    pub answer: u8,
}

codec!(Gift { group, kind, amount, until, answer });

/// A body linked to a ministry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agency {
    pub number: u8,
    pub director: Option<PersonId>,
    pub until: Option<Date>,
    /// How free it is from who governs, and how well it works, from 0 to 100.
    pub free: i64,
    pub record: i64,
    /// What the director knows about the work.
    pub skill: i64,
}

codec!(Agency { number, director, until, free, record, skill });

/// How much each kind of group weighs in the parliament of a country, from 0 to 100, by the size of what it speaks for.
pub fn weights(hands: &Hands<'_, '_>, country: CountryId) -> [i64; GROUPS] {
    let nation = &hands.scene.economy.nations[country.index()];
    let climate = &hands.scene.society.climates[country.index()];
    let all = nation.output.iter().sum::<i64>().max(1);
    std::array::from_fn(|at| {
        let rule = &institution_rules().groups[at];
        let share = ratio(nation.output[rule.sector], all) / 10_000;
        let crowd = ratio(climate.sizes[rule.crowd], nation.people.max(1)) / 10_000;
        (rule.weight * 6 / 10 + share.min(40) * 6 / 10 + crowd.min(40) / 2).clamp(5, 98)
    })
}

/// How much a group wants more of a law, from -100 to 100.
pub fn wants(rules: &sp_government::Rules, group: usize, law: u16) -> i64 {
    rules.law(law).map_or(0, |law| wish(law, &institution_rules().groups[group].ideas))
}

/// What all the groups together do to a bill, from -100 (against) to 100.
pub fn pressure(rules: &sp_government::Rules, weights: &[i64; GROUPS], bill: &law::Bill) -> i64 {
    let Some(line) = rules.law(bill.law) else { return 0 };
    let way = law::push(line, &law::shares(line, &bill.before, &bill.values)).signum();
    let sum: i64 = (0..GROUPS).map(|at| wants(rules, at, bill.law) * way * weights[at]).sum();
    (sum / 260).clamp(-100, 100)
}

impl Institutions {
    /// A month of pressure on every parliament, and of the groups that talk to the player.
    pub fn lobby_month(&mut self, hands: &mut Hands<'_, '_>) {
        for country in hands.scene.lived() {
            if hands.governments.nations[country.index()].bills.is_empty() {
                continue;
            }
            let weights = weights(hands, country);
            let rules = hands.scene.rules;
            let government = &mut hands.governments.nations[country.index()];
            let liberal: Vec<i64> =
                government.parliament.parties.iter().map(|party| i64::from(party.economy)).collect();
            for bill in &mut government.bills {
                let push = pressure(rules, &weights, bill);
                for (offer, economy) in bill.offers.iter_mut().zip(&liberal) {
                    // Parties close to business hear it more.
                    let more = push * (40 + economy) / 1_000;
                    *offer = (i64::from(*offer) + more).clamp(-200, 200) as i16;
                }
            }
        }
        if let Some(country) = hands.home().filter(|&country| hands.governments.is_mine(country)) {
            self.visit(hands, country);
            self.offer_gifts(hands, country);
        } else {
            self.groups.clear();
            self.gifts.clear();
        }
        self.agencies_month(hands);
    }

    /// Groups ask for something, and remember the answer.
    fn visit(&mut self, hands: &mut Hands<'_, '_>, country: CountryId) {
        let today = hands.scene.day;
        let laws: Vec<u16> = hands.scene.rules.laws_of(sp_government::Level::Nation).map(|law| law.number).collect();
        for kind in 0..GROUPS {
            let old = self.groups.iter().position(|one| usize::from(one.kind) == kind);
            if old.is_some_and(|at| self.groups[at].until > today) {
                continue;
            }
            let mut random = hands.scene.random(stream::LOBBY, kind as u32);
            let mut best: Vec<(i64, u16)> =
                laws.iter().map(|&law| (wants(hands.scene.rules, kind, law), law)).collect();
            best.sort_by_key(|&(want, law)| (std::cmp::Reverse(want.abs()), law));
            let (want, law) = best[random.below(6.min(best.len() as u32)) as usize];
            let rule = &institution_rules().groups[kind];
            let company = hands
                .scene
                .companies
                .of(country)
                .filter(|(_, one)| usize::from(one.sector) == rule.sector && rule.sector < 8 && one.owner.is_some())
                .max_by_key(|&(at, one)| (one.revenue, std::cmp::Reverse(at)))
                .map(|(at, one)| (at, one.owner));
            let origin = hands.scene.memory.of(Some(country), Topic::Companies);
            let person = match (old.map(|at| self.groups[at].person), company) {
                (Some(person), _) if hands.scene.people.is_alive(person) => person,
                (_, Some((_, Some(owner)))) if hands.scene.people.is_alive(owner) => owner,
                _ => hands.scene.people.invent(hands.scene.geography, country, (36, 70), today, origin, &mut random),
            };
            let mut bond = old.map_or(0, |at| self.groups[at].bond);
            if old.is_some_and(|at| self.groups[at].answer == answer::WAITING) {
                // Nobody likes to wait for nothing.
                bond -= 8;
            }
            // Whoever promised and moved nothing is worse than who said no.
            if let Some(at) = old.filter(|&at| self.groups[at].answer == answer::PROMISED) {
                let one = self.groups[at];
                bond += if self.moved(hands, country, one.law, one.way, one.since) { 26 } else { -24 };
            }
            let group = Group {
                kind: kind as u8,
                person,
                company: company.map(|(at, _)| at),
                bond: toward(bond, 0, 8).clamp(-100, 100),
                law,
                way: if want < 0 { -1 } else { 1 },
                offer: rule.offers[random.below(2) as usize],
                since: today,
                answer: answer::WAITING,
                until: today.plus_days(150 + random.below(120) as i32),
            };
            match old {
                Some(at) => self.groups[at] = group,
                None => self.groups.push(group),
            }
        }
        self.groups.sort_by_key(|one| one.kind);
    }

    /// Whether a law went the way a group wanted since a day.
    fn moved(&self, hands: &Hands<'_, '_>, country: CountryId, number: u16, way: i16, since: Date) -> bool {
        let Some(rule) = hands.scene.rules.law(number) else { return false };
        hands.governments.nations[country.index()].laws.iter().any(|line| {
            line.law == number
                && line.since >= since
                && law::push(rule, &law::shares(rule, &line.before, &line.values)).signum() == i64::from(way)
        })
    }

    fn offer_gifts(&mut self, hands: &mut Hands<'_, '_>, country: CountryId) {
        let today = hands.scene.day;
        self.gifts.retain(|one| one.until > today || (one.answer == 2 && today.days() - one.until.days() < 900));
        let mut random = hands.scene.random(stream::LOBBY, 1 << 20);
        if self.gifts.iter().any(|one| one.answer == 0) || !random.chance(1, 3) {
            return;
        }
        let Some(group) = random.pick(&self.groups).copied() else { return };
        let kind = random.below(2) as u8;
        let wage = hands.scene.economy.nations[country.index()].average_wage();
        let amount = if kind == 0 { wage / 20 } else { wage * i64::from(1 + random.below(5)) };
        self.gifts.push(Gift { group: group.kind, kind, amount, until: today.plus_days(45), answer: 0 });
    }

    /// The bodies of the country of the player: terms end, and work follows who leads.
    fn agencies_month(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(country) = hands.home() else {
            self.agencies.clear();
            return;
        };
        let rules = institution_rules();
        let today = hands.scene.day;
        let origin = hands.scene.memory.of(Some(country), Topic::Government);
        let mine = hands.governments.is_mine(country);
        let independence = self.courts_of(country).independence;
        if self.agencies.is_empty() {
            for rule in &rules.agencies {
                let mut random = hands.scene.random(stream::LOBBY, 1 << 21 | u32::from(rule.number));
                let kind = rules.agency_kind(rule);
                let person =
                    hands.scene.people.invent(hands.scene.geography, country, (38, 66), today, origin, &mut random);
                let until = (kind.term > 0).then(|| today.plus_days(120 + random.below(1_400) as i32));
                self.agencies.push(Agency {
                    number: rule.number,
                    director: Some(person),
                    until,
                    free: (kind.free + independence / 4 - 12).clamp(5, 98),
                    record: 45 + i64::from(random.below(26)),
                    skill: 40 + i64::from(random.below(40)),
                });
            }
        }
        for at in 0..self.agencies.len() {
            let one = self.agencies[at];
            let Some(rule) = rules.agency(one.number) else { continue };
            let kind = rules.agency_kind(rule);
            let mut random = hands.scene.random(stream::LOBBY, 1 << 22 | u32::from(one.number));
            let gone = one.director.is_some_and(|person| !hands.scene.people.is_alive(person))
                || one.until.is_some_and(|until| until <= today);
            let agency = &mut self.agencies[at];
            if gone {
                (agency.director, agency.until) = (None, None);
            }
            if agency.director.is_none() && (!mine || random.chance(1, 9)) {
                // Somebody of the house takes it when nobody is named.
                let person =
                    hands.scene.people.invent(hands.scene.geography, country, (38, 66), today, origin, &mut random);
                agency.director = Some(person);
                agency.until = (kind.term > 0).then(|| today.plus_years(kind.term));
                agency.skill = 44 + i64::from(random.below(34));
            }
            let goal = if agency.director.is_some() { 14 + agency.skill * 6 / 10 + agency.free * 2 / 10 } else { 22 };
            agency.record = toward(agency.record, goal, 10).clamp(0, 100);
            agency.free = toward(agency.free, (kind.free + independence / 4 - 12).clamp(5, 98), 40);
            // The ministry works as well as what is linked to it.
            let (body, record) = (rule.body, agency.record);
            for ministry in
                hands.governments.nations[country.index()].ministries.iter_mut().filter(|one| one.body == body)
            {
                let now = i64::from(ministry.record);
                ministry.record = (now + (record - now).signum()).clamp(0, 100) as u8;
            }
        }
    }

    /// Who governs puts somebody at the head of a body. Somebody close helps the government and knows less about the work.
    pub(crate) fn name_director(
        &mut self,
        hands: &mut Hands<'_, '_>,
        country: CountryId,
        number: u8,
        close: bool,
    ) -> Option<EventId> {
        let rules = institution_rules();
        let kind = rules.agency_kind(rules.agency(number)?);
        let today = hands.scene.day;
        let origin = hands.scene.memory.of(Some(country), Topic::Government);
        let mut random = hands.scene.random(stream::LOBBY, 1 << 23 | u32::from(number));
        let person = hands.scene.people.invent(hands.scene.geography, country, (36, 66), today, origin, &mut random);
        let agency = self.agencies.iter_mut().find(|one| one.number == number)?;
        agency.director = Some(person);
        agency.until = (kind.term > 0).then(|| today.plus_years(kind.term));
        agency.skill = if close { 24 + i64::from(random.below(30)) } else { 58 + i64::from(random.below(36)) };
        agency.free = (agency.free + if close { -22 } else { 8 }).clamp(3, 98);
        let government = &mut hands.governments.nations[country.index()];
        if close {
            for party in government.parliament.parties.iter_mut().filter(|party| party.inside) {
                party.bond = (party.bond + 14).min(960);
            }
            government.trust = (government.trust - 3).max(-150);
        }
        Some(
            hands.scene.write(
                News::of(EventKind::AgencyNamed, country)
                    .because(Because::Event(origin))
                    .because(Because::Of(Topic::Government))
                    .person(person)
                    .with(EffectKind::Agency, number.into())
                    .with(EffectKind::Worked, i64::from(!close)),
            ),
        )
    }
}
