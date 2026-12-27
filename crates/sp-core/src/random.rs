//! Randomness without memory. A generator is made from the seed, the system, the entity and the day, so nobody's luck depends on what
//! others drew or on which thread worked first (SIM-13).

use std::fmt;
use std::str::FromStr;

use crate::codec::{Decode, DecodeError, Encode, Reader, Writer};
use crate::date::Date;

/// What makes one world different from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seed {
    number: u64,
    /// Another luck from a day on, for the copies that test an idea. Who everybody is comes from fixed days, so it stays the same.
    luck: u64,
    from: i32,
}

impl Seed {
    pub const fn new(number: u64) -> Self {
        Self { number, luck: 0, from: i32::MAX }
    }

    pub const fn number(self) -> u64 {
        self.number
    }

    /// The same world, that lives other luck after a day. A game that is played never does this.
    pub fn with_luck(self, luck: u64, from: Date) -> Self {
        Self { luck, from: from.days(), ..self }
    }
}

impl fmt::Display for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016X}", self.number)
    }
}

/// A seed can be the 16 digits the game shows or any words the player likes.
impl FromStr for Seed {
    type Err = std::convert::Infallible;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        if text.len() == 16
            && let Ok(number) = u64::from_str_radix(text, 16)
        {
            return Ok(Self::new(number));
        }
        // FNV-1a over the bytes, then mixed so that similar words give unrelated worlds.
        let hash = text
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325, |hash: u64, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3));
        Ok(Self::new(mix(hash)))
    }
}

impl Encode for Seed {
    fn encode(&self, out: &mut Writer) {
        self.number.encode(out);
    }
}

impl Decode for Seed {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        u64::decode(from).map(Self::new)
    }
}

const STEP: u64 = 0x9e37_79b9_7f4a_7c15;

/// The finishing step of SplitMix64 (Steele, Lea and Flood, 2014).
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The number of each system that needs chance. Two systems with the same number would draw the same luck.
pub mod stream {
    pub const POPULATION: u32 = 1;
    pub const LIFE: u32 = 2;
    pub const ELECTIONS: u32 = 3;
    pub const SUCCESSION: u32 = 4;
    pub const BEGINNING: u32 = 5;
    pub const TRAITS: u32 = 6;
    pub const ECONOMY: u32 = 7;
    pub const COMPANIES: u32 = 8;
    pub const MIGRATION: u32 = 9;
    pub const SOCIETY: u32 = 10;
    pub const NATURE: u32 = 11;
    pub const BUDGET: u32 = 12;
    pub const MONEY: u32 = 13;
    pub const PARTIES: u32 = 14;
    pub const VOTES: u32 = 15;
    pub const CABINET: u32 = 16;
    pub const WORKS: u32 = 17;
    pub const LAWS: u32 = 18;
    pub const VOTERS: u32 = 19;
    pub const RACES: u32 = 20;
    pub const POLLS: u32 = 21;
    pub const CAREER: u32 = 22;
    pub const MOVEMENTS: u32 = 23;
    pub const DIPLOMACY: u32 = 24;
    pub const DISPUTES: u32 = 25;
    pub const CONFLICTS: u32 = 26;
    pub const ORGANIZATIONS: u32 = 27;
    pub const ENERGY: u32 = 28;
    pub const FORCES: u32 = 29;
    pub const LIVES: u32 = 30;
    pub const WORK: u32 = 31;
    pub const SANDBOX: u32 = 32;
    pub const ACTS: u32 = 33;
    pub const CASES: u32 = 34;
    pub const COURTS: u32 = 35;
    pub const PRESS: u32 = 36;
    pub const NETWORK: u32 = 37;
    pub const LOBBY: u32 = 38;
    pub const SPIES: u32 = 39;
    pub const SCIENCE: u32 = 40;
    pub const DISASTERS: u32 = 41;
    pub const OUTBREAKS: u32 = 42;
    pub const MARKETS: u32 = 43;
    pub const FIRMS: u32 = 44;
    pub const ADVICE: u32 = 45;
    pub const CULTURE: u32 = 46;
    pub const STORY: u32 = 47;
    pub const SUPPLY: u32 = 48;
    pub const AGES: u32 = 49;
    pub const REGIMES: u32 = 50;
    pub const WAR: u32 = 51;
    pub const PLANET: u32 = 52;
}

/// SplitMix64: small, fast, good enough for a game, and the same on every processor.
#[derive(Clone, Debug)]
pub struct Random(u64);

impl Random {
    /// `system` is a number of its own for each system. `entity` is the identifier of who is deciding.
    pub fn new(seed: Seed, system: u32, entity: u32, day: Date) -> Self {
        let who = (u64::from(system) << 32) | u64::from(entity);
        let who = if day.days() > seed.from { who ^ mix(seed.luck) } else { who };
        let day = u64::from(day.days().cast_unsigned());
        Self(mix(mix(mix(seed.number.wrapping_add(STEP)) ^ who).wrapping_add(STEP) ^ day))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(STEP);
        mix(self.0)
    }

    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// A number from zero to `limit - 1`, all equally likely (Lemire, 2019). With a limit of zero, zero.
    pub fn below(&mut self, limit: u32) -> u32 {
        let mut product = u64::from(self.next_u32()) * u64::from(limit);
        if (product as u32) < limit {
            let floor = limit.wrapping_neg() % limit;
            while (product as u32) < floor {
                product = u64::from(self.next_u32()) * u64::from(limit);
            }
        }
        (product >> 32) as u32
    }

    /// True `part` times in every `whole`.
    pub fn chance(&mut self, part: u32, whole: u32) -> bool {
        self.below(whole) < part
    }

    /// Turns "2.3 people" into 2 or 3, so that on average nothing is lost.
    pub fn round(&mut self, (whole, fraction): (u64, u32)) -> u64 {
        whole + u64::from(self.next_u32() < fraction)
    }

    pub fn pick<'a, T>(&mut self, options: &'a [T]) -> Option<&'a T> {
        options.get(self.below(u32::try_from(options.len()).unwrap_or(u32::MAX)) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(n: i32) -> Date {
        Date::from_days(n)
    }

    /// If these change, every saved game becomes another world.
    #[test]
    fn the_numbers_are_the_same_forever() {
        let mut random = Random::new(Seed::new(42), 7, 1234, day(20_000));
        assert_eq!([random.next_u64(), random.next_u64(), random.next_u64()], EXPECTED);
        assert_eq!("PLENARIO-2026".parse::<Seed>().unwrap().to_string(), WORDS);
        assert_eq!(WORDS.parse::<Seed>().unwrap().to_string(), WORDS);
    }
    const EXPECTED: [u64; 3] = [0xdaa5_5395_f05c_1e02, 0xf2ea_5dd6_d483_25d1, 0xcfb3_3737_08d8_dab7];
    const WORDS: &str = "BBCBD076AF09D1B7";

    #[test]
    fn another_luck_begins_on_its_day() {
        let (seed, turn) = (Seed::new(9), day(100));
        let other = seed.with_luck(3, turn);
        let draw = |seed, d| Random::new(seed, 5, 1, day(d)).next_u64();
        assert_eq!((draw(seed, 0), draw(seed, 100)), (draw(other, 0), draw(other, 100)));
        assert_ne!(draw(seed, 101), draw(other, 101));
        assert_ne!(draw(seed.with_luck(4, turn), 101), draw(other, 101));
    }

    #[test]
    fn neighbours_have_nothing_in_common() {
        let first = |seed, system, entity, d| Random::new(Seed::new(seed), system, entity, day(d)).next_u64();
        let mut all: Vec<u64> = Vec::new();
        for i in 0..200 {
            all.extend([
                first(i, 1, 1, 1),
                first(1, i as u32 + 2, 1, 1),
                first(1, 1, i as u32 + 2, 1),
                first(1, 1, 1, i as i32 + 2),
            ]);
        }
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 800, "two different askers got the same number");
    }

    #[test]
    fn a_limited_number_is_fair() {
        let mut random = Random::new(Seed::new(1), 0, 0, day(0));
        let mut seen = [0u32; 6];
        for _ in 0..60_000 {
            seen[random.below(6) as usize] += 1;
        }
        assert!(seen.iter().all(|&n| (9_500..10_500).contains(&n)), "{seen:?}");
        assert_eq!(random.below(0), 0);
        assert_eq!(random.below(1), 0);
        assert!(random.pick::<u8>(&[]).is_none());
    }

    #[test]
    fn rounding_loses_nothing_on_average() {
        let mut random = Random::new(Seed::new(1), 0, 0, day(0));
        let quarter = 1 << 30;
        let total: u64 = (0..40_000).map(|_| random.round((2, quarter))).sum();
        assert!((89_500..90_500).contains(&total), "{total} is far from 90000");
    }
}
