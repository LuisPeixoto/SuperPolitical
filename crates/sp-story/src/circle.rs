//! The people around the player: who they are, how much they trust, what they say they want and what they really want.

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{Date, EventId, PersonId, Place, toward};
use sp_lives::memory::{Recall, why};
use sp_people::Sex;

use crate::book::Texts;
use crate::{Hands, MOST_PEOPLE, Story};

/// What somebody wants most. What they say they want is another of these.
pub mod want {
    pub const POWER: u8 = 0;
    pub const MONEY: u8 = 1;
    pub const RECOGNITION: u8 = 2;
    pub const SAFETY: u8 = 3;
    pub const REVENGE: u8 = 4;
    pub const BELONGING: u8 = 5;
    pub const JUSTICE: u8 = 6;
    pub const PEACE: u8 = 7;
    pub const COUNT: u8 = 8;
}

/// What somebody hides. Zero is nothing.
pub mod secret {
    pub const DEBT: u8 = 1;
    pub const AFFAIR: u8 = 2;
    pub const ILLNESS: u8 = 3;
    pub const SPEAKS_TO_RIVAL: u8 = 4;
    pub const TOOK_MONEY: u8 = 5;
    pub const LIED_ABOUT_PAST: u8 = 6;
    pub const COUNT: u8 = 7;
}

/// The names of what somebody wants, hides and is, for the scenes.
pub const WANTS: [&str; want::COUNT as usize] =
    ["power", "money", "recognition", "safety", "revenge", "belonging", "justice", "peace"];
pub const SECRETS: [&str; secret::COUNT as usize] = ["none", "debt", "affair", "illness", "spy", "bribe", "past"];
/// In the order of the nature of a person: ambition, honesty, warmth, caution, charm and loyalty.
pub const TEMPERS: [&str; 6] = ["bold", "honest", "warm", "careful", "charming", "loyal"];

pub(crate) fn is_word(word: &str) -> bool {
    word == "any" || WANTS.contains(&word) || SECRETS.contains(&word) || TEMPERS.contains(&word)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bond {
    pub person: PersonId,
    /// Who they are for the player: `aide`, `rival`, or a name of their own.
    pub key: String,
    /// What they are, for who came from a scene.
    pub title: Option<(String, String)>,
    /// From -100 to 100.
    pub trust: i16,
    pub respect: i16,
    /// From 0 to 100.
    pub fear: i16,
    /// What they owe the player. Below zero, the player owes them.
    pub owed: i16,
    /// How well the player knows them: 0 a face, 1 how they are, 2 what they want and 3 what they hide.
    pub known: u8,
    pub wants: u8,
    pub says: u8,
    pub hides: u8,
    pub since: Date,
    pub seen: Date,
}

codec!(Bond { person, key, title, trust, respect, fear, owed, known, wants, says, hides, since, seen });

/// What two people around the player are to each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tie {
    pub a: PersonId,
    pub b: PersonId,
    /// From -100 to 100.
    pub close: i16,
    /// 0 is what everybody sees, 1 is only of the two of them.
    pub hidden: u8,
    pub since: Date,
}

codec!(Tie { a, b, close, hidden, since });

impl Bond {
    pub fn fits(&self, people: usize) -> bool {
        self.person.index() < people
            && (-100..=100).contains(&self.trust)
            && (-100..=100).contains(&self.respect)
            && (0..=100).contains(&self.fear)
            && (-100..=100).contains(&self.owed)
            && self.known <= 3
            && self.wants < want::COUNT
            && self.says < want::COUNT
            && self.hides < secret::COUNT
    }
}

/// Who somebody is at the start: age, trust, respect, and what weighs more in what they want.
const FIRST: [(&str, (u32, u32), i16, i16); 7] = [
    ("aide", (48, 60), 48, 40),
    ("chief", (32, 46), 40, 35),
    ("rival", (36, 50), -25, 20),
    ("reporter", (28, 44), 0, 10),
    ("boss", (56, 70), 12, 5),
    ("neighbour", (42, 60), 35, 25),
    ("donor", (48, 66), 5, 8),
];

impl Story {
    pub fn bond(&self, key: &str) -> Option<&Bond> {
        self.circle.iter().find(|bond| bond.key == key)
    }

    pub fn bond_of(&self, person: PersonId) -> Option<&Bond> {
        self.circle.iter().find(|bond| bond.person == person)
    }

    pub(crate) fn bond_mut(&mut self, person: PersonId) -> Option<&mut Bond> {
        self.circle.iter_mut().find(|bond| bond.person == person)
    }

    /// The people of the first day: the family that is already there, and the ones politics brings.
    pub(crate) fn meet(&mut self, hands: &mut Hands<'_, '_>, player: PersonId, cause: EventId) {
        let kin = hands.lives.kin(player).cloned();
        if let Some(kin) = kin {
            if let Some(partner) = kin.partner {
                self.add(hands, "partner", partner, 55, 40);
            }
            // The youngest one is the one who still waits at the door.
            if let Some(&child) = kin.children.iter().max_by_key(|&&child| hands.world.people.birth(child)) {
                self.add(hands, "child", child, 70, 60);
            }
            for parent in kin.parents {
                let key = if hands.world.people.sex(parent) == Sex::Female { "mother" } else { "father" };
                self.add(hands, key, parent, 75, 50);
            }
        }
        let country = hands.world.people.country(player);
        let mut random = hands.world.random(stream::STORY, player.0);
        let own = hands.world.people.age(player, hands.world.day).max(20) as u32;
        for (key, age, trust, respect) in FIRST {
            // Who begins together grows old together.
            let age = if key == "rival" { (own.max(27) - 3, own.max(27) + 4) } else { age };
            let person =
                hands.world.people.invent(hands.world.geography, country, age, hands.world.day, cause, &mut random);
            self.add(hands, key, person, trust, respect);
        }
        let of = |story: &Self, key: &str| story.bond(key).map(|bond| bond.person);
        for (a, b, close, hidden) in [
            ("aide", "chief", 35, 0),
            ("rival", "boss", 40, 0),
            ("boss", "donor", 45, 0),
            ("rival", "donor", 25, 1),
            ("aide", "neighbour", 50, 0),
            ("chief", "reporter", 20, 1),
            ("partner", "mother", 30, 0),
            ("partner", "aide", -15, 0),
        ] {
            if let (Some(a), Some(b)) = (of(self, a), of(self, b)) {
                self.ties.push(Tie { a, b, close, hidden, since: hands.world.day });
            }
        }
        self.meet_head(hands);
    }

    /// Who governs the country is in the life of everybody who does not.
    fn meet_head(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(player) = hands.world.people.player().map(|player| player.person) else { return };
        let country = hands.world.people.country(player);
        let head = hands.world.offices.holder(hands.world.geography, Place::Country(country)).map(|(who, ..)| who);
        let before = self.circle.iter().position(|bond| bond.key == "head");
        if before.map(|at| self.circle[at].person) == head {
            return;
        }
        if let Some(at) = before {
            self.circle.remove(at);
        }
        if let Some(head) = head.filter(|&head| head != player && self.bond_of(head).is_none()) {
            self.add(hands, "head", head, 0, 15);
        }
    }

    pub(crate) fn add(&mut self, hands: &Hands<'_, '_>, key: &str, person: PersonId, trust: i16, respect: i16) {
        if self.circle.len() >= MOST_PEOPLE {
            // The one who left the life of the player long ago, and was never close, makes room.
            let least = (0..self.circle.len())
                .filter(|&at| !crate::book::CIRCLE.contains(&self.circle[at].key.as_str()))
                .min_by_key(|&at| (self.circle[at].seen, self.circle[at].person));
            let Some(at) = least else { return };
            let gone = self.circle.remove(at).person;
            self.ties.retain(|tie| tie.a != gone && tie.b != gone);
        }
        let day = hands.world.day;
        let mut random = sp_core::Random::new(hands.world.seed, stream::STORY, person.0 | 1 << 30, Date::from_days(0));
        let nature = hands.world.traits(person).nature;
        // Ambition pulls to power, empathy to others and caution to what is safe. The rest is of each one.
        let mut weights = [10_u32; want::COUNT as usize];
        weights[want::POWER as usize] += u32::from(nature[0]) / 2;
        weights[want::RECOGNITION as usize] += u32::from(nature[4]) / 4;
        weights[want::JUSTICE as usize] += u32::from(nature[1]) / 4;
        weights[want::BELONGING as usize] += u32::from(nature[2]) / 4;
        weights[want::SAFETY as usize] += u32::from(nature[3]) / 4;
        weights[want::MONEY as usize] += u32::from(100 - nature[1].min(100)) / 3;
        if key == "child" || key == "mother" || key == "father" {
            weights = [0; want::COUNT as usize];
            weights[want::BELONGING as usize] = 3;
            weights[want::PEACE as usize] = 2;
        }
        let wants = weighted(&mut random, &weights) as u8;
        // Who is honest says it. The others say what sounds better.
        let says = if random.chance(u32::from(nature[1]) + 10, 140) {
            wants
        } else {
            [want::JUSTICE, want::PEACE, want::BELONGING][random.below(3) as usize]
        };
        let hides = if key != "child" && random.chance(55, 100) { 1 + random.below(6) as u8 } else { 0 };
        self.circle.push(Bond {
            person,
            key: key.to_owned(),
            title: None,
            trust,
            respect,
            fear: 0,
            owed: 0,
            known: u8::from(matches!(key, "partner" | "child" | "mother" | "father" | "aide"))
                + u8::from(key == "partner"),
            wants,
            says,
            hides,
            since: day,
            seen: day,
        });
    }

    /// Somebody that a scene asks for. Who is new is born now and stays.
    pub(crate) fn find_or_make(
        &mut self,
        hands: &mut Hands<'_, '_>,
        key: &str,
        age: Option<(u32, u32)>,
        female: Option<bool>,
        title: Option<&Texts>,
    ) -> Option<PersonId> {
        if let Some(bond) = self.bond(key) {
            return Some(bond.person).filter(|&person| hands.world.people.is_alive(person));
        }
        let (age, title) = (age?, title?);
        let player = hands.world.people.player()?.person;
        let country = hands.world.people.country(player);
        let word = key.bytes().fold(7_u32, |sum, byte| sum.wrapping_mul(31).wrapping_add(u32::from(byte)));
        let mut random = hands.world.random(stream::STORY, word | 1 << 31);
        // A few tries find somebody of the sex the text needs.
        let mut person = None;
        for _ in 0..12 {
            let one = hands.world.people.invent(
                hands.world.geography,
                country,
                age,
                hands.world.day,
                self.event,
                &mut random,
            );
            let right = female.is_none_or(|female| (hands.world.people.sex(one) == Sex::Female) == female);
            person = Some(one);
            if right {
                break;
            }
        }
        let person = person?;
        self.add(hands, key, person, 5, 5);
        if let Some(bond) = self.bond_mut(person) {
            bond.title = Some((title.pt.clone(), title.en.clone()));
        }
        Some(person)
    }

    pub(crate) fn change_trust(&mut self, hands: &mut Hands<'_, '_>, person: PersonId, by: i16, event: EventId) {
        let day = hands.world.day;
        if let Some(bond) = self.bond_mut(person) {
            bond.trust = (bond.trust + by).clamp(-100, 100);
            bond.seen = day;
        }
        if let Some(about) = hands.world.people.player().map(|player| player.person) {
            hands.lives.recalls.add(Recall { who: person, about, why: why::TALKED, weight: by, day, event });
        }
    }

    /// What a day does to who is around: strong feelings get calmer, and who is not seen gets farther.
    pub(crate) fn age(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        self.meet_head(hands);
        self.inner.tired = (self.inner.tired - 6).max(0);
        self.inner.peace = toward(self.inner.peace, 62, 40);
        self.tension = (self.tension - 2).max(0);
        if day.parts().2 == 1 {
            for bond in &mut self.circle {
                bond.fear = (bond.fear - 3).max(0);
                let away = (day.days() - bond.seen.days()) / 30;
                if away > 5 && bond.trust > 15 {
                    bond.trust -= 1;
                }
            }
        }
        // A promise that nobody kept breaks on its day, and who heard it knows.
        let late: Vec<(PersonId, String)> = self
            .promises
            .iter_mut()
            .filter(|one| one.state == 0 && one.due < day)
            .map(|one| {
                one.state = 2;
                (one.to, one.key.clone())
            })
            .collect();
        for (to, key) in late {
            self.mark(&format!("broke {key}"), day);
            let event = self.lived.last().map_or(self.event, |one| one.event);
            self.change_trust(hands, to, -14, event);
        }
        let from = self.told.len().saturating_sub(12);
        self.told.drain(..from);
    }
}

/// One of several, by how much each one weighs. The sum is never zero here.
pub(crate) fn weighted(random: &mut sp_core::Random, weights: &[u32]) -> usize {
    let mut left = random.below(weights.iter().sum::<u32>().max(1));
    for (at, &weight) in weights.iter().enumerate() {
        if left < weight {
            return at;
        }
        left -= weight;
    }
    0
}
