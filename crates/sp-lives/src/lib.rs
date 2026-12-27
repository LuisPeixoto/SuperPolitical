//! People: what they remember, who they are family of, what they do for a living, what others know about them, and who goes on after them.
//!
//! It runs after everything else. Governments and elections decide; here those decisions become memories, and memories become the next ones.

pub mod dossier;
pub mod family;
pub mod memory;
pub mod rules;
pub mod step;
pub mod work;

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, Event, EventId, EventKind, News, PersonId, Place, Topic};
use sp_elections::Elections;
use sp_geo::Geography;
use sp_government::{Governments, Scene};

pub use dossier::{Dossier, Fact};
pub use family::{Clan, Kin};
use memory::{Recall, Recalls, why};
pub use rules::work_rules;
pub use step::Deed;
pub use work::Working;

/// Somebody the player was, and what history says of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Past {
    pub person: PersonId,
    /// 0 died and 1 left public life.
    pub how: u8,
    pub day: Date,
    /// From 0 to 100.
    pub score: u8,
    /// What they are remembered for, by its number.
    pub title: u8,
    pub event: EventId,
    /// The first day the player lived as them.
    pub from: Date,
    /// Poverty, production of a person and hunger of their country on the first day of their public life and on the last one.
    pub poverty: [i64; 2],
    pub each: [i64; 2],
    pub hunger: [i64; 2],
    /// Laws they brought, and how many still hold.
    pub laws: [u32; 2],
    /// Votes they won and lost.
    pub votes: [u32; 2],
    /// Years in offices.
    pub years: u32,
}

codec!(Past { person, how, day, score, title, event, from, poverty, each, hunger, laws, votes, years });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lives {
    pub recalls: Recalls,
    pub kin: Vec<Kin>,
    pub work: Option<Working>,
    pub dossiers: Vec<Dossier>,
    pub past: Vec<Past>,
    /// The player has to choose who goes on.
    pub waiting: bool,
    /// The day the player began the life they have now.
    pub since: Option<Date>,
    /// The last time something leaked from the government of the player, which nobody knows from whom.
    pub leak: Option<(Date, EventId)>,
}

codec!(Lives { recalls, kin, work, dossiers, past, waiting, since, leak });

/// A minister with less calm than this shows that they do not agree, one way or another.
const QUIET_BEFORE: i64 = 52;

impl Lives {
    /// The first day: the families of who is already known.
    pub fn new(scene: &mut Scene<'_>, governments: &Governments, began: EventId) -> Self {
        let mut lives = Self::default();
        for country in scene.lived() {
            if let Some(head) = scene.head(country) {
                lives.meet_family(scene, head, began);
            }
        }
        lives.begin(scene, governments, began);
        lives
    }

    /// The player begins a life, or goes on with the one of somebody else.
    pub fn begin(&mut self, scene: &mut Scene<'_>, governments: &Governments, cause: EventId) {
        let Some(player) = scene.people.player().map(|player| player.person) else { return };
        self.meet_family(scene, player, cause);
        let country = scene.people.country(player);
        let leaders: Vec<PersonId> =
            governments.nations[country.index()].parliament.parties.iter().filter_map(|party| party.leader).collect();
        for leader in leaders {
            self.meet_family(scene, leader, cause);
        }
        self.work = Some(Working::new(&scene.traits(player), scene.people.age(player, scene.day)));
        (self.waiting, self.since) = (false, Some(scene.day));
    }

    pub fn day(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        elections: &mut Elections,
        news: &[(EventId, Event)],
    ) {
        self.hear(scene, governments, news);
        self.work_today(scene, governments, elections);
        match scene.day.parts().2 {
            9 => self.families(scene, governments),
            10 => {
                self.recalls.fade(|person| scene.people.is_alive(person));
                self.dissent(scene, governments);
            }
            11 => self.look(scene),
            _ => {}
        }
    }

    /// The day of a player who was not in their place while the world lived it.
    pub fn seat_day(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        elections: &mut Elections,
        news: &[(EventId, Event)],
    ) {
        let player = scene.people.player().map(|player| player.person);
        let took = |event: &Event| {
            event.kind == EventKind::TookOffice
                && event.people.first().copied() == player
                && !matches!(event.place, Place::Locality(_) | Place::World)
        };
        if let Some(work) = self.work.as_mut().filter(|_| news.iter().any(|(_, event)| took(event))) {
            work.leave_for_office(scene.day);
        }
        if player.is_some_and(|player| !scene.people.is_alive(player)) {
            self.waiting = true;
        }
        self.work_today(scene, governments, elections);
    }

    fn work_today(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, elections: &mut Elections) {
        let (_, _, day) = scene.day.parts();
        if let Some(career) = elections.career.as_mut().filter(|career| scene.people.is_alive(career.person)) {
            self.work_day(scene, career);
            if day == 9 {
                self.work_month(scene, career, governments);
            }
        }
    }

    fn remember(&mut self, who: PersonId, about: PersonId, why: u8, weight: i64, day: Date, event: EventId) {
        self.recalls.add(Recall { who, about, why, weight: weight.clamp(-100, 100) as i16, day, event });
    }

    /// What happened today, as the ones who lived it will remember.
    fn hear(&mut self, scene: &mut Scene<'_>, governments: &Governments, news: &[(EventId, Event)]) {
        let player = scene.people.player().map(|player| player.person);
        for (id, event) in news {
            let first = event.people.first().copied();
            let country = match event.place {
                Place::Country(country) => country,
                Place::Region(region) => scene.geography.regions[region.index()].country,
                Place::Municipality(town) => scene.geography.country_of(town),
                _ => continue,
            };
            let head = scene.head(country);
            match event.kind {
                EventKind::TookOffice => {
                    if let (Some(person), Place::Country(_)) = (first, event.place) {
                        self.meet_family(scene, person, *id);
                    }
                    if first == player
                        && let Some(work) = &mut self.work
                        && !matches!(event.place, Place::Locality(_) | Place::World)
                    {
                        work.leave_for_office(scene.day);
                    }
                }
                EventKind::MinisterNamed => {
                    if let (Some(minister), Some(head)) = (first, head) {
                        self.remember(minister, head, why::NAMED, 34, scene.day, *id);
                    }
                }
                EventKind::MinisterLeft => {
                    if let (Some(minister), Some(head)) = (first.filter(|&one| scene.people.is_alive(one)), head) {
                        self.remember(minister, head, why::DISMISSED, -42, scene.day, *id);
                    }
                }
                EventKind::RaceDecided => {
                    if let [winner, loser, ..] = event.people[..] {
                        self.remember(loser, winner, why::DEFEATED, -38, scene.day, *id);
                        self.remember(winner, loser, why::DEFEATED, -14, scene.day, *id);
                    }
                }
                EventKind::PartyLeft | EventKind::PartyJoined => {
                    let kind = event.effects.iter().find(|effect| effect.what == EffectKind::Party).map(|e| e.amount);
                    let leader = governments.nations[country.index()]
                        .parliament
                        .parties
                        .iter()
                        .find(|party| Some(i64::from(party.kind)) == kind)
                        .and_then(|party| party.leader);
                    if let (Some(leader), Some(head)) = (leader, head) {
                        let weight = if event.kind == EventKind::PartyLeft { -26 } else { 24 };
                        self.remember(leader, head, why::HELPED, weight, scene.day, *id);
                    }
                }
                EventKind::LawPassed | EventKind::LawVetoed => {
                    let law = event
                        .effects
                        .iter()
                        .find(|effect| effect.what == EffectKind::Law)
                        .and_then(|effect| scene.rules.law(effect.amount as u16));
                    let (Some(law), Some(head)) = (law, head) else { continue };
                    if law.level != sp_government::Level::Nation {
                        continue;
                    }
                    let passed = event.kind == EventKind::LawPassed;
                    for minister in &governments.nations[country.index()].ministries {
                        let wants = sp_government::run::wish(law, &scene.traits(minister.minister).beliefs);
                        // Only who cares about it remembers it.
                        if wants.abs() > 26 {
                            let weight = wants / if passed { 6 } else { -6 };
                            self.remember(minister.minister, head, why::LAW, weight, scene.day, *id);
                        }
                    }
                }
                EventKind::PersonDied => {
                    if let Some(person) = first {
                        self.mourn(scene, person);
                        if Some(person) == player {
                            self.waiting = true;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Ministers and allies who do not agree: some say it, some tell a journalist, some leave, and some take their party with them (GOV-08).
    fn dissent(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) {
        for country in scene.lived() {
            let mine = governments.is_held(country);
            let Some(head) = scene.head(country) else { continue };
            let ideas = scene.traits(head).beliefs.map(i64::from);
            let mut random = scene.random(stream::LIVES, country.0 | 1 << 28);
            for at in 0..governments.nations[country.index()].ministries.len() {
                let ministry = &governments.nations[country.index()].ministries[at];
                let minister = ministry.minister;
                if minister == head || !scene.people.is_alive(minister) {
                    continue;
                }
                let traits = scene.traits(minister);
                let far =
                    traits.beliefs.iter().zip(ideas).map(|(&own, theirs)| (i64::from(own) - theirs).abs()).sum::<i64>()
                        / 4;
                let feeling = self.recalls.feeling(minister, head);
                // Some are faithful by nature, and some want the chair of the other.
                let nature = i64::from(traits.nature[5]) - 55 - (i64::from(traits.nature[0]) - 50) / 3;
                let calm = i64::from(ministry.loyalty) + feeling / 2 - far / 2 + i64::from(ministry.power) / 6 + nature;
                if calm > QUIET_BEFORE || !random.chance(1, if mine { 7 } else { 40 }) {
                    continue;
                }
                let cause = self.recalls.strongest(minister, head).filter(|one| one.weight < 0).map(|one| one.event);
                let because = cause.unwrap_or(ministry.event);
                let (body, party) = (ministry.body, ministry.party.map(usize::from));
                let (honest, ambitious, brave) =
                    (i64::from(traits.nature[1]), i64::from(traits.nature[0]), 100 - i64::from(traits.nature[3]));
                let government = &mut governments.nations[country.index()];
                if calm < 18 || (honest > 60 && calm < 30) {
                    // Too much for who has a word to keep.
                    let event = government.resign(scene, country, at, because);
                    self.remember(minister, head, why::SPOKE_AGAINST, -16, scene.day, event);
                    let liked = party.is_some_and(|at| government.parliament.parties[at].leader == Some(minister));
                    if let Some(party) = party.filter(|_| liked || ambitious > 70) {
                        let bond = &mut government.parliament.parties[party].bond;
                        *bond = (*bond - 140).max(20);
                    }
                    break;
                } else if honest + brave > ambitious + 40 {
                    let event = scene.write(
                        News::of(EventKind::MinisterDisagreed, country)
                            .because(Because::Event(because))
                            .because(Because::Of(Topic::Laws))
                            .about(Topic::Government)
                            .person(minister)
                            .with(EffectKind::Body, i64::from(body)),
                    );
                    government.trust = (government.trust - 3).max(-150);
                    let ministry = &mut government.ministries[at];
                    ministry.loyalty = ministry.loyalty.saturating_add(9).min(99);
                    self.remember(head, minister, why::SPOKE_AGAINST, -18, scene.day, event);
                } else {
                    // A leak has no name. The record keeps only what everybody can know: that it happened, and in which ministry.
                    let event = scene.write(
                        News::of(EventKind::SecretLeaked, country)
                            .because(Because::Of(Topic::Government))
                            .because(Because::Of(Topic::Laws))
                            .about(Topic::Mood)
                            .with(EffectKind::Body, i64::from(body)),
                    );
                    government.trust = (government.trust - 8).max(-150);
                    government.said = government.said.map(|said| (said - 5).max(-150));
                    if mine {
                        self.leak = Some((scene.day, event));
                    }
                }
            }
        }
    }

    /// The people somebody could go on as: children, partner, and who remembers them well and has weight.
    pub fn successors(
        &self,
        scene: &sp_government::View<'_>,
        governments: &Governments,
        person: PersonId,
    ) -> Vec<(PersonId, u8)> {
        let mut found: Vec<(PersonId, u8)> = Vec::new();
        let able = |one: PersonId| scene.people.is_alive(one) && scene.people.age(one, scene.day) >= 18;
        if let Some(kin) = self.kin(person) {
            found.extend(kin.children.iter().filter(|&&child| able(child)).map(|&child| (child, 0)));
            found.extend(kin.partner.filter(|&partner| able(partner)).map(|partner| (partner, 1)));
        }
        let country = scene.people.country(person);
        let government = &governments.nations[country.index()];
        let mut allies: Vec<(i64, PersonId)> = government
            .ministries
            .iter()
            .map(|ministry| ministry.minister)
            .chain(government.parliament.parties.iter().filter_map(|party| party.leader))
            .chain(scene.geography.regions_of(country).filter_map(|region| {
                scene
                    .offices
                    .holder(scene.geography, Place::Region(sp_core::RegionId::from_index(region)))
                    .map(|(one, ..)| one)
            }))
            .filter(|&one| one != person && able(one) && !found.iter().any(|(other, _)| *other == one))
            .map(|one| (self.recalls.feeling(one, person), one))
            .collect();
        allies.sort_by_key(|&(feeling, one)| (std::cmp::Reverse(feeling), one));
        allies.dedup_by_key(|(_, one)| *one);
        found.extend(allies.into_iter().take(4).map(|(_, one)| (one, 2)));
        found
    }

    pub fn fits(&self, geography: &Geography, people: usize, next: EventId) -> bool {
        let known = |person: PersonId| person.index() < people;
        let place = |place: Place| match place {
            Place::Country(id) => id.index() < geography.countries.len(),
            Place::Region(id) => id.index() < geography.regions.len(),
            Place::Municipality(id) => id.index() < geography.municipalities.names.len(),
            Place::World => true,
            Place::Locality(_) => false,
        };
        self.recalls.fits(people, next)
            && self.kin.is_sorted_by_key(|one| one.person)
            && self.kin.iter().all(|one| {
                known(one.person)
                    && one.partner.is_none_or(known)
                    && one.children.iter().chain(&one.parents).all(|&person| known(person))
                    && (0..=100).contains(&one.close)
            })
            && self.work.as_ref().is_none_or(|work| work.fits(people, place, next))
            && self.dossiers.iter().all(|one| known(one.person) && (0..=100).contains(&one.seen))
            && self.past.iter().all(|one| known(one.person) && one.event < next && one.score <= 100)
            && self.leak.is_none_or(|(_, event)| event < next)
    }
}

/// The country a person has to do with, for whoever writes about them.
pub fn country_of(scene: &Scene<'_>, person: PersonId) -> CountryId {
    scene.people.country(person)
}
