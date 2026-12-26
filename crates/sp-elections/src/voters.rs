//! Who votes for whom, and why (ELE-04). Each place has people of eight crowds; each crowd has ideas, lives better or worse than before, knows some
//! names and heard some campaigns. Nothing here is drawn: luck is added by who counts the votes.

use std::ops::Range;

use sp_core::random::stream;
use sp_core::{CountryId, Date, ONE, Random, RegionId, Seed, part, ratio, scale};
use sp_government::Scene;
use sp_people::{GROUPS, Group};
use sp_politics::system::System;
use sp_society::mood::{self, Crowd};

use crate::rules::CROWDS;

/// What each crowd thinks when nobody convinces it: from the state (0) to the market (100), and from liberal (0) to traditional (100).
const IDEAS: [[i64; 2]; CROWDS] = [[47, 48], [41, 58], [30, 43], [74, 56], [58, 68], [46, 64], [37, 29], [33, 50]];
/// How much more or less than the others each crowd goes to vote, in thousandths.
const PRESENCE: [i64; CROWDS] = [20, -25, 45, 45, 5, 25, -60, -55];

/// A group of places counted together.
#[derive(Clone, Debug)]
pub struct Unit {
    /// Its region, as a position inside the country.
    pub region: usize,
    /// Its number among all the places, for its own luck.
    pub entity: u32,
    pub voters: [i64; CROWDS],
    /// How far its people are from the ideas of the country.
    pub shift: [i64; 2],
    /// How content it is against the country, in thousandths.
    pub content: i64,
}

impl Unit {
    pub fn all(&self) -> i64 {
        self.voters.iter().sum()
    }
}

/// Somebody, or a party, that asks for votes.
#[derive(Clone, Debug)]
pub struct Runner<'a> {
    pub economy: i64,
    pub customs: i64,
    /// Who votes for them just because of the party, in millionths.
    pub base: i64,
    /// How much they answer for how things are, from -100 to 100.
    pub record: i64,
    /// How many know them, in thousandths.
    pub fame: i64,
    pub push: [i64; CROWDS],
    /// Points in each region of the country. Empty is nothing.
    pub local: &'a [i16],
}

/// What the country thinks today.
#[derive(Clone, Copy, Debug)]
pub struct Climate {
    pub mood: [i64; CROWDS],
    pub trust: i64,
}

/// Why a crowd votes for somebody, in points: ideas, how life is going, being known and the campaign.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Why {
    pub ideas: i64,
    pub life: i64,
    pub fame: i64,
    pub campaign: i64,
}

impl Why {
    pub fn sum(self) -> i64 {
        self.ideas + self.life + self.fame + self.campaign
    }
}

/// Two to the power of `points` hundredths, with 16 bits after the point.
fn power(points: i64) -> u64 {
    let points = points.clamp(-900, 900);
    let (whole, rest) = (points.div_euclid(100), points.rem_euclid(100));
    // 2^x between 0 and 1 is close to 1 + 0.6565x + 0.3435x².
    let fraction = 65_536 + 430 * rest + 225 * rest * rest / 100;
    if whole >= 0 { (fraction as u64) << whole } else { (fraction as u64) >> -whole }
}

pub fn why(unit: &Unit, climate: &Climate, crowd: usize, runner: &Runner<'_>) -> Why {
    let ideas = [IDEAS[crowd][0] + unit.shift[0], IDEAS[crowd][1] + unit.shift[1]];
    let far = (runner.economy - ideas[0]).abs() * 6 + (runner.customs - ideas[1]).abs() * 4;
    let life = climate.mood[crowd] + unit.content / 2 - 470;
    Why {
        ideas: 50 - far * 36 / 100,
        life: (runner.record * life / 220).clamp(-220, 160),
        fame: (runner.fame - 300) * 11 / 100,
        campaign: runner.push[crowd] + runner.local.get(unit.region).map_or(0, |&points| i64::from(points)),
    }
}

/// The share of each runner in a crowd of a place, in millionths. Together they are everybody who chose somebody.
pub fn shares(unit: &Unit, climate: &Climate, crowd: usize, runners: &[Runner<'_>], luck: &[i64]) -> Vec<i64> {
    let weights: Vec<u64> = runners
        .iter()
        .enumerate()
        .map(|(at, runner)| {
            let points = why(unit, climate, crowd, runner).sum() + luck.get(at).copied().unwrap_or(0);
            (runner.base.clamp(1_000, ONE) as u64) * power(points)
        })
        .collect();
    let all: u64 = weights.iter().sum::<u64>().max(1);
    weights.into_iter().map(|weight| (u128::from(weight) * ONE as u128 / u128::from(all)) as i64).collect()
}

/// How many of a crowd go to vote, in millionths.
pub fn turnout(system: &System, climate: &Climate, crowd: usize) -> i64 {
    let calls = if system.duty { 2 } else { 1 };
    let trust = (climate.trust - 450) / 8;
    ((system.turnout * 10 + PRESENCE[crowd] / calls + trust.clamp(-60, 60) / calls) * 1000).clamp(120_000, 970_000)
}

/// How many vote for nobody, in millionths. Who does not trust anybody does it more.
pub fn blank(system: &System, climate: &Climate) -> i64 {
    (18_000 + (560 - climate.trust).max(0) * 110 + if system.duty { 26_000 } else { 0 }).clamp(8_000, 180_000)
}

/// The votes of a place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub votes: Vec<u64>,
    pub blank: u64,
    pub absent: u64,
}

impl Count {
    pub fn add(&mut self, other: &Self) {
        self.votes.resize(self.votes.len().max(other.votes.len()), 0);
        self.votes.iter_mut().zip(&other.votes).for_each(|(a, b)| *a += b);
        self.blank += other.blank;
        self.absent += other.absent;
    }
}

/// Counts a place. `luck` moves each runner there, in points.
pub fn count(unit: &Unit, system: &System, climate: &Climate, runners: &[Runner<'_>], luck: &[i64]) -> Count {
    let mut count = Count { votes: vec![0; runners.len()], ..Count::default() };
    let nobody = blank(system, climate);
    for crowd in 0..CROWDS {
        let people = unit.voters[crowd];
        if people == 0 {
            continue;
        }
        let came = part(people, turnout(system, climate, crowd));
        let empty = part(came, nobody);
        count.absent += (people - came) as u64;
        let mut left = came - empty;
        for (votes, share) in count.votes.iter_mut().zip(shares(unit, climate, crowd, runners, luck)) {
            let here = part(came - empty, share).min(left);
            *votes += here as u64;
            left -= here;
        }
        count.blank += (empty + left) as u64;
    }
    count
}

/// The share of the first adults who are not yet old enough to vote.
fn too_young(system: &System) -> i64 {
    // The second age goes from 15 to 24.
    (i64::from(system.voting) - 15).clamp(0, 10) * 100_000
}

/// The places of a country, or of a part of it, with their voters.
pub fn units(scene: &Scene<'_>, country: CountryId, system: &System, places: &[(usize, Range<usize>)]) -> Vec<Unit> {
    let climate = &scene.society.climates[country.index()];
    let workers: i64 =
        [Crowd::Formal, Crowd::Informal, Crowd::Servant, Crowd::Farmer].iter().map(|&c| climate.sizes[c.index()]).sum();
    let share = |crowd: Crowd| ratio(climate.sizes[crowd.index()], workers.max(1));
    let (farmers, servants) = (share(Crowd::Farmer), share(Crowd::Servant));
    let mean = i64::from(climate.average.content);
    let first = scene.geography.regions_of(country).start;
    let whole = scene.population.of_towns(scene.geography.municipalities_of(country)).max(1);
    places
        .iter()
        .map(|(region, towns)| {
            let mut voters = mood::sizes(scene.population.groups_in(towns.clone()), farmers, servants);
            let student = &mut voters[Crowd::Student.index()];
            *student -= part(*student, too_young(system));
            let (mut content, mut people) = (0, 0);
            for town in towns.clone() {
                let here = scene.population.of(sp_core::MunicipalityId::from_index(town)) as i64;
                content += here * i64::from(scene.society.towns[town].content);
                people += here;
            }
            let shift = shift(scene.seed, RegionId::from_index(first + region), scale(people, ONE, whole as i64));
            Unit {
                region: *region,
                entity: towns.start as u32,
                voters,
                shift,
                content: if people == 0 { 0 } else { content / people - mean },
            }
        })
        .collect()
}

/// Each region has its own way of thinking, the same during the whole game. A region that is most of the country is close to the country.
fn shift(seed: Seed, region: RegionId, share: i64) -> [i64; 2] {
    let mut random = Random::new(seed, stream::VOTERS, region.0, Date::from_days(0));
    let room = part(13, ONE - share.min(ONE)).max(1);
    let mut draw = || i64::from(random.below(2 * room as u32 + 1)) - room;
    [draw(), draw()]
}

/// The regions of a country, each as one place.
pub fn regions(scene: &Scene<'_>, country: CountryId) -> Vec<(usize, Range<usize>)> {
    scene
        .geography
        .regions_of(country)
        .enumerate()
        .map(|(at, region)| (at, scene.geography.municipalities_of_region(RegionId::from_index(region))))
        .collect()
}

/// The towns of a country or of a region, each as one place.
pub fn towns(scene: &Scene<'_>, country: CountryId, inside: Range<usize>) -> Vec<(usize, Range<usize>)> {
    let first = scene.geography.regions_of(country).start;
    inside.map(|town| (scene.geography.municipalities.regions[town].index() - first, town..town + 1)).collect()
}

pub fn climate(scene: &Scene<'_>, country: CountryId) -> Climate {
    let climate = &scene.society.climates[country.index()];
    Climate { mood: climate.mood, trust: climate.trust }
}

/// How each crowd is made of the groups the population is counted in, so that a vote can be told by age, income or school. For each group, how
/// many of each crowd.
pub fn crowds_of_group(at: usize, count: i64, farmers: i64, servants: i64) -> [i64; CROWDS] {
    let mut groups = [0_u32; GROUPS];
    groups[at] = count.min(i64::from(u32::MAX)) as u32;
    let mut sizes = mood::sizes(&groups, 0, 0);
    // Alone, a group says nothing about who works for the state or on the land. The average of the country does.
    if Group::at(at).working {
        for (crowd, share) in [(Crowd::Servant, servants), (Crowd::Farmer, farmers)] {
            for from in [Crowd::Formal.index(), Crowd::Informal.index()] {
                let moved = part(sizes[from], share);
                sizes[from] -= moved;
                sizes[crowd.index()] += moved;
            }
        }
    }
    sizes
}

#[cfg(test)]
mod tests {
    use sp_politics::system::system;

    use super::*;

    fn unit() -> Unit {
        Unit { region: 0, entity: 1, voters: [100_000; CROWDS], shift: [0, 0], content: 0 }
    }

    fn runner(economy: i64, record: i64) -> Runner<'static> {
        Runner { economy, customs: 50, base: 300_000, record, fame: 500, push: [0; CROWDS], local: &[] }
    }

    #[test]
    fn a_hundred_points_double_the_votes() {
        assert_eq!(power(0), 1 << 16);
        assert_eq!(power(100), 2 << 16);
        assert_eq!(power(-200), 1 << 14);
        assert!((92_600..92_800).contains(&power(50)), "{}", power(50));
    }

    #[test]
    fn everybody_is_counted_once() {
        let climate = Climate { mood: [500; CROWDS], trust: 480 };
        let count = count(&unit(), system("BR"), &climate, &[runner(30, 0), runner(70, 0), runner(50, 100)], &[]);
        let all: u64 = count.votes.iter().sum::<u64>() + count.blank + count.absent;
        assert_eq!(all, 800_000);
        assert!((150_000..230_000).contains(&count.absent), "{count:?}");
    }

    #[test]
    fn each_crowd_votes_by_what_it_lives() {
        let climate = Climate { mood: [500; CROWDS], trust: 500 };
        let runners = [runner(28, 0), runner(76, 0)];
        let of = |crowd: Crowd, climate: &Climate| shares(&unit(), climate, crowd.index(), &runners, &[])[0];
        assert!(of(Crowd::Servant, &climate) > 650_000 && of(Crowd::Owner, &climate) < 350_000);
        // Who governs loses where life got worse, and only there.
        let runners = [runner(50, 100), runner(50, -40)];
        let mut worse = climate;
        worse.mood[Crowd::Idle.index()] = 250;
        let of = |crowd: Crowd, climate: &Climate| shares(&unit(), climate, crowd.index(), &runners, &[])[0];
        assert!(of(Crowd::Idle, &worse) < of(Crowd::Idle, &climate) * 6 / 10);
        assert_eq!(of(Crowd::Owner, &worse), of(Crowd::Owner, &climate));
    }

    #[test]
    fn who_does_not_trust_stays_at_home_or_votes_for_nobody() {
        let (calm, angry) = (Climate { mood: [500; CROWDS], trust: 700 }, Climate { mood: [500; CROWDS], trust: 200 });
        let system = system("US");
        assert!(turnout(system, &calm, 6) > turnout(system, &angry, 6));
        assert!(blank(system, &angry) > blank(system, &calm) + 20_000);
    }
}
