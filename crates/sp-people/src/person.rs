//! People with a name. All of them are invented.

use rayon::prelude::*;
use sp_core::codec;
use sp_core::codec::{Decode, DecodeError, Encode, Reader, Writer};
use sp_core::random::stream;
use sp_core::{CountryId, Date, EventId, MunicipalityId, PersonId, Random, Seed};
use sp_geo::Geography;

use crate::traits::{self, Traits};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sex {
    Female,
    Male,
}

/// Deaths in a year of every 100,000 people of each age, every ten years from birth to 110. Between two ages it follows a straight line.
const RISK: [u64; 12] = [80, 80, 100, 130, 250, 550, 1_250, 2_900, 7_500, 20_000, 42_000, 70_000];

/// Everyone with a name who has ever lived in the game, in columns. A person never leaves, so the record can always say who they were.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct People {
    countries: Vec<CountryId>,
    sexes: Vec<Sex>,
    given: Vec<u16>,
    family: Vec<u16>,
    births: Vec<Date>,
    deaths: Vec<Option<Date>>,
    /// The event that brought each person to the record.
    origins: Vec<EventId>,
    player: Option<Player>,
}

codec!(People { countries, sexes, given, family, births, deaths, origins, player });

/// The person somebody plays. They live by the same rules as everyone else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub person: PersonId,
    pub given: String,
    pub family: String,
    pub home: MunicipalityId,
    pub traits: Traits,
    /// Whether time can kill them. The player chooses it when the game begins.
    pub mortal: bool,
}

codec!(Player { person, given, family, home, traits, mortal });

/// What the player decides about their character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewPlayer {
    pub given: String,
    pub family: String,
    pub sex: Sex,
    pub birth: Date,
    pub home: MunicipalityId,
    pub traits: Traits,
    pub mortal: bool,
    /// The office they start with, by its name in the rules. Without one they are somebody without power.
    pub office: Option<String>,
}

/// A name longer than this does not fit any screen.
const LONGEST_NAME: usize = 40;

impl NewPlayer {
    /// Why this character cannot exist, or nothing.
    pub fn fault(&self, geography: &Geography, today: Date) -> Option<&'static str> {
        let name = |text: &str| {
            !text.trim().is_empty() && text.chars().count() <= LONGEST_NAME && !text.chars().any(char::is_control)
        };
        if !name(&self.given) || !name(&self.family) {
            Some("Write a name and a family name with up to 40 letters.")
        } else if !(18..=80).contains(&self.birth.years_until(today)) {
            Some("Your character starts between 18 and 80 years old.")
        } else if self.home.index() >= geography.municipalities.names.len() {
            Some("Choose the city where your character was born.")
        } else if !self.traits.is_valid() {
            Some("There is something wrong with this character.")
        } else {
            None
        }
    }
}

/// What `advance` says about someone who died today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Life {
    pub person: PersonId,
    pub age: i32,
}

impl People {
    pub fn count(&self) -> usize {
        self.births.len()
    }

    pub fn living(&self) -> usize {
        self.deaths.iter().filter(|death| death.is_none()).count()
    }

    /// Invents an adult of a country, between `youngest` and `oldest` years old.
    pub fn invent(
        &mut self,
        geography: &Geography,
        country: CountryId,
        ages: (u32, u32),
        today: Date,
        origin: EventId,
        random: &mut Random,
    ) -> PersonId {
        let culture = &geography.cultures[usize::from(geography.country(country).culture)];
        let sex = if random.chance(1, 3) { Sex::Female } else { Sex::Male };
        let given = if sex == Sex::Female { &culture.female } else { &culture.male };
        let (youngest, oldest) = ages;
        let days = youngest * 365 + random.below((oldest - youngest) * 365);
        self.countries.push(country);
        self.sexes.push(sex);
        self.given.push(random.below(given.len() as u32) as u16);
        self.family.push(random.below(culture.family.len() as u32) as u16);
        self.births.push(today.plus_days(-(days as i32) - (days / 1461) as i32));
        self.deaths.push(None);
        self.origins.push(origin);
        PersonId::from_index(self.births.len() - 1)
    }

    /// Brings the player to the world.
    pub fn play(&mut self, geography: &Geography, new: NewPlayer, origin: EventId) -> PersonId {
        let country = geography.country_of(new.home);
        self.countries.push(country);
        self.sexes.push(new.sex);
        self.given.push(0);
        self.family.push(0);
        self.births.push(new.birth);
        self.deaths.push(None);
        self.origins.push(origin);
        let person = PersonId::from_index(self.births.len() - 1);
        let (given, family) = (new.given.trim().to_string(), new.family.trim().to_string());
        self.player = Some(Player { person, given, family, home: new.home, traits: new.traits, mortal: new.mortal });
        person
    }

    pub fn player(&self) -> Option<&Player> {
        self.player.as_ref()
    }

    /// Who somebody is.
    pub fn traits(&self, geography: &Geography, seed: Seed, person: PersonId) -> Traits {
        if let Some(player) = self.player.as_ref().filter(|player| player.person == person) {
            return player.traits.clone();
        }
        let culture = &geography.cultures[usize::from(geography.country(self.countries[person.index()]).culture)];
        traits::of(seed, person, self.sexes[person.index()], culture)
    }

    pub fn birth(&self, person: PersonId) -> Date {
        self.births[person.index()]
    }

    pub fn death(&self, person: PersonId) -> Option<Date> {
        self.deaths[person.index()]
    }

    pub fn name(&self, geography: &Geography, person: PersonId) -> String {
        let at = person.index();
        if let Some(player) = self.player.as_ref().filter(|player| player.person == person) {
            return format!("{} {}", player.given, player.family);
        }
        let culture = &geography.cultures[usize::from(geography.country(self.countries[at]).culture)];
        let given = if self.sexes[at] == Sex::Female { &culture.female } else { &culture.male };
        let (given, family) = (&given[usize::from(self.given[at])], &culture.family[usize::from(self.family[at])]);
        if culture.family_first { format!("{family} {given}") } else { format!("{given} {family}") }
    }

    /// The positions of the name in the lists of the culture, to search among everybody. The player has a name of their own.
    pub fn name_parts(&self, person: PersonId) -> (u16, u16) {
        (self.given[person.index()], self.family[person.index()])
    }

    pub fn sex(&self, person: PersonId) -> Sex {
        self.sexes[person.index()]
    }

    pub fn country(&self, person: PersonId) -> CountryId {
        self.countries[person.index()]
    }

    pub fn origin(&self, person: PersonId) -> EventId {
        self.origins[person.index()]
    }

    pub fn age(&self, person: PersonId, today: Date) -> i32 {
        self.births[person.index()].years_until(self.deaths[person.index()].unwrap_or(today))
    }

    pub fn is_alive(&self, person: PersonId) -> bool {
        self.deaths[person.index()].is_none()
    }

    /// One day in the life of everyone with a name. Returns who died, in the order of their numbers.
    pub fn advance(&mut self, seed: Seed, today: Date) -> Vec<Life> {
        let births = &self.births;
        let spared = self.player.as_ref().filter(|player| !player.mortal).map(|player| player.person.index());
        let dead: Vec<Life> = self
            .deaths
            .par_iter_mut()
            .enumerate()
            .with_min_len(4096)
            .filter(|(at, death)| death.is_none() && Some(*at) != spared)
            .filter_map(|(at, death)| {
                let age = births[at].years_until(today);
                // The daily risk out of 2^32: a hundred thousand people for 365 days.
                let threshold = (risk(age) << 32) / 36_500_000;
                let dies = u64::from(Random::new(seed, stream::LIFE, at as u32, today).next_u32()) < threshold;
                dies.then(|| {
                    *death = Some(today);
                    Life { person: PersonId::from_index(at), age }
                })
            })
            .collect();
        dead
    }

    /// Every column has the same length, every number points to something that exists, and nobody comes from the future.
    pub fn fits(&self, geography: &Geography, today: Date, next: EventId) -> bool {
        let count = self.count();
        let lengths = [
            self.countries.len(),
            self.sexes.len(),
            self.given.len(),
            self.family.len(),
            self.deaths.len(),
            self.origins.len(),
        ];
        let player = self.player.as_ref().is_none_or(|player| {
            player.person.index() < count
                && player.home.index() < geography.municipalities.names.len()
                && player.traits.is_valid()
        });
        player
            && lengths.iter().all(|&length| length == count)
            && self.origins.iter().all(|&event| event < next)
            && self.births.iter().all(|birth| (today.days() - 366 * 1000..=today.days()).contains(&birth.days()))
            && self
                .deaths
                .iter()
                .zip(&self.births)
                .all(|(death, birth)| death.is_none_or(|day| (*birth..=today).contains(&day)))
            && (0..count).all(|at| {
                self.countries[at].index() < geography.countries.len() && {
                    let culture = &geography.cultures[usize::from(geography.country(self.countries[at]).culture)];
                    let given = if self.sexes[at] == Sex::Female { &culture.female } else { &culture.male };
                    usize::from(self.given[at]) < given.len() && usize::from(self.family[at]) < culture.family.len()
                }
            })
    }
}

/// Deaths in a year of every 100,000 people of an age.
fn risk(age: i32) -> u64 {
    let age = age.clamp(0, 110) as usize;
    let (from, years) = (RISK[age / 10], (age % 10) as u64);
    let to = RISK.get(age / 10 + 1).copied().unwrap_or(from);
    from + (to - from) * years / 10
}

impl Encode for Sex {
    fn encode(&self, out: &mut Writer) {
        (*self == Self::Male).encode(out);
    }
}

impl Decode for Sex {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(if bool::decode(from)? { Self::Male } else { Self::Female })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_risk_of_dying_only_grows_after_childhood() {
        assert!((10..110).all(|age| risk(age) <= risk(age + 1)));
        assert_eq!((risk(55), risk(110), risk(-3)), (900, 70_000, 80));
    }
}
