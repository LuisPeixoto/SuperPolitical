//! Everybody, in 60 groups in each municipality: five ages, three incomes, finished school or not, with work or not.

use rayon::prelude::*;
use sp_core::codec;
use sp_core::random::stream;
use sp_core::{CountryId, Date, MunicipalityId, Random, Rate, Seed, apportion};
use sp_geo::{Field, Geography, Vital};

/// 0 to 14, 15 to 24, 25 to 44, 45 to 64, 65 or more.
pub const AGES: usize = 5;
pub const INCOMES: usize = 3;
pub const GROUPS: usize = AGES * INCOMES * 2 * 2;
/// How many years a person stays in each age, except the last.
const WIDTHS: [u64; AGES - 1] = [15, 10, 20, 20];
/// Each town counts its births and deaths once every this many days, and each day it is the turn of other towns. On average it is the same as
/// counting every day, and it costs a fifth.
const TURN: usize = 5;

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
    /// Who came from other countries and who went to them, since the first day.
    arrived: Vec<u64>,
    left: Vec<u64>,
}

codec!(Population { groups, births, deaths, arrived, left });

/// How life in each municipality changes what happens to people, in thousandths of what is usual in the country.
#[derive(Clone, Copy, Debug)]
pub struct Local<'a> {
    pub births: &'a [u16],
    pub deaths: &'a [u16],
    /// Children who finish school.
    pub school: &'a [u16],
    /// From 0 to 1000. It moves families from one income to another.
    pub development: &'a [u16],
}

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
        let none = vec![0; geography.countries.len()];
        Self { groups, births: none.clone(), deaths: none.clone(), arrived: none.clone(), left: none }
    }

    /// Births and deaths in the towns whose turn it is, and on 1 January everybody who had a birthday that changes their group. Countries do not
    /// wait for each other.
    pub fn advance(&mut self, geography: &Geography, seed: Seed, day: Date, life: &Local<'_>) {
        let new_year = matches!(day.parts(), (_, 1, 1));
        let turn = day.days().rem_euclid(TURN as i32) as usize;
        let countries = by_country(geography, &mut self.groups);
        let changes: Vec<(u64, u64)> = countries
            .into_par_iter()
            .map(|(country, towns)| {
                let vital = &geography.country(country).vital;
                let first = geography.municipalities_of(country).start;
                let mut total = (0, 0);
                for (offset, town) in towns.as_chunks_mut::<GROUPS>().0.iter_mut().enumerate() {
                    let at = first + offset;
                    if at % TURN != turn && !new_year {
                        continue;
                    }
                    let mut random = Random::new(seed, stream::POPULATION, at as u32, day);
                    if new_year {
                        grow_older(town, vital, life.school[at], &mut random);
                        climb(town, i64::from(life.development[at]));
                    }
                    if at % TURN != turn {
                        continue;
                    }
                    let (births, deaths) = live(town, vital, (life.births[at], life.deaths[at]), &mut random);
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

    /// The population of a version in which nobody moved.
    pub fn from_before(groups: Vec<u32>, births: Vec<u64>, deaths: Vec<u64>) -> Self {
        let none = vec![0; births.len()];
        Self { groups, births, deaths, arrived: none.clone(), left: none }
    }

    /// Came from other countries and went to them since the first day.
    pub fn moves(&self, country: CountryId) -> (u64, u64) {
        (self.arrived[country.index()], self.left[country.index()])
    }

    pub fn fits(&self, geography: &Geography) -> bool {
        let countries = geography.countries.len();
        self.groups.len() == geography.municipalities.names.len() * GROUPS
            && [&self.births, &self.deaths, &self.arrived, &self.left].iter().all(|column| column.len() == countries)
    }
}

impl Population {
    /// Companies hire and fire until each country has this many people at work. `pull` says where the jobs are, in thousandths.
    pub fn employ(&mut self, geography: &Geography, jobs: &[i64], pull: &[u16]) {
        by_country(geography, &mut self.groups).into_par_iter().for_each(|(country, towns)| {
            let first = geography.municipalities_of(country).start;
            let towns = towns.as_chunks_mut::<GROUPS>().0;
            let adults: Vec<u64> = towns.iter().map(|town| adults(town)).collect();
            let weights: Vec<u64> =
                adults.iter().enumerate().map(|(at, &adults)| adults * u64::from(pull[first + at])).collect();
            let wanted = apportion(jobs[country.index()].max(0) as u64, &weights);
            for ((town, adults), wanted) in towns.iter_mut().zip(adults).zip(wanted) {
                // Somebody always studies, takes care of others or cannot work.
                hire(town, wanted.min(adults * 96 / 100));
            }
        });
    }

    /// People at work in each country.
    pub fn at_work(&self, towns: std::ops::Range<usize>) -> u64 {
        self.groups_in(towns).as_chunks::<GROUPS>().0.iter().map(|town| at_work(town)).sum()
    }

    /// People leave some municipalities and arrive in others. Nobody is lost on the way: who leaves takes their age, school and income along.
    /// People who die at once in some towns, by a war or a disaster. Returns how many there were to lose.
    pub fn lose(&mut self, country: CountryId, towns: std::ops::Range<usize>, count: u64) -> u64 {
        let people = self.of_towns(towns.clone());
        if people == 0 {
            return 0;
        }
        let mut lost = 0;
        for town in self.groups[towns.start * GROUPS..towns.end * GROUPS].iter_mut() {
            // Nobody is spared by age, and no group is emptied.
            let gone = (u128::from(*town) * u128::from(count.min(people / 4)) / u128::from(people)) as u32;
            *town -= gone;
            lost += u64::from(gone);
        }
        self.deaths[country.index()] += lost;
        lost
    }

    pub fn migrate(&mut self, geography: &Geography, plan: &Moves) {
        // Everybody who leaves a country meets in one crowd, and the ones who arrive come out of it.
        let mut parts = by_country(geography, &mut self.groups);
        let crowds: Vec<[u64; GROUPS]> = parts
            .par_iter_mut()
            .map(|(country, towns)| {
                let first = geography.municipalities_of(*country).start;
                let mut crowd = [0; GROUPS];
                for (at, town) in towns.as_chunks_mut::<GROUPS>().0.iter_mut().enumerate() {
                    leave(town, u64::from(plan.leaving[first + at]), &mut crowd);
                }
                crowd
            })
            .collect();
        let mut world = [0; GROUPS];
        let mut home: Vec<[u64; GROUPS]> = crowds
            .into_iter()
            .enumerate()
            .map(|(country, mut crowd)| {
                let gone = take(&mut crowd, plan.emigrants[country]);
                self.left[country] += gone.iter().sum::<u64>();
                world.iter_mut().zip(gone).for_each(|(world, gone)| *world += gone);
                crowd
            })
            .collect();
        for (country, own) in home.iter_mut().enumerate() {
            let came = take(&mut world, plan.immigrants[country]);
            self.arrived[country] += came.iter().sum::<u64>();
            own.iter_mut().zip(came).for_each(|(own, came)| *own += came);
        }
        parts.into_par_iter().zip(home).for_each(|((country, towns), mut crowd)| {
            let first = geography.municipalities_of(country).start;
            let towns = towns.as_chunks_mut::<GROUPS>().0;
            let last = towns.len().saturating_sub(1);
            for (at, town) in towns.iter_mut().enumerate() {
                let all: u64 = crowd.iter().sum();
                let count = if at == last { all } else { u64::from(plan.arriving[first + at]).min(all) };
                let came = take(&mut crowd, count);
                town.iter_mut().zip(came).for_each(|(own, came)| *own += came as u32);
            }
        });
    }
}

/// Who moves in a month. The sums of each country are right: who leaves the towns goes to another country or arrives in a town.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moves {
    pub leaving: Vec<u32>,
    pub arriving: Vec<u32>,
    pub emigrants: Vec<u64>,
    pub immigrants: Vec<u64>,
}

fn adults(town: &[u32]) -> u64 {
    town[INCOMES * 4..(AGES - 1) * INCOMES * 4].iter().map(|&count| u64::from(count)).sum()
}

fn at_work(town: &[u32]) -> u64 {
    town.iter().skip(1).step_by(2).map(|&count| u64::from(count)).sum()
}

/// Moves people of 15 to 64 between having work and not having it, until this many have. Who finished school finds work first and loses it last.
fn hire(town: &mut [u32], wanted: u64) {
    let now = at_work(town);
    let (from, mut left) = if wanted > now { (0, wanted - now) } else { (1, now - wanted) };
    let to = 1 - from;
    let groups = INCOMES * 4..(AGES - 1) * INCOMES * 4;
    let weigh = |at: usize, count: u32| {
        let first = Group::at(at).schooled == (from == 0);
        u64::from(count) * if first { 3 } else { 2 }
    };
    // Twice, because a group can have fewer people than its part.
    for _ in 0..3 {
        let mut whole: u64 = groups.clone().filter(|at| at % 2 == from).map(|at| weigh(at, town[at])).sum();
        for at in groups.clone().filter(|at| at % 2 == from) {
            if left == 0 || whole == 0 {
                break;
            }
            let own = weigh(at, town[at]);
            let moved = (u128::from(own) * u128::from(left) / u128::from(whole)) as u64;
            let moved = moved.min(u64::from(town[at]));
            (whole, left) = (whole - own, left - moved);
            town[at] -= moved as u32;
            town[at - from + to] += moved as u32;
        }
    }
}

/// Young adults move three times more than the rest, and old people almost never.
const RESTLESS: [u64; AGES] = [3, 8, 6, 2, 1];

/// Takes people out of a municipality and puts them in the crowd.
fn leave(town: &mut [u32], count: u64, crowd: &mut [u64; GROUPS]) {
    let weigh = |at: usize, count: u32| u64::from(count) * RESTLESS[Group::at(at).age];
    let mut left = count;
    for _ in 0..3 {
        let mut whole: u64 = town.iter().enumerate().map(|(at, &count)| weigh(at, count)).sum();
        for at in 0..GROUPS {
            if left == 0 || whole == 0 {
                break;
            }
            let own = weigh(at, town[at]);
            let moved = ((u128::from(own) * u128::from(left)).div_ceil(u128::from(whole)) as u64)
                .min(u64::from(town[at]))
                .min(left);
            (whole, left) = (whole - own, left - moved);
            town[at] -= moved as u32;
            crowd[at] += moved;
        }
    }
}

/// Takes this many people out of a crowd, in the proportion it has. A crowd with fewer gives them all.
fn take(crowd: &mut [u64; GROUPS], count: u64) -> [u64; GROUPS] {
    let mut whole: u64 = crowd.iter().sum();
    let mut left = count.min(whole);
    let mut taken = [0; GROUPS];
    for (own, taken) in crowd.iter_mut().zip(&mut taken) {
        if whole == 0 {
            break;
        }
        *taken = (u128::from(*own) * u128::from(left) / u128::from(whole)) as u64;
        // The last ones make up for what was cut before.
        (whole, left) = (whole - *own, left - *taken);
        *own -= *taken;
    }
    taken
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

/// How many in a thousand have a low, a middle and a high income: from 85% with a low one where nothing is developed to 25% where everything is.
pub fn incomes(development: i64) -> [u64; INCOMES] {
    let development = development.clamp(0, 1000) as u64;
    let low = 850 - development * 6 / 10;
    let high = 30 + development * 12 / 100;
    [low, 1000 - low - high, high]
}

/// A year in which life got better takes some families from a low income to a middle one, and from there to a high one. A bad year brings
/// them back.
fn climb(town: &mut [u32], development: i64) {
    let people: u64 = town.iter().map(|&count| u64::from(count)).sum();
    if people == 0 {
        return;
    }
    let goal = incomes(development);
    for (lower, share) in [(0, goal[0]), (1, goal[0] + goal[1])] {
        // Who is at this income or below it, against who should be. An eighth of the way each year.
        let below: u64 =
            town.iter().enumerate().filter(|(at, _)| Group::at(*at).income <= lower).map(|(_, &c)| u64::from(c)).sum();
        let wanted = people * share / 1000;
        let (from, to, count) = if below > wanted {
            (lower, lower + 1, (below - wanted) / 8)
        } else {
            (lower + 1, lower, (wanted - below) / 8)
        };
        let mut whole: u64 =
            town.iter().enumerate().filter(|(at, _)| Group::at(*at).income == from).map(|(_, &c)| u64::from(c)).sum();
        let mut left = count.min(whole);
        for at in 0..GROUPS {
            let group = Group::at(at);
            if group.income != from || whole == 0 {
                continue;
            }
            let own = u64::from(town[at]);
            let moved = own * left / whole;
            (whole, left) = (whole - own, left - moved);
            town[at] -= moved as u32;
            town[Group { income: to, ..group }.index()] += moved as u32;
        }
    }
}

/// The weight of each group on the first day.
fn shares(vital: &Vital, development: i64) -> [u64; GROUPS] {
    let incomes = incomes(development);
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
fn live(town: &mut [u32], vital: &Vital, (births_here, deaths_here): (u16, u16), random: &mut Random) -> (u64, u64) {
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
        let rate = Rate(rate.0 * TURN as u64 * u64::from(deaths_here) / 1000);
        for count in age.iter_mut().filter(|count| **count > 0) {
            let dead = random.round(rate.split(u64::from(*count))).min(u64::from(*count));
            *count -= dead as u32;
            deaths += dead;
        }
    }
    let mut born = 0;
    for (income, parents) in births.into_iter().enumerate().filter(|(_, parents)| *parents > 0) {
        let children = random.round(Rate(vital.births.0 * TURN as u64 * u64::from(births_here) / 1000).split(parents));
        let group = &mut town[Group { age: 0, income, schooled: false, working: false }.index()];
        *group = group.saturating_add(children as u32);
        born += children;
    }
    (born, deaths)
}

/// A year passes: a part of each age moves to the next. Children finish school or not and find work or not; the old retire.
fn grow_older(town: &mut [u32], vital: &Vital, school: u16, random: &mut Random) {
    let finish = (u64::from(vital.schooled) * u64::from(school) / 1000).min(990);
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
                let schooled = random.round(Rate::of(finish, 1000).split(leaving)).min(leaving);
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
            let mut random = Random::new(Seed::new(7), stream::POPULATION, 0, start.plus_days(day));
            if day % 365 == 0 {
                grow_older(&mut town, &vital(), 1000, &mut random);
            }
            if day % TURN as i32 != 0 {
                continue;
            }
            let (births, deaths) = live(&mut town, &vital(), (1000, 1000), &mut random);
            expected = expected + births - deaths;
        }
        assert_eq!(total(&town), expected);
        // 45% of the people are of an age to have children: about 1,260 births and 740 deaths a year.
        assert!((83_000..88_000).contains(&expected), "{expected} people after ten years");
    }

    #[test]
    fn work_and_moving_keep_everybody() {
        let mut town: Vec<u32> =
            apportion(80_000, &shares(&vital(), 700)).into_iter().map(|count| count as u32).collect();
        let total = |town: &[u32]| town.iter().map(|&count| u64::from(count)).sum::<u64>();
        for wanted in [10, 30_000, 45_000, 52_000, 0, 25_000] {
            hire(&mut town, wanted);
            assert!(at_work(&town).abs_diff(wanted) <= 18, "{} at work and not {wanted}", at_work(&town));
            assert_eq!(total(&town), 80_000);
        }
        climb(&mut town, 950);
        assert_eq!(total(&town), 80_000);
        let mut crowd = [0; GROUPS];
        leave(&mut town, 5_000, &mut crowd);
        assert_eq!((total(&town), crowd.iter().sum::<u64>()), (75_000, 5_000));
        let some = take(&mut crowd, 1_234);
        assert_eq!((some.iter().sum::<u64>(), crowd.iter().sum::<u64>()), (1_234, 3_766));
        assert_eq!(take(&mut crowd, 1 << 40).iter().sum::<u64>(), 3_766, "nobody can give more than there is");
        leave(&mut town, 1 << 40, &mut crowd);
        assert_eq!(total(&town), 0);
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
