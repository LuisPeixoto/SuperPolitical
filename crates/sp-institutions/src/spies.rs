//! Intelligence (DEF-07, DEF-11, DEF-12, DEF-13): reports that can be wrong, looking abroad, being looked at, and attacks on systems. All of it is
//! abstract: a target, a price, a chance and what happens after.

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventId, EventKind, News, PersonId, Topic, codec, part, scale, toward,
};
use sp_economy::Area;
use sp_geopolitics::ties::pair;
use sp_lives::memory::{Recall, why};

use crate::rules::{GUARDS, THREATS, institution_rules};
use crate::{Hands, Institutions};

pub mod report {
    pub const TROOPS: u8 = 0;
    pub const PRESSURE: u8 = 1;
    pub const MINISTER: u8 = 2;
    pub const MONEY: u8 = 3;
    pub const CYBER: u8 = 4;
    pub const ECONOMY: u8 = 5;
    pub const ARMED: u8 = 6;
    pub const COUP: u8 = 7;
    pub const COUNT: u8 = 8;
}

pub mod goal {
    pub const PLANS: u8 = 0;
    pub const NUMBERS: u8 = 1;
    pub const TABLE: u8 = 2;
    pub const AGENTS: u8 = 3;
    pub const TECHNOLOGY: u8 = 4;
}

/// What a service of a country is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Service {
    pub skill: i64,
    /// Secrecy of the ministries, votes, power and banks, and the phone of who governs, from 0 to 100.
    pub guard: [i64; GUARDS],
    /// Part of the money of defence, in thousandths.
    pub money: i64,
}

codec!(Service { skill, guard, money });

/// Somebody told something. The screen says how sure it is, and it can be wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    pub number: u32,
    pub kind: u8,
    pub country: Option<CountryId>,
    pub person: Option<PersonId>,
    /// A ministry, a target of an attack, or a size.
    pub value: i64,
    pub sure: u8,
    pub sources: u8,
    pub day: Date,
    pub event: EventId,
}

codec!(Report { number, kind, country, person, value, sure, sources, day, event });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operation {
    pub number: u32,
    pub name: u8,
    pub by: CountryId,
    pub target: CountryId,
    pub goal: u8,
    /// In cents of the money of who does it.
    pub cost: i64,
    pub chance: u8,
    pub since: Date,
    pub due: Date,
    pub event: EventId,
}

codec!(Operation { number, name, by, target, goal, cost, chance, since, due, event });

/// Something about another country that the player knows, until it is old.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Secret {
    pub country: CountryId,
    pub goal: u8,
    pub until: Date,
}

codec!(Secret { country, goal, until });

/// What only the service of the player has: who leads it, what it told, and who may be talking too much.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agents {
    pub country: CountryId,
    pub director: PersonId,
    pub loyalty: i64,
    pub reports: Vec<Report>,
    pub leaks: u16,
    pub leaks_before: u16,
    pub year: i32,
    pub suspect: Option<PersonId>,
    pub watched: bool,
    /// A friendly country that would share what it knows, and until when.
    pub friend: Option<(CountryId, Date)>,
    pub sharing: Option<CountryId>,
    /// Secrets of others that the player has: the country and what about.
    pub known: Vec<Secret>,
    /// The opposition was watched. It is a crime, and can be found.
    pub illegal: bool,
}

codec!(Agents {
    country,
    director,
    loyalty,
    reports,
    leaks,
    leaks_before,
    year,
    suspect,
    watched,
    friend,
    sharing,
    known,
    illegal
});

impl Service {
    pub fn new(hands: &Hands<'_, '_>, country: CountryId) -> Self {
        let mut random = hands.scene.random(stream::SPIES, country.0);
        let forces = &hands.affairs.postures[country.index()].forces;
        let base = 24 + forces.modern.iter().sum::<i64>() / 60 + i64::from(random.below(17));
        Self {
            skill: base.clamp(8, 92),
            guard: std::array::from_fn(|_| (base + 8 + i64::from(random.below(25)) - 12).clamp(8, 94)),
            money: 14,
        }
    }

    pub fn fits(&self) -> bool {
        (0..=100).contains(&self.skill)
            && self.guard.iter().all(|one| (0..=100).contains(one))
            && (0..=100).contains(&self.money)
    }
}

/// What a service costs in a year, in cents of the money of the country.
pub fn budget(hands: &Hands<'_, '_>, country: CountryId, service: &Service) -> i64 {
    hands.scene.economy.nations[country.index()].areas[Area::Defence.index()] * service.money / 1000
}

impl Institutions {
    /// The cost and the chance of an operation. The better the other side is protected, the harder.
    pub fn plan(&self, hands: &Hands<'_, '_>, by: CountryId, target: CountryId, goal: u8) -> (i64, i64) {
        let rule = &institution_rules().goals[usize::from(goal)];
        let (own, other) = (&self.services[by.index()], &self.services[target.index()]);
        let budget = budget(hands, by, own).max(1);
        let cost = scale(budget, rule.cost, 700).max(1);
        let chance = 74 + own.skill / 2 - rule.hard - (other.guard[0] + other.skill) / 3;
        (cost, chance.clamp(6, 92))
    }

    /// The threats to a country, from 0 to 100: from abroad, organized crime, systems, terrorism and a coup.
    pub fn threats(&self, hands: &Hands<'_, '_>, country: CountryId) -> [i64; THREATS] {
        let posture = &hands.affairs.postures[country.index()];
        let climate = &hands.scene.society.climates[country.index()];
        let guard = &self.services[country.index()].guard;
        let tension = hands.affairs.tension_of(country);
        [
            tension / 9,
            i64::from(climate.average.violence) / 45,
            tension / 14 + 62 - (guard[1] + guard[2]) / 3,
            posture.strain / 22,
            posture.strain / 14 - climate.approval / 40_000,
        ]
        .map(|value| value.clamp(3, 97))
    }

    /// A month of every service.
    pub fn spies_month(&mut self, hands: &mut Hands<'_, '_>) {
        for country in hands.scene.lived() {
            let service = &mut self.services[country.index()];
            let forces = &hands.affairs.postures[country.index()].forces;
            let goal = 20 + forces.modern.iter().sum::<i64>() / 60 + service.money;
            service.skill = toward(service.skill, goal.clamp(8, 95), 30);
            for guard in &mut service.guard {
                *guard = toward(*guard, (goal + 6).clamp(8, 95), 40);
            }
        }
        self.meddle(hands);
        self.attack_systems(hands);
        self.serve(hands);
    }

    /// Countries that do not trust each other look at each other, without the player too.
    fn meddle(&mut self, hands: &mut Hands<'_, '_>) {
        let mut random = hands.scene.random(stream::SPIES, 1 << 28);
        let arguing: Vec<[CountryId; 2]> = hands
            .affairs
            .disputes
            .iter()
            .filter(|one| one.ended.is_none() && one.sides[0] != one.sides[1])
            .map(|one| one.sides)
            .collect();
        for _ in 0..3 {
            let Some(&sides) = random.pick(&arguing) else { return };
            let turn = random.below(2) as usize;
            let (by, target) = (sides[turn], sides[1 - turn]);
            if hands.governments.is_mine(by) || self.operations.iter().any(|one| one.by == by) {
                continue;
            }
            let goal = random.below(institution_rules().goals.len() as u32) as u8;
            self.begin(hands, by, target, goal);
        }
    }

    pub(crate) fn begin(&mut self, hands: &mut Hands<'_, '_>, by: CountryId, target: CountryId, goal: u8) -> EventId {
        let (cost, chance) = self.plan(hands, by, target, goal);
        self.next += 1;
        let mut random = hands.scene.random(stream::SPIES, self.next | 1 << 27);
        let event =
            hands.affairs.ties.last(by, target).unwrap_or_else(|| hands.scene.memory.of(Some(by), Topic::Diplomacy));
        self.operations.push(Operation {
            number: self.next,
            name: random.below(institution_rules().names.len() as u32) as u8,
            by,
            target,
            goal,
            cost,
            chance: chance as u8,
            since: hands.scene.day,
            due: hands.scene.day.plus_days(60 + random.below(120) as i32),
            event,
        });
        event
    }

    /// Operations that end today: they work, they find nothing, or somebody is caught.
    pub fn end_operations(&mut self, hands: &mut Hands<'_, '_>) {
        let today = hands.scene.day;
        while let Some(at) = self.operations.iter().position(|one| one.due <= today) {
            let one = self.operations.remove(at);
            let mut random = hands.scene.random(stream::SPIES, one.number | 1 << 26);
            let worked = i64::from(random.below(100)) < i64::from(one.chance);
            let watch = self.services[one.target.index()];
            let caught = !worked && i64::from(random.below(100)) < 18 + watch.skill / 3 + watch.guard[0] / 4;
            let mine = hands.governments.is_mine(one.by);
            if caught {
                // The country that was looked at tells the world.
                let news = News::of(EventKind::SpyCaught, one.target)
                    .because(Because::Event(one.event))
                    .because(Because::Abroad(one.by, Topic::Diplomacy))
                    .about(Topic::Diplomacy)
                    .with(EffectKind::Country, one.by.0.into())
                    .with(EffectKind::Goal, one.goal.into());
                let event = hands.scene.write(news);
                hands.affairs.ties.change(one.by, one.target, -90);
                let tension = &mut hands.affairs.ties.tension[pair(one.by, one.target)];
                *tension = (*tension + 140).min(1000);
                hands.affairs.ties.note(one.by, one.target, event);
                continue;
            }
            if !mine {
                continue;
            }
            let news = News::of(EventKind::OperationEnded, one.by)
                .because(Because::Event(one.event))
                .because(Because::Of(Topic::Diplomacy))
                .with(EffectKind::Country, one.target.0.into())
                .with(EffectKind::Goal, one.goal.into())
                .with(EffectKind::Worked, i64::from(worked));
            let event = hands.scene.write(news);
            if worked {
                self.use_secret(hands, &one, event);
            }
        }
    }

    /// What a secret of another country is good for.
    fn use_secret(&mut self, hands: &mut Hands<'_, '_>, one: &Operation, event: EventId) {
        let today = hands.scene.day;
        self.next += 1;
        let number = self.next;
        let Some(agents) = &mut self.agents else { return };
        agents.known.retain(|secret| (secret.country, secret.goal) != (one.target, one.goal));
        agents.known.push(Secret { country: one.target, goal: one.goal, until: today.plus_years(1) });
        let tell = |kind: u8, value: i64| Report {
            number,
            kind,
            country: Some(one.target),
            person: None,
            value,
            sure: 93,
            sources: 3,
            day: today,
            event,
        };
        match one.goal {
            goal::PLANS => {
                let forces = &hands.affairs.postures[one.target.index()].forces;
                agents.reports.insert(0, tell(report::TROOPS, forces.all()));
            }
            goal::NUMBERS => {
                let growth = hands.scene.economy.nations[one.target.index()].confidence;
                agents.reports.insert(0, tell(report::ECONOMY, growth));
            }
            goal::AGENTS => {
                // Whoever was looking at this country is found.
                self.operations.retain(|other| other.by != one.target || other.target != one.by);
                self.services[one.by.index()].guard[0] = (self.services[one.by.index()].guard[0] + 8).min(96);
            }
            goal::TECHNOLOGY => {
                let nation = &mut hands.scene.economy.nations[one.by.index()];
                nation.productivity += part(nation.productivity, 600);
            }
            _ => {}
        }
    }

    /// Attacks on votes, companies, power and banks. What was protected goes on (DEF-13).
    fn attack_systems(&mut self, hands: &mut Hands<'_, '_>) {
        for country in hands.scene.lived() {
            let risk = self.threats(hands, country)[2];
            let mut random = hands.scene.random(stream::SPIES, country.0 | 1 << 25);
            if !random.chance((risk * risk / 420) as u32 + 1, 1000) {
                continue;
            }
            let target = random.below(GUARDS as u32 - 1) as usize;
            let guard = self.services[country.index()].guard[target];
            let held = i64::from(random.below(100)) < guard;
            let news = News::of(EventKind::CyberAttack, country)
                .because(Because::Of(Topic::Diplomacy))
                .because(Because::Of(Topic::Crime))
                .with(EffectKind::Goal, target as i64)
                .with(EffectKind::Worked, i64::from(held));
            hands.scene.write(news);
            let nation = &mut hands.scene.economy.nations[country.index()];
            let government = &mut hands.governments.nations[country.index()];
            if held {
                self.services[country.index()].guard[target] = (guard + 3).min(96);
            } else {
                nation.confidence = (nation.confidence - 18_000).max(600_000);
                government.trust = (government.trust - if target == 1 { 12 } else { 6 }).max(-150);
            }
        }
    }

    /// The service of the player: who leads it, what it tells this month, and what leaks.
    fn serve(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(country) = hands.home().filter(|&country| hands.governments.is_mine(country)) else {
            self.agents = None;
            return;
        };
        let today = hands.scene.day;
        let origin = hands.scene.memory.of(Some(country), Topic::Government);
        let mut random = hands.scene.random(stream::SPIES, 1 << 24);
        if self.agents.as_ref().is_none_or(|agents| agents.country != country) {
            let director =
                hands.scene.people.invent(hands.scene.geography, country, (44, 64), today, origin, &mut random);
            self.agents = Some(Agents {
                country,
                director,
                loyalty: 40 + i64::from(random.below(45)),
                reports: Vec::new(),
                leaks: 0,
                leaks_before: 0,
                year: today.year(),
                suspect: None,
                watched: false,
                friend: None,
                sharing: None,
                known: Vec::new(),
                illegal: false,
            });
        }
        let found = self.look_around(hands, country, &mut random);
        let skill = self.services[country.index()].skill;
        let Some(agents) = &mut self.agents else { return };
        if agents.year != today.year() {
            (agents.leaks_before, agents.leaks, agents.year) = (agents.leaks, 0, today.year());
        }
        if hands.lives.leak.is_some_and(|(day, _)| today.days() - day.days() <= 31) {
            agents.leaks += 1;
            // Sometimes the service points at who did it, and sometimes at somebody else.
            let ministries = &hands.governments.nations[country.index()].ministries;
            let weakest = ministries.iter().min_by_key(|one| one.loyalty).map(|one| one.minister);
            let other = random.pick(ministries).map(|one| one.minister);
            agents.suspect = if i64::from(random.below(100)) < 40 + skill / 2 { weakest } else { other };
            agents.watched = false;
        }
        agents.reports.retain(|one| today.days() - one.day.days() < 200);
        agents.known.retain(|secret| secret.until > today);
        for one in found {
            self.next += 1;
            // The same thing told again takes the place of the old one.
            agents.reports.retain(|old| {
                (old.kind, old.country, old.person) != (one.kind, one.country, one.person)
                    || old.value != one.value && one.kind > 2
            });
            agents.reports.insert(0, Report { number: self.next, ..one });
        }
        agents.reports.truncate(24);
        if agents.friend.is_some_and(|(_, until)| until <= today) {
            agents.friend = None;
        }
        if agents.friend.is_none() && agents.sharing.is_none() && random.chance(1, 8) {
            agents.friend = hands
                .scene
                .geography
                .country_ids()
                .filter(|&other| other != country && hands.scene.is_lived(other))
                .filter(|&other| hands.affairs.ties.trust(country, other) > 600)
                .max_by_key(|&other| (self.services[other.index()].skill, std::cmp::Reverse(other)))
                .map(|other| (other, today.plus_days(90)));
        }
        if agents.sharing.is_some_and(|friend| hands.affairs.ties.trust(country, friend) < 500) {
            agents.sharing = None;
        }
        // Looking at the opposition is a crime, and somebody always knows.
        if agents.illegal && random.chance(1, 14) {
            agents.illegal = false;
            self.next += 1;
            if let Some(head) = hands.scene.head(country) {
                let number = self.next;
                let act = crate::acts::commit(hands, number, country, head, 4, 1, origin);
                self.discover(hands, act, crate::rules::watcher::PRESS, None);
            }
        }
    }

    /// What there is to be told this month. Each one is drawn as true or as a mistake, by how sure it is.
    fn look_around(&self, hands: &Hands<'_, '_>, country: CountryId, random: &mut sp_core::Random) -> Vec<Report> {
        let today = hands.scene.day;
        let skill = self.services[country.index()].skill
            + self
                .agents
                .as_ref()
                .and_then(|agents| agents.sharing)
                .map_or(0, |friend| self.services[friend.index()].skill / 6);
        let affairs = &hands.affairs;
        let government = &hands.governments.nations[country.index()];
        let abroad = |topic: Topic| hands.scene.memory.of(Some(country), topic);
        let mut told: Vec<Report> = Vec::new();
        // How sure somebody is comes first, and says how often what they tell is right.
        let sureness = |random: &mut sp_core::Random| (skill + 8 + i64::from(random.below(47)) - 20).clamp(18, 96);
        let mut tell =
            |(sure, kind): (i64, u8), on: Option<CountryId>, person: Option<PersonId>, value: i64, event: EventId| {
                let sources = if sure > 80 {
                    3
                } else if sure > 55 {
                    2
                } else {
                    u8::from(sure > 38)
                };
                told.push(Report {
                    number: 0,
                    kind,
                    country: on,
                    person,
                    value,
                    sure: sure as u8,
                    sources,
                    day: today,
                    event,
                });
            };
        // The country that argues the most with this one.
        let rival = affairs
            .disputes
            .iter()
            .filter(|one| one.ended.is_none() && one.sides[0] != one.sides[1] && one.sides.contains(&country))
            .max_by_key(|one| (one.tension, std::cmp::Reverse(one.number)));
        if let Some(dispute) = rival {
            let other = if dispute.sides[0] == country { dispute.sides[1] } else { dispute.sides[0] };
            let event = dispute.chain.last().copied().unwrap_or_else(|| abroad(Topic::Diplomacy));
            // Being wrong is to see somebody else, or more than there is.
            let kind = if dispute.tension > 640 { report::TROOPS } else { report::PRESSURE };
            let value = affairs.postures[other.index()].forces.all();
            tell((sureness(random), kind), Some(other), None, value, event);
        }
        let sure = sureness(random);
        let right = i64::from(random.below(100)) < sure;
        let minister = if right {
            government.ministries.iter().min_by_key(|one| one.loyalty)
        } else {
            random.pick(&government.ministries)
        };
        if let Some(one) = minister.filter(|one| one.loyalty < 45 || (!right && random.chance(1, 4))) {
            tell((sure, report::MINISTER), None, Some(one.minister), i64::from(one.loyalty), one.event);
        }
        let hidden = self.acts.iter().filter(|act| act.country == country && act.body != crate::acts::NO_BODY);
        let hidden = hidden.max_by_key(|act| (act.trail, act.number)).map(|act| act.body);
        let body = if right { hidden } else { random.pick(&government.ministries).map(|one| one.body) };
        if let Some(body) = body.filter(|_| random.chance(1, 3)) {
            tell((sure, report::MONEY), None, None, body.into(), abroad(Topic::Budget));
        }
        let threats = self.threats(hands, country);
        if threats[2] > 34 && random.chance(1, 3) {
            let guard = &self.services[country.index()].guard;
            let weak = (0..GUARDS - 1).min_by_key(|&at| guard[at]).unwrap_or(0);
            let target = if right { weak as i64 } else { i64::from(random.below(GUARDS as u32 - 1)) };
            tell((sure, report::CYBER), None, None, target, abroad(Topic::Diplomacy));
        }
        if threats[3] > 26 && random.chance(1, 3) {
            tell((sureness(random), report::ARMED), None, None, threats[3], abroad(Topic::Mood));
        }
        if threats[4] > 30 && random.chance(1, 2) {
            tell((sureness(random), report::COUP), None, None, threats[4], abroad(Topic::Government));
        }
        told
    }

    /// Watches somebody who may be talking too much.
    pub(crate) fn watch(&mut self, hands: &mut Hands<'_, '_>, country: CountryId) -> Option<EventId> {
        let skill = self.services[country.index()].skill;
        let agents = self.agents.as_mut()?;
        let suspect = agents.suspect?;
        let mut random = hands.scene.random(stream::SPIES, suspect.0 | 1 << 23);
        agents.watched = true;
        let head = hands.scene.head(country)?;
        let origin = hands.scene.memory.of(Some(country), Topic::Government);
        self.services[country.index()].guard[0] = (self.services[country.index()].guard[0] + 5).min(96);
        if i64::from(random.below(100)) > 55 + skill / 3 {
            // They notice, and do not like it.
            hands.lives.recalls.add(Recall {
                who: suspect,
                about: head,
                why: why::LOOKED_INTO,
                weight: -26,
                day: hands.scene.day,
                event: origin,
            });
        }
        Some(origin)
    }
}
