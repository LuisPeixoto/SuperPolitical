//! Institutions: who has power and does what they should not, who looks for it, courts, the press, the social network, groups that push, and what
//! countries try to know about each other.
//!
//! It runs last. Everybody else lives the day, and here somebody looks at what they did.

pub mod acts;
pub mod cases;
pub mod courts;
pub mod lobby;
pub mod media;
pub mod network;
pub mod rules;
pub mod spies;
pub mod step;

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, Event, EventId, EventKind, News, ONE, PersonId, Place, Topic, codec, scale,
};
use sp_elections::Elections;
use sp_geo::Geography;
use sp_geopolitics::Affairs;
use sp_government::{Governments, Scene};
use sp_lives::Lives;

pub use acts::Act;
pub use cases::{Case, Impeachment, Inquiry};
pub use courts::Courts;
pub use lobby::{Agency, Gift, Group};
pub use media::Outlet;
pub use network::Account;
pub use rules::institution_rules;
pub use spies::{Agents, Operation, Service};
pub use step::Measure;

/// Everything an institution can see and touch.
pub struct Hands<'a, 's> {
    pub scene: &'a mut Scene<'s>,
    pub governments: &'a mut Governments,
    pub elections: &'a mut Elections,
    pub affairs: &'a mut Affairs,
    pub lives: &'a mut Lives,
    /// What the offices have to do because of what was decided here.
    pub duties: Vec<Duty>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    /// Who governs a country leaves, and somebody takes the place.
    Fall(CountryId, EventId),
    /// The same for a region or a city.
    Vacate(Place, EventId),
    /// A vote was decided for somebody else.
    Elect(Place, PersonId),
}

impl Hands<'_, '_> {
    pub fn home_person(&self) -> Option<PersonId> {
        self.elections.career.as_ref().map(|career| career.person)
    }

    pub fn is_me(&self, person: PersonId) -> bool {
        self.home_person() == Some(person)
    }

    /// The country of the player.
    pub fn home(&self) -> Option<CountryId> {
        self.elections.career.as_ref().map(|career| career.country(self.scene.geography))
    }

    /// Money of a country in cents of a dollar, as the record keeps it.
    pub fn dollars(&self, country: CountryId, amount: i64) -> i64 {
        scale(amount, ONE, self.scene.economy.nations[country.index()].worth.max(1))
    }

    pub fn is_home(&self, country: CountryId) -> bool {
        self.home() == Some(country)
    }
}

/// Somebody asked to look for fraud in a vote that the player lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fraud {
    pub race: u32,
    pub due: Date,
    pub event: EventId,
}

codec!(Fraud { race, due, event });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Institutions {
    /// What nobody found yet.
    pub acts: Vec<Act>,
    pub cases: Vec<Case>,
    pub inquiries: Vec<Inquiry>,
    pub impeachments: Vec<Impeachment>,
    pub votes: Vec<cases::Voted>,
    /// Who cannot run for an office, and who is in prison, until when.
    pub barred: Vec<(PersonId, Date)>,
    pub jailed: Vec<(PersonId, Date)>,
    pub courts: Vec<Courts>,
    pub outlets: Vec<Outlet>,
    pub account: Option<Account>,
    pub groups: Vec<Group>,
    pub gifts: Vec<Gift>,
    /// The player tells everybody who was received.
    pub agenda: bool,
    pub agencies: Vec<Agency>,
    pub services: Vec<Service>,
    pub operations: Vec<Operation>,
    pub agents: Option<Agents>,
    pub fraud: Option<Fraud>,
    /// Illegal money of campaigns that already left a trail.
    pub hidden: u32,
    pub next: u32,
}

codec!(Institutions {
    acts,
    cases,
    inquiries,
    impeachments,
    votes,
    barred,
    jailed,
    courts,
    outlets,
    account,
    groups,
    gifts,
    agenda,
    agencies,
    services,
    operations,
    agents,
    fraud,
    hidden,
    next
});

impl Institutions {
    /// The first day: courts, outlets and services of every country.
    pub fn new(hands: &mut Hands<'_, '_>, began: EventId) -> Self {
        let mut all = Self { agenda: true, ..Self::default() };
        for country in hands.scene.geography.country_ids() {
            let courts = Courts::new(hands, country, began);
            all.courts.push(courts);
            all.services.push(Service::new(hands, country));
        }
        for country in hands.scene.lived() {
            all.outlets.extend(media::found(hands, country));
        }
        all
    }

    pub fn courts_of(&self, country: CountryId) -> &Courts {
        &self.courts[country.index()]
    }

    /// How many of ten looks find something in a country: what makes people think twice, from 0 to 100.
    pub fn control(&self, country: CountryId) -> i64 {
        let courts = self.courts_of(country);
        (courts.independence * 6 / 10 + courts.speed / 5 + self.press(country) / 4).clamp(0, 100)
    }

    pub fn is_barred(&self, person: PersonId, today: Date) -> bool {
        self.barred.iter().any(|&(one, until)| one == person && until > today)
    }

    /// The same eyes for everybody, the player too.
    pub fn eyes_of(&self, country: CountryId) -> [i64; rules::WATCHERS] {
        let courts = self.courts_of(country);
        acts::eyes(
            courts.independence,
            courts.speed,
            self.press(country),
            self.inquiries.iter().any(|one| one.country == country),
        )
    }

    pub fn day(&mut self, hands: &mut Hands<'_, '_>, news: &[(EventId, Event)]) {
        self.hear(hands, news);
        self.follow_player(hands);
        self.move_cases(hands);
        self.vote_impeachments(hands);
        self.judge_rules(hands);
        self.end_operations(hands);
        self.network_day(hands);
        self.look_for_fraud(hands);
        // Each part has a day of the month, so that none is long.
        match hands.scene.day.parts().2 {
            12 => self.acts_month(hands),
            13 => self.press_month(hands),
            14 => self.watch_governments(hands),
            15 => self.courts_month(hands),
            16 => self.lobby_month(hands),
            17 => self.spies_month(hands),
            _ => {}
        }
    }

    /// The day of a player who was not in their place while the world lived it.
    pub fn seat_day(&mut self, hands: &mut Hands<'_, '_>) {
        self.follow_player(hands);
        self.network_day(hands);
        self.look_for_fraud(hands);
    }

    fn hear(&mut self, hands: &mut Hands<'_, '_>, news: &[(EventId, Event)]) {
        for (id, event) in news {
            let Place::Country(country) = event.place else { continue };
            let effect =
                |what: EffectKind| event.effects.iter().find(|one| one.what == what).map(|effect| effect.amount);
            match event.kind {
                EventKind::LawPassed => {
                    if let Some(law) = effect(EffectKind::Law) {
                        self.hear_laws(hands, country, law as u16);
                    }
                }
                EventKind::RaceDecided => {
                    let gap = effect(EffectKind::Share).unwrap_or(0) - effect(EffectKind::Second).unwrap_or(0);
                    if effect(EffectKind::Second).is_some() && (0..9_000).contains(&gap) {
                        self.contest(hands, country, event, *id);
                    }
                }
                _ => {}
            }
        }
    }

    /// Who lost by very little asks to count again. It almost never changes, and where courts are weak nobody believes it.
    fn contest(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, event: &Event, cause: EventId) {
        let Some(&loser) = event.people.get(1).filter(|&&loser| !hands.is_me(loser)) else { return };
        let news = News::of(EventKind::VoteContested, country)
            .because(Because::Event(cause))
            .about(Topic::Votes)
            .person(loser)
            .with(EffectKind::Worked, 0);
        hands.scene.write(news);
        let weak = (50 - self.courts_of(country).independence).max(0);
        let government = &mut hands.governments.nations[country.index()];
        government.trust = (government.trust - weak / 3).max(-150);
    }

    /// The account of the player opens and closes with the life of the player, and hidden money of a campaign leaves a trail.
    fn follow_player(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(country) = hands.home() else {
            self.account = None;
            return;
        };
        if self.account.is_none() {
            self.account = step::open_account(hands, country);
        }
        let taken = hands.elections.career.as_ref().map_or(0, |career| career.hidden);
        if taken > self.hidden
            && let Some(person) = hands.home_person()
        {
            self.next += 1;
            let cause = hands.scene.memory.of(Some(country), Topic::Votes);
            let act = acts::commit(hands, self.next, country, person, 5, acts::NO_BODY, cause);
            self.acts.push(act);
        }
        self.hidden = taken;
    }

    /// Temptation, and the chance that somebody finds what was done.
    fn acts_month(&mut self, hands: &mut Hands<'_, '_>) {
        for country in hands.scene.lived() {
            if hands.governments.nations[country.index()].ministries.is_empty() {
                continue;
            }
            let control = self.control(country);
            let mut next = self.next;
            if let Some(act) = acts::tempt(hands, country, control, &mut next) {
                self.acts.push(act);
            }
            self.next = next;
        }
        acts::cool(&mut self.acts, hands.scene.day);
        let today = hands.scene.day;
        self.barred.retain(|&(_, until)| until > today);
        self.jailed.retain(|&(_, until)| until > today);
        let numbers: Vec<u32> = self.acts.iter().map(|act| act.number).collect();
        for number in numbers {
            let Some(at) = self.acts.iter().position(|act| act.number == number) else { continue };
            let act = self.acts[at];
            let eyes = self.eyes_of(act.country);
            let (chance, parts) = acts::risk(&act, &eyes);
            let mut random = hands.scene.random(stream::ACTS, number | 1 << 29);
            if !random.chance(chance as u32, 1000) {
                continue;
            }
            let Some(by) = sp_government::parliament::pick(&parts, &mut random) else { continue };
            if by == usize::from(rules::watcher::PRESS) {
                // A newspaper needs time to be sure. Until then, only who looks for it knows.
                if let Some(outlet) = self.who_digs(&act) {
                    if !self.outlets.iter().any(|one| one.dig.is_some_and(|dig| dig.act == number)) {
                        self.outlets[outlet].dig = Some(media::Dig { act: number, done: 12, since: today });
                    }
                    continue;
                }
            }
            self.acts.remove(at);
            self.discover(hands, act, by as u8, None);
        }
    }

    /// The end of what the player asked about a vote that was lost.
    fn look_for_fraud(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(fraud) = self.fraud.filter(|one| one.due <= hands.scene.day) else { return };
        self.fraud = None;
        let Some(country) = hands.home() else { return };
        let courts = self.courts_of(country);
        let guard = self.services[country.index()].guard[1];
        // It happens where nobody watches, and is found where somebody does.
        let dirty = (62 - courts.independence / 2 - guard / 3).clamp(1, 40);
        let mut random = hands.scene.random(stream::CASES, fraud.race | 1 << 21);
        let found = i64::from(random.below(100)) < dirty && i64::from(random.below(100)) < 35 + courts.independence / 2;
        let elected = if found { hands.elections.overturn(hands.scene, hands.governments, fraud.race) } else { None };
        let mut news = News::of(EventKind::VoteContested, country)
            .because(Because::Event(fraud.event))
            .about(Topic::Votes)
            .with(EffectKind::Worked, i64::from(found));
        if let Some(person) = hands.home_person() {
            news = news.person(person);
        }
        hands.scene.write(news);
        if let Some((place, person)) = elected {
            hands.duties.push(Duty::Elect(place, person));
        }
    }

    pub fn fits(&self, geography: &Geography, people: usize, companies: usize, next: EventId) -> bool {
        let rules = institution_rules();
        let countries = geography.countries.len();
        let known = |person: PersonId| person.index() < people;
        let company = |one: Option<u32>| one.is_none_or(|one| (one as usize) < companies);
        let act = |act: &Act| {
            usize::from(act.kind) < rules.practices.len()
                && act.country.index() < countries
                && known(act.person)
                && company(act.company)
                && act.cause < next
                && (0..=1000).contains(&act.trail)
                && (0..1 << 56).contains(&act.amount)
        };
        self.courts.len() == countries
            && self.services.len() == countries
            && self.services.iter().all(Service::fits)
            && self.courts.iter().all(|one| one.fits(people, next))
            && self.acts.iter().all(act)
            && self.cases.iter().all(|case| {
                act(&case.act)
                    && case.event < next
                    && case.stage < cases::stage::COUNT
                    && case.rank < 6
                    && case.outcome < 4
                    && usize::from(case.by) < rules::WATCHERS
                    && case
                        .evidence
                        .iter()
                        .all(|one| usize::from(one.kind) < rules.evidence.len() && one.strength <= 100)
            })
            && self.inquiries.iter().all(|one| one.country.index() < countries && one.event < next)
            && self.impeachments.iter().all(|one| one.country.index() < countries && one.event < next)
            && self.votes.iter().all(|vote| vote.country.index() < countries && vote.event < next)
            && self.barred.iter().chain(&self.jailed).all(|&(person, _)| known(person))
            && self.outlets.iter().all(|one| {
                one.country.index() < countries
                    && usize::from(one.name) < rules.outlets.len()
                    && company(one.owner)
                    && one.reporter.is_none_or(known)
            })
            && self.account.as_ref().is_none_or(|account| account.fits(people, next))
            && self
                .groups
                .iter()
                .all(|one| usize::from(one.kind) < rules::GROUPS && known(one.person) && usize::from(one.offer) < 6)
            && self.gifts.iter().all(|one| usize::from(one.group) < rules::GROUPS)
            && self.agencies.iter().all(|one| rules.agency(one.number).is_some() && one.director.is_none_or(known))
            && self.operations.iter().all(|one| {
                one.by.index() < countries
                    && one.target.index() < countries
                    && usize::from(one.goal) < rules.goals.len()
                    && usize::from(one.name) < rules.names.len()
                    && one.event < next
            })
            && self.agents.as_ref().is_none_or(|agents| {
                known(agents.director)
                    && agents.suspect.is_none_or(known)
                    && agents.reports.iter().all(|one| {
                        one.kind < spies::report::COUNT
                            && one.country.is_none_or(|country| country.index() < countries)
                            && one.person.is_none_or(known)
                            && one.event < next
                    })
            })
            && self.fraud.is_none_or(|fraud| fraud.event < next)
    }
}
