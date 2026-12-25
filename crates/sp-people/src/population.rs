//! Everybody, in 60 groups in each municipality: five ages, three incomes, finished school or not, with work or not.

use rayon::prelude::*;
use sp_core::codec;
use sp_core::random::stream;
use sp_core::{CountryId, Date, MunicipalityId, Random, Rate, Seed, apportion};
use sp_geo::{Field, Geography, Vital};

/// 0 to 14, 15 to 24, 25 to 44, 45 to 64, 65 or more.
pub const AGES: usize = 5;
const INCOMES: usize = 3;
pub const GROUPS: usize = AGES * INCOMES * 2 * 2;
/// How many years a person stays in each age, except the last.
const WIDTHS: [u64; AGES - 1] = [15, 10, 20, 20];

/// The position of a group: age, income from the lowest, finished school, has work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    pub age: usize,
    pub income: usize,
    pub schooled: bool,
    pub working: bool,
}

impl Group {
    pub const fn index(self) -> usize {
        self.age * INCOMES * 4 + self.income * 4 + self.schooled as usize * 2 + self.working as usize
    }

    pub const fn at(index: usize) -> Self {
        Self {
            age: index / (INCOMES * 4),
            income: index / 4 % INCOMES,
            schooled: index / 2 % 2 == 1,
            working: index % 2 == 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Population {
    /// 60 counts for each municipality, one after the other.
    groups: Vec<u32>,
    /// Of each country, since the first day.
    births: Vec<u64>,
    deaths: Vec<u64>,
}

codec!(Population { groups, births, deaths });

impl Population {
    pub fn new(geography: &Geography) -> Self {
        let mut groups = vec![0; geography.municipalities.names.len() * GROUPS];
        let people = geography.facts.column(Field::Population);
        let development = geography.facts.column(Field::Development);
        by_country(geography, &mut groups).into_par_iter().for_each(|(country, towns)| {
            let vital = &geography.country(country).vital;
            let first = geography.municipalities_of(country).start;
            for (offset, town) in towns.as_chunks_mut::<GROUPS>().0.iter_mut().enumerate() {
                let shares = shares(vital, development[first + offset]);
                for (group, count) in town.iter_mut().zip(apportion(people[first + offset] as u64, &shares)) {
                    *group = count as u32;
                }
            }
        });
        let countries = geography.countries.len();
        Self { groups, births: vec![0; countries], deaths: vec![0; countries] }
    }

    /// One day of births and deaths, and on 1 January everybody who had a birthday that changes their group. Countries do not wait for each other.
    pub fn advance(&mut self, geography: &Geography, seed: Seed, day: Date) {
        let new_year = matches!(day.parts(), (_, 1, 1));
        let countries = by_country(geography, &mut self.groups);
        let changes: Vec<(u64, u64)> = countries
            .into_par_iter()
            .map(|(country, towns)| {
                let vital = &geography.country(country).vital;
                let first = geography.municipalities_of(country).start;
                let mut total = (0, 0);
                for (offset, town) in towns.as_chunks_mut::<GROUPS>().0.iter_mut().enumerate() {
                    let mut random = Random::new(seed, stream::POPULATION, (first + offset) as u32, day);
                    if new_year {
                        grow_older(town, vital, &mut random);
                    }
                    let (births, deaths) = live(town, vital, &mut random);
                    total = (total.0 + births, total.1 + deaths);
                }
                total
            })
            .collect();
        for (country, (births, deaths)) in changes.into_iter().enumerate() {
            self.births[country] += births;
            self.deaths[country] += deaths;
        }
    }

    pub fn groups_of(&self, town: MunicipalityId) -> &[u32] {
        &self.groups[town.index() * GROUPS..][..GROUPS]
    }

    /// The groups of several municipalities, 60 for each one.
    pub fn groups_in(&self, towns: std::ops::Range<usize>) -> &[u32] {
        &self.groups[towns.start * GROUPS..towns.end * GROUPS]
    }

    pub fn of(&self, town: MunicipalityId) -> u64 {
        self.groups_of(town).iter().map(|&count| u64::from(count)).sum()
    }

    pub fn of_towns(&self, towns: std::ops::Range<usize>) -> u64 {
        self.groups_in(towns).iter().map(|&count| u64::from(count)).sum()
    }

    /// Born and dead in a country since the first day.
    pub fn changes(&self, country: CountryId) -> (u64, u64) {
        (self.births[country.index()], self.deaths[country.index()])
    }

    pub fn fits(&self, geography: &Geography) -> bool {
        let countries = geography.countries.len();
        self.groups.len() == geography.municipalities.names.len() * GROUPS
            && self.births.len() == countries
            && self.deaths.len() == countries
    }
}

/// The groups of each country, to work on several at the same time.
fn by_country<'a>(geography: &Geography, mut rest: &'a mut [u32]) -> Vec<(CountryId, &'a mut [u32])> {
    let mut parts = Vec::with_capacity(geography.countries.len());
    for country in geography.country_ids() {
        let (own, others) = rest.split_at_mut(geography.municipalities_of(country).len() * GROUPS);
        parts.push((country, own));
        rest = others;
    }
    parts
}

/// The weight of each group on the first day.
fn shares(vital: &Vital, development: i64) -> [u64; GROUPS] {
    let development = development.clamp(0, 1000) as u64;
    // From 85% with a low income where nothing is developed to 25% where everything is.
    let low = 850 - development * 6 / 10;
    let high = 30 + development * 12 / 100;
    let incomes = [low, 1000 - low - high, high];
    std::array::from_fn(|index| {
        let group = Group::at(index);
        let schooled = if group.age == 0 { 0 } else { u64::from(vital.schooled) };
        let working = if group.age == 0 || group.age == AGES - 1 { 0 } else { u64::from(vital.working) };
        let part = |has: bool, share: u64| if has { share } else { 1000 - share };
        u64::from(vital.ages[group.age])
            * incomes[group.income]
            * part(group.schooled, schooled)
            * part(group.working, working)
    })
}

/// Children are born with the income of their parents. Returns births and deaths.
fn live(town: &mut [u32], vital: &Vital, random: &mut Random) -> (u64, u64) {
    let mut births = [0; INCOMES];
    let parents = town[Group { age: 1, income: 0, schooled: false, working: false }.index()..][..2 * INCOMES * 4]
        .as_chunks::<{ INCOMES * 4 }>()
        .0;
    for age in parents {
        for (income, groups) in age.as_chunks::<4>().0.iter().enumerate() {
            births[income] += groups.iter().map(|&count| u64::from(count)).sum::<u64>();
        }
    }
    let mut deaths = 0;
    for (age, &rate) in town.as_chunks_mut::<{ INCOMES * 4 }>().0.iter_mut().zip(&vital.deaths) {
        for count in age.iter_mut().filter(|count| **count > 0) {
            let dead = random.round(rate.split(u64::from(*count))).min(u64::from(*count));
            *count -= dead as u32;
            deaths += dead;
        }
    }
    let mut born = 0;
    for (income, parents) in births.into_iter().enumerate().filter(|(_, parents)| *parents > 0) {
        let children = random.round(vital.births.split(parents));
        let group = &mut town[Group { age: 0, income, schooled: false, working: false }.index()];
        *group = group.saturating_add(children as u32);
        born += children;
    }
    (born, deaths)
}

/// A year passes: a part of each age moves to the next. Children finish school or not and find work or not; the old retire.
fn grow_older(town: &mut [u32], vital: &Vital, random: &mut Random) {
    for age in (0..AGES - 1).rev() {
        for index in (0..INCOMES * 4).map(|inside| age * INCOMES * 4 + inside) {
            let count = u64::from(town[index]);
            if count == 0 {
                continue;
            }
            let leaving = random.round(Rate::of(1, WIDTHS[age]).split(count)).min(count);
            town[index] -= leaving as u32;
            let group = Group::at(index);
            let mut arrive = |schooled, working, count: u64| {
                town[Group { age: age + 1, income: group.income, schooled, working }.index()] += count as u32;
            };
            if age == 0 {
                let schooled = random.round(Rate::of(u64::from(vital.schooled), 1000).split(leaving)).min(leaving);
                for (schooled, count) in [(true, schooled), (false, leaving - schooled)] {
                    let working = random.round(Rate::of(u64::from(vital.working), 1000).split(count)).min(count);
                    arrive(schooled, true, working);
                    arrive(schooled, false, count - working);
                }
            } else {
                arrive(group.schooled, group.working && age + 1 < AGES - 1, leaving);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_and_its_position_are_the_same_thing() {
        assert!((0..GROUPS).all(|index| Group::at(index).index() == index));
        assert_eq!(GROUPS, 60);
    }

    fn vital() -> Vital {
        let year = |part| Rate(Rate::of(part, 1000).0 / 365);
        Vital {
            births: year(35),
            deaths: [1, 1, 2, 8, 60].map(year).to_vec(),
            ages: vec![20_000, 15_000, 30_000, 25_000, 10_000],
            schooled: 600,
            working: 700,
        }
    }

    #[test]
    fn nobody_appears_or_vanishes_without_being_born_or_dying() {
        let mut town: Vec<u32> =
            apportion(80_000, &shares(&vital(), 700)).into_iter().map(|count| count as u32).collect();
        let total = |town: &[u32]| town.iter().map(|&count| u64::from(count)).sum::<u64>();
        let mut expected = total(&town);
        assert_eq!(expected, 80_000);
        let start = Date::new(2026, 1, 1).unwrap();
        for day in 0..3650 {
            let mut random = Random::new(Seed(7), stream::POPULATION, 0, start.plus_days(day));
            if day % 365 == 0 {
                grow_older(&mut town, &vital(), &mut random);
            }
            let (births, deaths) = live(&mut town, &vital(), &mut random);
            expected = expected + births - deaths;
        }
        assert_eq!(total(&town), expected);
        // 45% of the people are of an age to have children: about 1,260 births and 740 deaths a year.
        assert!((83_000..88_000).contains(&expected), "{expected} people after ten years");
    }

    #[test]
    fn children_do_not_work_and_the_old_have_retired() {
        let shares = shares(&vital(), 500);
        for (index, &share) in shares.iter().enumerate() {
            let group = Group::at(index);
            let outside = group.age == 0 || group.age == AGES - 1;
            assert_eq!(share == 0, (outside && group.working) || (group.age == 0 && group.schooled), "{group:?}");
        }
    }
}
