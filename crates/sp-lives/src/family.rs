//! Partners, children and the names that stay (PER-05). Only people of the record have a family here: who governs a country, who leads a party of the
//! country of the player, and the player.

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, EventId, EventKind, News, PersonId, Place, Topic, toward};
use sp_government::{Governments, Scene};

use crate::Lives;
use crate::memory::{Recall, why};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kin {
    pub person: PersonId,
    pub partner: Option<PersonId>,
    pub children: Vec<PersonId>,
    /// Father and mother, when the player has them.
    pub parents: Vec<PersonId>,
    /// How close the family is, from 0 to 100. Work takes it and time gives it back.
    pub close: i64,
}

codec!(Kin { person, partner, children, parents, close });

impl Lives {
    pub fn kin(&self, person: PersonId) -> Option<&Kin> {
        self.kin.binary_search_by_key(&person, |one| one.person).ok().map(|at| &self.kin[at])
    }

    fn kin_mut(&mut self, person: PersonId) -> Option<&mut Kin> {
        self.kin.binary_search_by_key(&person, |one| one.person).ok().map(|at| &mut self.kin[at])
    }

    /// Time with the family, or away from it.
    pub fn closer(&mut self, person: PersonId, by: i64) {
        if let Some(kin) = self.kin_mut(person) {
            kin.close = (kin.close + by).clamp(0, 100);
        }
    }

    /// Gives somebody the family they already had when they became known.
    pub fn meet_family(&mut self, scene: &mut Scene<'_>, person: PersonId, cause: EventId) {
        if self.kin(person).is_some() || !scene.people.is_alive(person) {
            return;
        }
        let country = scene.people.country(person);
        let mut random = scene.random(stream::LIVES, person.0);
        let age = scene.people.age(person, scene.day).max(18) as u32;
        let player = scene.people.player().is_some_and(|player| player.person == person);
        let married = age > 24 && random.chance(if age > 34 { 78 } else { 45 }, 100);
        let partner = married.then(|| {
            let around = (age.saturating_sub(6).max(22), age + 5);
            scene.people.invent(scene.geography, country, around, scene.day, cause, &mut random)
        });
        let mut children = Vec::new();
        if let Some(partner) = partner {
            // The first one came some years after twenty-four, and the others after.
            let years = age.saturating_sub(26);
            let count = if years == 0 { 0 } else { random.below(4).min(years / 3 + 1) };
            let mut old = years.min(34);
            for _ in 0..count {
                let born = scene.day.plus_days(-(old as i32 * 365 + random.below(360) as i32) - 1);
                if born > scene.people.birth(person).plus_years(17) {
                    children.push(scene.people.bear(scene.geography, [person, partner], born, cause, &mut random));
                }
                old = old.saturating_sub(2 + random.below(5));
                if old == 0 {
                    break;
                }
            }
        }
        // Who somebody plays also has parents, if time let them.
        let parents = if player && age < 58 {
            let alive = (0..2).filter(|_| random.chance(100 - age.min(80), 60)).count();
            (0..alive)
                .map(|_| {
                    scene.people.invent(scene.geography, country, (age + 20, age + 34), scene.day, cause, &mut random)
                })
                .collect()
        } else {
            Vec::new()
        };
        for &parent in &parents {
            scene.people.take_name(parent, person);
        }
        for &relative in partner.iter().chain(&children).chain(&parents) {
            self.recalls.add(Recall {
                who: relative,
                about: person,
                why: why::FAMILY,
                weight: 55,
                day: scene.day,
                event: cause,
            });
        }
        let at = self.kin.partition_point(|one| one.person < person);
        self.kin.insert(at, Kin { person, partner, children, parents, close: 62 });
    }

    /// Marriages, births and children who grow, once a month.
    pub(crate) fn families(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) {
        let player = scene.people.player().map(|player| player.person);
        for at in 0..self.kin.len() {
            let person = self.kin[at].person;
            if !scene.people.is_alive(person) {
                continue;
            }
            let country = scene.people.country(person);
            let age = scene.people.age(person, scene.day);
            let mine = player == Some(person);
            let mut random = scene.random(stream::LIVES, person.0 | 1 << 30);
            let single = self.kin[at].partner.is_none_or(|partner| !scene.people.is_alive(partner));
            if single && (24..60).contains(&age) && random.chance(1, 90) {
                let around = ((age - 6).max(22) as u32, (age + 5) as u32);
                let origin = scene.people.origin(person);
                let partner = scene.people.invent(scene.geography, country, around, scene.day, origin, &mut random);
                self.kin[at].partner = Some(partner);
                let event = scene.write(
                    News::of(EventKind::Married, country)
                        .because(Because::Event(origin))
                        .person(person)
                        .person(partner),
                );
                self.recalls.add(Recall {
                    who: partner,
                    about: person,
                    why: why::FAMILY,
                    weight: 60,
                    day: scene.day,
                    event,
                });
                continue;
            }
            let partner = self.kin[at].partner.filter(|&partner| scene.people.is_alive(partner));
            if let Some(partner) = partner
                && age < 47
                && scene.people.age(partner, scene.day) < 47
                && self.kin[at].children.len() < 4
                && random.chance(1, 75)
            {
                let origin = scene.people.origin(person);
                let child = scene.people.bear(scene.geography, [person, partner], scene.day, origin, &mut random);
                self.kin[at].children.push(child);
                let event = scene.write(
                    News::of(EventKind::ChildBorn, country)
                        .because(Because::Event(origin))
                        .person(person)
                        .person(child),
                );
                self.recalls.add(Recall {
                    who: child,
                    about: person,
                    why: why::FAMILY,
                    weight: 60,
                    day: scene.day,
                    event,
                });
                if mine {
                    self.kin[at].close = (self.kin[at].close + 12).min(100);
                }
            }
            if mine {
                let busy = governments.me.is_some() || self.work.as_ref().is_some_and(|work| work.job.is_some());
                self.kin[at].close = toward(self.kin[at].close, if busy { 46 } else { 78 }, 14);
            }
        }
        self.kin.retain(|one| {
            scene.people.is_alive(one.person)
                || !one.children.is_empty()
                || scene.people.former().iter().any(|former| former.person == one.person)
        });
        self.heirs(scene, governments);
    }

    /// Children of who was somebody sometimes become somebody. They take the place of a leader who died, or who lost everything.
    fn heirs(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) {
        for country in scene.lived() {
            let mut random = scene.random(stream::LIVES, country.0 | 1 << 29);
            if !random.chance(1, 60) {
                continue;
            }
            let able: Vec<(PersonId, PersonId)> = self
                .kin
                .iter()
                .filter(|one| scene.people.country(one.person) == country)
                .flat_map(|one| one.children.iter().map(move |&child| (child, one.person)))
                .filter(|&(child, _)| {
                    scene.people.is_alive(child)
                        && (32..66).contains(&scene.people.age(child, scene.day))
                        && scene.people.player().is_none_or(|player| player.person != child)
                        && scene.offices.post(scene.geography, child).is_none()
                })
                .collect();
            // The one who wants it the most, and speaks the best.
            let best = able.into_iter().max_by_key(|&(child, _)| {
                let traits = scene.traits(child);
                (
                    i64::from(traits.nature[0]) + i64::from(traits.nature[4]) + i64::from(traits.skills[0]),
                    std::cmp::Reverse(child),
                )
            });
            let Some((child, parent)) = best else { continue };
            let traits = scene.traits(child);
            if traits.nature[0] < 45 {
                continue;
            }
            let parliament = &mut governments.nations[country.index()].parliament;
            if parliament.parties.iter().any(|party| party.leader == Some(child)) {
                continue;
            }
            let led = parliament.parties.iter().position(|party| party.leader == Some(parent));
            let natural = parliament.natural(scene.seed, child, &traits);
            let Some(party) = led.or(natural).filter(|&at| {
                let leader = parliament.parties[at].leader;
                leader.is_none_or(|leader| {
                    leader == parent || scene.people.age(leader, scene.day) > 64 || !scene.people.is_alive(leader)
                }) && leader.is_none_or(|leader| scene.people.player().is_none_or(|player| player.person != leader))
            }) else {
                continue;
            };
            parliament.parties[party].leader = Some(child);
            let kind = parliament.parties[party].kind;
            self.meet_family(scene, child, scene.people.origin(child));
            let cause = scene.people.origin(child);
            scene.write(
                News::of(EventKind::HeirRose, country)
                    .because(Because::Event(cause))
                    .because(Because::Of(Topic::Government))
                    .person(child)
                    .person(parent)
                    .with(EffectKind::Party, i64::from(kind)),
            );
        }
    }

    /// Somebody of a family died.
    pub(crate) fn mourn(&mut self, scene: &Scene<'_>, person: PersonId) {
        if let Some(player) = scene.people.player().map(|player| player.person)
            && let Some(kin) = self.kin_mut(player)
            && (kin.partner == Some(person) || kin.children.contains(&person) || kin.parents.contains(&person))
        {
            kin.close = (kin.close + 8).min(100);
            if let Some(work) = &mut self.work {
                work.energy = (work.energy - 25).max(5);
            }
        }
    }

    /// Families with more than one person of weight in a country: who has offices, who leads parties and who owns companies.
    pub fn clans(
        &self,
        scene: &sp_government::View<'_>,
        governments: &Governments,
        companies: &sp_economy::Companies,
        country: CountryId,
    ) -> Vec<Clan> {
        let mut clans: Vec<Clan> = Vec::new();
        let mut add =
            |root: PersonId, person: PersonId, weight: i64| match clans.iter_mut().find(|clan| clan.root == root) {
                Some(clan) => {
                    if !clan.people.contains(&person) {
                        clan.people.push(person);
                        clan.weight += weight;
                    }
                }
                None => clans.push(Clan { root, people: vec![person], weight }),
            };
        // The oldest of the line gives the name to the group.
        let root = |mut person: PersonId| {
            for _ in 0..6 {
                match scene.people.parents(person) {
                    Some([parent, _]) => person = parent,
                    None => break,
                }
            }
            person
        };
        for party in &governments.nations[country.index()].parliament.parties {
            if let Some(leader) = party.leader {
                add(root(leader), leader, 20 + party.liked / 20_000);
            }
        }
        for (_, company) in companies.of(country) {
            if let Some(owner) = company.owner {
                add(root(owner), owner, 10 + company.share / 20_000);
            }
        }
        if let Some((head, ..)) = scene.offices.holder(scene.geography, Place::Country(country)) {
            add(root(head), head, 60);
        }
        for region in scene.geography.regions_of(country) {
            let place = Place::Region(sp_core::RegionId::from_index(region));
            if let Some((head, ..)) = scene.offices.holder(scene.geography, place) {
                add(root(head), head, 14);
            }
        }
        for kin in self.kin.iter().filter(|one| scene.people.country(one.person) == country) {
            for &relative in kin.children.iter().chain(&kin.partner).filter(|&&one| scene.people.is_alive(one)) {
                add(root(kin.person), relative, 2);
            }
        }
        clans.retain(|clan| clan.people.len() > 1);
        clans.sort_by_key(|clan| (std::cmp::Reverse(clan.weight), clan.root));
        clans
    }
}

/// A family that weighs in a country.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clan {
    pub root: PersonId,
    pub people: Vec<PersonId>,
    pub weight: i64,
}
