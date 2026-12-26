//! Who somebody is: face, character, beliefs and trade. It is worked out from the seed and the number of the person, so it costs nothing to keep
//! and never changes. What a person lives, wins and loses comes from the record of events.

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{Date, PersonId, Random, Seed};
use sp_geo::Culture;

use crate::person::Sex;

/// The parts of a drawn face. The interface knows how to draw each number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looks {
    /// 0 to 6, the tones of the portraits.
    pub skin: u8,
    /// Black, brown, light brown, blond, red. Age turns it grey.
    pub hair: u8,
    /// The cut, among the ones of each sex.
    pub cut: u8,
    /// 0 to 100, from narrow to wide.
    pub face: u8,
    pub eyes: u8,
    pub eye_color: u8,
    pub glasses: bool,
    /// 0 is none.
    pub beard: u8,
    pub earrings: bool,
    pub clothes: u8,
}

codec!(Looks { skin, hair, cut, face, eyes, eye_color, glasses, beard, earrings, clothes });

pub const CUTS: u8 = 8;
const SCARF: u8 = 7;
pub const BEARDS: u8 = 4;
pub const CLOTHES: u8 = 6;
pub const EYE_COLORS: u8 = 4;
pub const PROFESSIONS: u8 = 15;
pub const DEGREES: u8 = 4;
pub const GOALS: u8 = 8;
pub const BELIEFS: usize = 4;
pub const NATURES: usize = 6;
pub const SKILLS: usize = 6;

/// Every number goes from 0 to 100.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Traits {
    pub looks: Looks,
    /// Economy (state to market), customs (liberal to traditional), nature (use to protect), world (alone to together).
    pub beliefs: [u8; BELIEFS],
    /// Ambition, honesty, empathy, caution, charisma, loyalty.
    pub nature: [u8; NATURES],
    /// Speaking, bargaining, managing, knowledge, endurance, organizing.
    pub skills: [u8; SKILLS],
    /// Medicine, engineering, law, technology, education, management, economics, farming, industry, commerce, communication, security, politics,
    /// diplomacy, research.
    pub profession: u8,
    /// Primary, high school, university, postgraduate.
    pub degree: u8,
    /// What this person wants most, and then.
    pub goals: Vec<u8>,
}

/// How common each profession is among the ones who govern.
const TRADES: [u32; PROFESSIONS as usize] = [7, 7, 18, 3, 13, 11, 8, 9, 4, 11, 5, 5, 6, 1, 2];

/// The traits of a person nobody designed.
pub fn of(seed: Seed, person: PersonId, sex: Sex, culture: &Culture) -> Traits {
    let mut random = Random::new(seed, stream::TRAITS, person.0, Date::from_days(0));
    let looks = looks(&mut random, sex, culture);
    // Most people are near the middle: the sum of three draws.
    let mut middle = |around: u32| {
        let draw = random.below(34) + random.below(34) + random.below(34);
        (draw + around).saturating_sub(50).min(100) as u8
    };
    let beliefs = std::array::from_fn(|_| middle(50));
    let nature = std::array::from_fn(|at| middle(if at == 0 { 62 } else { 52 }));
    let skills = std::array::from_fn(|_| middle(55));
    let profession = weighted(&mut random, &TRADES);
    // A doctor, an engineer or a lawyer went to university.
    let needs_degree = matches!(profession, 0..=2 | 4 | 6 | 13 | 14);
    let degree =
        if needs_degree { 2 + u8::from(random.chance(1, 3)) } else { weighted(&mut random, &[12, 38, 38, 12]) };
    let first = random.below(u32::from(GOALS)) as u8;
    let second = (first + 1 + random.below(u32::from(GOALS) - 1) as u8) % GOALS;
    Traits { looks, beliefs, nature, skills, profession, degree, goals: vec![first, second] }
}

/// What a child takes from two parents: the face mostly from them, and the ideas half from them and half from life.
pub fn inherit(seed: Seed, person: PersonId, own: Traits, first: &Traits, second: &Traits) -> Traits {
    let mut random = Random::new(seed, stream::TRAITS, person.0 | 1 << 31, Date::from_days(0));
    let mut either = |a: u8, b: u8| if random.chance(1, 2) { a } else { b };
    let (a, b) = (&first.looks, &second.looks);
    let skin = if a.skin.abs_diff(b.skin) > 1 && either(0, 1) == 0 {
        u8::midpoint(a.skin, b.skin)
    } else {
        either(a.skin, b.skin)
    };
    let looks = Looks {
        skin,
        hair: either(a.hair, b.hair),
        face: u8::midpoint(either(a.face, b.face), u8::midpoint(a.face, own.looks.face)),
        eyes: u8::midpoint(either(a.eyes, b.eyes), u8::midpoint(b.eyes, own.looks.eyes)),
        eye_color: either(a.eye_color, b.eye_color),
        ..own.looks
    };
    let mix = |a: u8, b: u8, own: u8| ((u16::from(a) + u16::from(b) + 2 * u16::from(own)) / 4) as u8;
    let profession = match random.below(4) {
        0 => first.profession,
        1 => second.profession,
        _ => own.profession,
    };
    Traits {
        looks,
        beliefs: std::array::from_fn(|at| mix(first.beliefs[at], second.beliefs[at], own.beliefs[at])),
        nature: std::array::from_fn(|at| mix(first.nature[at], second.nature[at], own.nature[at])),
        skills: std::array::from_fn(|at| mix(first.skills[at], second.skills[at], own.skills[at])),
        profession,
        degree: own.degree.max(first.degree.min(second.degree)),
        goals: own.goals,
    }
}

fn looks(random: &mut Random, sex: Sex, culture: &Culture) -> Looks {
    let skin = weighted(random, &culture.skin);
    let hair = weighted(random, &culture.hair);
    let female = sex == Sex::Female;
    Looks {
        skin,
        hair,
        cut: cut(random, female, skin, culture.scarf),
        face: random.below(101) as u8,
        eyes: random.below(101) as u8,
        // Light eyes go with light hair.
        eye_color: if random.chance(u32::from(hair), 5) {
            1 + random.below(u32::from(EYE_COLORS) - 1) as u8
        } else {
            0
        },
        glasses: random.chance(1, 4),
        beard: if female || random.chance(1, 2) { 0 } else { 1 + random.below(u32::from(BEARDS) - 1) as u8 },
        earrings: female && random.chance(1, 2),
        clothes: random.below(u32::from(CLOTHES)) as u8,
    }
}

/// Women: long, wavy, bob, short, curls, afro, bun, scarf. Men: short, quiff, crew, receding, bald, curly. The hair goes with the person.
fn cut(random: &mut Random, female: bool, skin: u8, scarf: u32) -> u8 {
    let curly = matches!(skin, 4 | 5);
    let options: &[u8] = match (female, curly) {
        (true, _) if random.chance(scarf, 100) => &[SCARF],
        (true, true) => &[3, 4, 4, 5, 5, 6],
        (true, false) if skin == 3 => &[0, 1, 2, 3, 4, 4, 6],
        (true, false) => &[0, 0, 1, 1, 2, 2, 3, 6],
        (false, true) => &[2, 4, 5, 5, 5],
        (false, false) => &[0, 0, 0, 1, 1, 2, 3, 3, 4],
    };
    random.pick(options).copied().unwrap_or(0)
}

fn weighted(random: &mut Random, weights: &[u32]) -> u8 {
    let mut left = random.below(weights.iter().sum());
    for (at, &weight) in weights.iter().enumerate() {
        if left < weight {
            return at as u8;
        }
        left -= weight;
    }
    0
}

impl Traits {
    /// What comes from the player or from a file makes sense.
    pub fn is_valid(&self) -> bool {
        let looks = &self.looks;
        let small = |values: &[u8]| values.iter().all(|&value| value <= 100);
        looks.skin < 7
            && looks.hair < 5
            && looks.cut < CUTS
            && looks.face <= 100
            && looks.eyes <= 100
            && looks.eye_color < EYE_COLORS
            && looks.beard < BEARDS
            && looks.clothes < CLOTHES
            && small(&self.beliefs)
            && small(&self.nature)
            && small(&self.skills)
            && self.profession < PROFESSIONS
            && self.degree < DEGREES
            && (1..=3).contains(&self.goals.len())
            && self.goals.iter().all(|&goal| goal < GOALS)
    }
}

impl codec::Encode for Traits {
    fn encode(&self, out: &mut codec::Writer) {
        self.looks.encode(out);
        out.bytes(&self.beliefs);
        out.bytes(&self.nature);
        out.bytes(&self.skills);
        self.profession.encode(out);
        self.degree.encode(out);
        self.goals.encode(out);
    }
}

impl codec::Decode for Traits {
    fn decode(from: &mut codec::Reader<'_>) -> Result<Self, codec::DecodeError> {
        let looks = Looks::decode(from)?;
        let wrong = |_| codec::DecodeError::Short;
        Ok(Self {
            looks,
            beliefs: from.take(BELIEFS)?.try_into().map_err(wrong)?,
            nature: from.take(NATURES)?.try_into().map_err(wrong)?,
            skills: from.take(SKILLS)?.try_into().map_err(wrong)?,
            profession: u8::decode(from)?,
            degree: u8::decode(from)?,
            goals: Vec::decode(from)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn culture() -> Culture {
        let names = vec!["X".to_string()];
        let (female, male, family) = (names.clone(), names.clone(), names);
        Culture {
            name: "test".into(),
            female,
            male,
            family,
            family_first: false,
            skin: vec![0, 0, 1, 0, 0, 3, 0],
            hair: vec![1, 0, 0, 0, 0],
            scarf: 0,
        }
    }

    #[test]
    fn everyone_makes_sense_and_nobody_changes() {
        let mut tones = [0; 7];
        for number in 0..4000 {
            let sex = if number % 2 == 0 { Sex::Female } else { Sex::Male };
            let person = of(Seed::new(3), PersonId(number), sex, &culture());
            assert!(person.is_valid(), "{person:?}");
            assert!(sex == Sex::Male || person.looks.beard == 0);
            assert_eq!(person, of(Seed::new(3), PersonId(number), sex, &culture()));
            tones[usize::from(person.looks.skin)] += 1;
        }
        assert!(
            tones[2] > 850 && tones[5] > 2800 && tones[2] + tones[5] == 4000,
            "the looks follow the culture: {tones:?}"
        );
    }

    #[test]
    fn a_face_that_cannot_be_drawn_is_refused() {
        let mut person = of(Seed::new(1), PersonId(1), Sex::Female, &culture());
        person.looks.cut = CUTS;
        assert!(!person.is_valid());
    }
}
