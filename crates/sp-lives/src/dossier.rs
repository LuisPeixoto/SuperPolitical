//! What the player knows about somebody, and how sure it is (SIM-07). Nothing here says more than what could be found: a fact that is only probable is
//! sometimes wrong, and nobody is told which one.

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{Date, PersonId, Random};
use sp_government::{Governments, Scene, View};

use crate::Lives;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dossier {
    pub person: PersonId,
    /// How much was seen, from 0 to 100. It gets old.
    pub seen: i64,
    /// Whether the player wants to hear about them.
    pub followed: bool,
    pub last: Date,
}

codec!(Dossier { person, seen, followed, last });

/// Kinds of facts.
pub mod fact {
    /// What they want. `value` is a goal.
    pub const WANTS: u8 = 0;
    /// Who they are close to.
    pub const CLOSE: u8 = 1;
    /// Who they cannot stand.
    pub const AGAINST: u8 = 2;
    /// Their party thinks of leaving the government, or of entering it.
    pub const MOVES: u8 = 3;
    /// How loyal a minister is. `value` goes from 0 to 100.
    pub const LOYAL: u8 = 4;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fact {
    pub kind: u8,
    pub about: Option<PersonId>,
    pub value: i64,
    /// 0 doubtful, 1 probable and 2 confirmed.
    pub sure: u8,
}

impl Lives {
    pub fn dossier(&self, person: PersonId) -> Option<&Dossier> {
        self.dossiers.iter().find(|one| one.person == person)
    }

    pub(crate) fn see(&mut self, person: PersonId, points: i64, today: Date) {
        match self.dossiers.iter_mut().find(|one| one.person == person) {
            Some(one) => (one.seen, one.last) = ((one.seen + points).clamp(0, 100), today),
            None => self.dossiers.push(Dossier { person, seen: points.clamp(0, 100), followed: false, last: today }),
        }
    }

    /// What is known gets old. Who is followed is seen a little every month.
    pub(crate) fn look(&mut self, scene: &Scene<'_>) {
        for one in &mut self.dossiers {
            one.seen = (one.seen - 3 + if one.followed { 6 } else { 0 }).clamp(0, 70.max(one.seen - 3));
        }
        self.dossiers.retain(|one| (one.seen > 0 || one.followed) && scene.people.is_alive(one.person));
    }

    /// How much the player knows about somebody: what was looked for, and what everybody sees in who has an office.
    pub fn known(&self, scene: &View<'_>, governments: &Governments, person: PersonId) -> i64 {
        let public = if scene.offices.post(scene.geography, person).is_some() { 24 } else { 8 };
        let near = governments.me.as_ref().and_then(|me| {
            let country = me.country(scene.geography);
            let inside = governments.nations[country.index()].ministries.iter().any(|one| one.minister == person);
            (inside && governments.is_mine(country)).then_some(22)
        });
        (public + near.unwrap_or(0) + self.dossier(person).map_or(0, |one| one.seen)).min(100)
    }

    /// The facts about somebody, each with how sure it is. The same month always tells the same.
    pub fn facts(&self, scene: &View<'_>, governments: &Governments, person: PersonId) -> Vec<Fact> {
        let known = self.known(scene, governments, person);
        let month = Date::from_days(scene.day.days() / 30 * 30);
        let mut random = Random::new(scene.seed, stream::LIVES, person.0 | 1 << 27, month);
        let sure = |random: &mut Random| {
            let at = known + i64::from(random.below(31)) - 15;
            if at > 66 { 2 } else { u8::from(at > 34) }
        };
        // A fact that is not confirmed may be wrong. Nobody says so.
        let wrong = |random: &mut Random, sure: u8| random.chance([38, 16, 0][usize::from(sure)], 100);
        let traits = scene.traits(person);
        let mut facts = Vec::new();
        let how = sure(&mut random);
        let goal = if wrong(&mut random, how) {
            i64::from(random.below(u32::from(sp_people::traits::GOALS)))
        } else {
            traits.goals.first().copied().map_or(0, i64::from)
        };
        facts.push(Fact { kind: fact::WANTS, about: None, value: goal, sure: how });
        let own = self.recalls.of(person);
        let mut others: Vec<PersonId> =
            own.iter().filter(|one| one.why != crate::memory::why::FAMILY).map(|one| one.about).collect();
        others.sort_unstable();
        others.dedup();
        let best =
            others.iter().copied().max_by_key(|&one| (self.recalls.feeling(person, one), std::cmp::Reverse(one)));
        let worst = others.iter().copied().min_by_key(|&one| (self.recalls.feeling(person, one), one));
        for (kind, one, right) in [(fact::CLOSE, best, true), (fact::AGAINST, worst, false)] {
            let Some(one) = one else { continue };
            let feeling = self.recalls.feeling(person, one);
            if (feeling > 0) != right || feeling.abs() < 12 {
                continue;
            }
            let how = sure(&mut random);
            // The wrong version says the opposite.
            let kind = if wrong(&mut random, how) { fact::CLOSE + fact::AGAINST - kind } else { kind };
            facts.push(Fact { kind, about: Some(one), value: feeling.abs(), sure: how });
        }
        let country = scene.people.country(person);
        let government = &governments.nations[country.index()];
        if let Some(party) = government.parliament.parties.iter().find(|party| party.leader == Some(person)) {
            let how = sure(&mut random);
            let moves = if party.inside { party.bond < 450 } else { party.bond > 480 };
            let moves = if wrong(&mut random, how) { !moves } else { moves };
            facts.push(Fact {
                kind: fact::MOVES,
                about: None,
                value: i64::from(moves) + 2 * i64::from(party.inside),
                sure: how,
            });
        }
        if let Some(ministry) = government.ministries.iter().find(|one| one.minister == person) {
            let how = sure(&mut random);
            // The less is known, the farther the guess.
            let off = (i64::from(random.below(61)) - 30) * (2 - i64::from(how)) / 2;
            facts.push(Fact {
                kind: fact::LOYAL,
                about: None,
                value: (i64::from(ministry.loyalty) + off).clamp(1, 99),
                sure: how,
            });
        }
        facts
    }
}
