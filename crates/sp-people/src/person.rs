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
    /// Who the player was before, with the name and the traits somebody chose for them.
    former: Vec<Player>,
    /// Who other people play in the same world, while it is not their turn.
    guests: Vec<Player>,
    /// Who a scenario named.
    cast: Vec<Player>,
    /// The parents of who was born from two people of the record, in the order of the children.
    parents: Vec<(PersonId, [PersonId; 2])>,
    /// Family names that are in no list, because they come from a player.
    surnames: Vec<(PersonId, String)>,
}

codec!(People {
    countries,
    sexes,
    given,
    family,
    births,
    deaths,
    origins,
    player,
    former,
    guests,
    cast,
    parents,
    surnames
});

/// People as version 0.3.0 wrote them, before anybody had parents or could go on as somebody else.
pub struct PeopleBefore {
    countries: Vec<CountryId>,
    sexes: Vec<Sex>,
    given: Vec<u16>,
    family: Vec<u16>,
    births: Vec<Date>,
    deaths: Vec<Option<Date>>,
    origins: Vec<EventId>,
    player: Option<Player>,
}

codec!(PeopleBefore { countries, sexes, given, family, births, deaths, origins, player });

impl From<PeopleBefore> for People {
    fn from(before: PeopleBefore) -> Self {
        Self {
            countries: before.countries,
            sexes: before.sexes,
            given: before.given,
            family: before.family,
            births: before.births,
            deaths: before.deaths,
            origins: before.origins,
            player: before.player,
            ..Self::default()
        }
    }
}

/// Traits come from the parents, theirs from their own, and so on. Farther than this nobody sees a likeness.
const GENERATIONS: u8 = 4;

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
        let player = self.design(geography, new, origin);
        let person = player.person;
        self.player = Some(player);
        person
    }

    /// Somebody of a scenario, with the name it gives. Nobody plays them.
    pub fn cast(&mut self, geography: &Geography, new: NewPlayer, origin: EventId) -> PersonId {
        let player = self.design(geography, new, origin);
        let person = player.person;
        self.cast.push(player);
        person
    }

    fn design(&mut self, geography: &Geography, new: NewPlayer, origin: EventId) -> Player {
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
        Player { person, given, family, home: new.home, traits: new.traits, mortal: new.mortal }
    }

    /// A child of two people of the record, with the family name of the first one.
    pub fn bear(
        &mut self,
        geography: &Geography,
        parents: [PersonId; 2],
        birth: Date,
        origin: EventId,
        random: &mut Random,
    ) -> PersonId {
        let first = parents[0].index();
        let country = self.countries[first];
        let culture = &geography.cultures[usize::from(geography.country(country).culture)];
        let sex = if random.chance(1, 2) { Sex::Female } else { Sex::Male };
        let given = if sex == Sex::Female { &culture.female } else { &culture.male };
        let person = PersonId::from_index(self.births.len());
        if let Some(name) = self.surname(parents[0]) {
            self.surnames.push((person, name.to_owned()));
        }
        self.countries.push(country);
        self.sexes.push(sex);
        self.given.push(random.below(given.len() as u32) as u16);
        self.family.push(self.family[first]);
        self.births.push(birth);
        self.deaths.push(None);
        self.origins.push(origin);
        self.parents.push((person, parents));
        person
    }

    /// Somebody who was already in the record turns out to be of a family: they have its name from now on.
    pub fn take_name(&mut self, person: PersonId, of: PersonId) {
        self.family[person.index()] = self.family[of.index()];
        if let Some(name) = self.surname(of).map(str::to_owned) {
            match self.surnames.binary_search_by_key(&person, |(one, _)| *one) {
                Ok(at) => self.surnames[at].1 = name,
                Err(at) => self.surnames.insert(at, (person, name)),
            }
        }
    }

    pub fn parents(&self, person: PersonId) -> Option<[PersonId; 2]> {
        self.parents.binary_search_by_key(&person, |(child, _)| *child).ok().map(|at| self.parents[at].1)
    }

    fn surname(&self, person: PersonId) -> Option<&str> {
        self.designed(person).map(|player| player.family.as_str()).or_else(|| {
            self.surnames.binary_search_by_key(&person, |(one, _)| *one).ok().map(|at| self.surnames[at].1.as_str())
        })
    }

    /// Somebody the player is, or was.
    fn designed(&self, person: PersonId) -> Option<&Player> {
        self.player
            .iter()
            .chain(&self.guests)
            .chain(&self.former)
            .chain(&self.cast)
            .find(|player| player.person == person)
    }

    pub fn player(&self) -> Option<&Player> {
        self.player.as_ref()
    }

    pub fn player_mut(&mut self) -> Option<&mut Player> {
        self.player.as_mut()
    }

    /// Another player takes the place of this one, who waits among the guests. None is somebody who only watches.
    pub fn sit(&mut self, person: Option<PersonId>) {
        self.guests.extend(self.player.take());
        self.player = person
            .and_then(|person| self.guests.iter().position(|one| one.person == person))
            .map(|at| self.guests.remove(at));
        // The order of who waits says nothing, and two worlds that are the same have to look the same.
        self.guests.sort_by_key(|one| one.person);
    }

    pub fn guests(&self) -> &[Player] {
        &self.guests
    }

    pub fn former(&self) -> &[Player] {
        &self.former
    }

    /// The player goes on as somebody else, who keeps their own name, face and ideas.
    pub fn go_on_as(
        &mut self,
        geography: &Geography,
        seed: Seed,
        person: PersonId,
        home: MunicipalityId,
        mortal: bool,
    ) {
        let traits = self.traits(geography, seed, person);
        let culture = &geography.cultures[usize::from(geography.country(self.countries[person.index()]).culture)];
        let given = if self.sexes[person.index()] == Sex::Female { &culture.female } else { &culture.male };
        let family = self
            .surname(person)
            .map_or_else(|| culture.family[usize::from(self.family[person.index()])].clone(), str::to_owned);
        let given = given[usize::from(self.given[person.index()])].clone();
        self.former.extend(self.player.take());
        self.former.retain(|one| one.person != person);
        self.player = Some(Player { person, given, family, home, traits, mortal });
    }

    /// Who somebody is.
    pub fn traits(&self, geography: &Geography, seed: Seed, person: PersonId) -> Traits {
        self.traits_from(geography, seed, person, GENERATIONS)
    }

    fn traits_from(&self, geography: &Geography, seed: Seed, person: PersonId, left: u8) -> Traits {
        if let Some(player) = self.designed(person) {
            return player.traits.clone();
        }
        let culture = &geography.cultures[usize::from(geography.country(self.countries[person.index()]).culture)];
        let own = traits::of(seed, person, self.sexes[person.index()], culture);
        match self.parents(person).filter(|_| left > 0) {
            Some(parents) => {
                let [first, second] = parents.map(|parent| self.traits_from(geography, seed, parent, left - 1));
                traits::inherit(seed, person, own, &first, &second)
            }
            None => own,
        }
    }

    pub fn birth(&self, person: PersonId) -> Date {
        self.births[person.index()]
    }

    pub fn death(&self, person: PersonId) -> Option<Date> {
        self.deaths[person.index()]
    }

    pub fn name(&self, geography: &Geography, person: PersonId) -> String {
        let at = person.index();
        if let Some(player) = self.designed(person) {
            return format!("{} {}", player.given, player.family);
        }
        let culture = &geography.cultures[usize::from(geography.country(self.countries[at]).culture)];
        let given = if self.sexes[at] == Sex::Female { &culture.female } else { &culture.male };
        let given = &given[usize::from(self.given[at])];
        let family = self.surname(person).unwrap_or(&culture.family[usize::from(self.family[at])]);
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

    /// Ends a life on a day.
    pub fn end(&mut self, person: PersonId, today: Date) {
        self.deaths[person.index()].get_or_insert(today);
    }

    pub fn is_alive(&self, person: PersonId) -> bool {
        self.deaths[person.index()].is_none()
    }

    /// One day in the life of everyone with a name. Returns who died, in the order of their numbers.
    pub fn advance(&mut self, seed: Seed, today: Date) -> Vec<Life> {
        let births = &self.births;
        let spared: Vec<usize> = self
            .player
            .iter()
            .chain(&self.guests)
            .filter(|player| !player.mortal)
            .map(|player| player.person.index())
            .collect();
        let oldest = (risk(110) << 32) / 36_500_000;
        let dead: Vec<Life> = self
            .deaths
            .par_iter_mut()
            .enumerate()
            .with_min_len(4096)
            .filter(|(at, death)| death.is_none() && !spared.contains(at))
            .filter_map(|(at, death)| {
                // The daily risk out of 2^32: a hundred thousand people for 365 days.
                let threshold = |age| (risk(age) << 32) / 36_500_000;
                let drawn = u64::from(Random::new(seed, stream::LIFE, at as u32, today).next_u32());
                // Almost everybody would live today at any age, and then it is not needed to know theirs.
                if drawn >= oldest {
                    return None;
                }
                let age = births[at].years_until(today);
                (drawn < threshold(age)).then(|| {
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
        let player = self.player.iter().chain(&self.guests).chain(&self.former).chain(&self.cast).all(|player| {
            player.person.index() < count
                && player.home.index() < geography.municipalities.names.len()
                && player.traits.is_valid()
                && player.family.chars().count() <= LONGEST_NAME
        });
        // A child comes after the parents, so nobody is their own grandmother.
        let families = self.parents.is_sorted_by_key(|(child, _)| *child)
            && self
                .parents
                .iter()
                .all(|(child, parents)| child.index() < count && parents.iter().all(|parent| parent < child))
            && self.surnames.is_sorted_by_key(|(person, _)| *person)
            && self
                .surnames
                .iter()
                .all(|(person, name)| person.index() < count && name.chars().count() <= LONGEST_NAME);
        player
            && families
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
