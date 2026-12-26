//! Who moves, from where to where and why (SOC-03). People go where pay, work, safety, services and calm are better than where they are.

use rayon::prelude::*;
use sp_core::random::stream;
use sp_core::{CountryId, Date, ONE, Random, Seed, apportion, scale};
use sp_geo::Geography;
use sp_people::{Moves, Population};

use crate::ground::Ground;
use crate::services::{self, list};
use crate::society::{Climate, Conditions, Door, Town};

list!(Reason { Work, Pay, Safety, Services, Calm });

/// Out of a million people, how many change town in a year when all of them are the same.
const RESTLESS: i64 = 21_000;

/// Who came to each region from the rest of the country and who left it to go there, this year and the last one.
pub type Passage = [u32; 4];

/// How attractive each town of a country is against the others, around 1000, and why people would leave it.
fn appeal(town: &Town, average: &Town, pay: i64, idle: i64, usual_idle: i64) -> ([i64; Reason::COUNT], i64) {
    let work = (usual_idle - idle) / 1_000;
    let pay = (pay.clamp(300, 3_000) - 1_000) / 6;
    let safety =
        (i64::from(average.violence) - i64::from(town.violence)) * 120 / i64::from(average.violence.max(20)) / 2;
    let offers = (i64::from(services::quality(&town.offer)) - i64::from(services::quality(&average.offer))) / 3;
    let housing = (i64::from(town.offer[7]) - i64::from(average.offer[7])) / 4;
    let parts = [work, pay, safety.clamp(-150, 100), offers, housing];
    (parts, (1000 + parts.iter().sum::<i64>()).clamp(300, 2_200))
}

/// What everything above needs to know of the world.
pub struct Scene<'a> {
    pub geography: &'a Geography,
    pub ground: &'a Ground,
    pub population: &'a Population,
    pub conditions: &'a [Conditions],
    /// How easy it is to go from one country to another: a line for each one.
    pub near: &'a [u32],
    /// How well each town does, in thousandths.
    pub vigor: &'a [u16],
    pub doors: &'a [Door],
    pub seed: Seed,
    pub day: Date,
}

struct Plan {
    leaving: Vec<u32>,
    /// How much each town attracts.
    weights: Vec<u64>,
    reasons: [i64; Reason::COUNT],
    /// By region: who leaves.
    out: Vec<u64>,
}

/// Decides the moves of a month and writes down where people went.
pub fn plan(
    scene: &Scene<'_>,
    towns: &[Town],
    climates: &mut [Climate],
    passages: &mut [Passage],
    corridors: &mut [u32],
) -> Moves {
    let Scene { geography, ground, population, conditions, near, vigor, doors, seed, day } = *scene;
    let count = geography.countries.len();
    let plans: Vec<Plan> = (0..count)
        .into_par_iter()
        .map(|country| {
            let id = CountryId(country as u32);
            let range = geography.municipalities_of(id);
            let here = &conditions[country];
            let average = &climates[country].average;
            let product = geography.facts.column(sp_geo::Field::Gdp);
            let first = geography.facts.column(sp_geo::Field::Population);
            let mut plan = Plan {
                leaving: Vec::with_capacity(range.len()),
                weights: Vec::with_capacity(range.len()),
                reasons: [0; Reason::COUNT],
                out: vec![0; geography.regions_of(id).len()],
            };
            let regions = geography.regions_of(id).start;
            for town in range {
                let people = population.of(sp_core::MunicipalityId::from_index(town)) as i64;
                if people == 0 || first[town] <= 0 || here.people == 0 {
                    plan.leaving.push(0);
                    plan.weights.push(0);
                    continue;
                }
                let own = scale(product[town], 1, first[town]);
                let pay = scale(own, i64::from(vigor[town]), ground.each[country].max(1));
                let (parts, appeal) = appeal(&towns[town], average, pay, towns[town].idle_share(here.idle), here.idle);
                // A war empties places much faster than a better job somewhere else.
                let rate =
                    RESTLESS / 12 * (2_000 - appeal).clamp(400, 2_200) / 1000 * i64::from(doors[country].flight) / 1000;
                let mut random = Random::new(seed, stream::MIGRATION, town as u32, day);
                let exact = i128::from(people) * i128::from(rate);
                let leaving = (exact / i128::from(ONE)) as u32
                    + u32::from(random.below(ONE as u32) < (exact % i128::from(ONE)) as u32);
                let leaving = leaving.min(people as u32);
                plan.leaving.push(leaving);
                plan.weights.push((people as u64) * (appeal * appeal / 1000) as u64);
                for (sum, part) in plan.reasons.iter_mut().zip(parts) {
                    *sum += part.abs() * i64::from(leaving);
                }
                plan.out[geography.municipalities.regions[town].index() - regions] += u64::from(leaving);
            }
            plan
        })
        .collect();

    // Between countries: some have more reasons to leave than before, and some more to be chosen.
    let score: Vec<i64> = (0..count)
        .map(|country| {
            scale(conditions[country].score(&climates[country].average), ONE, climates[country].first_score.max(1))
        })
        .collect();
    let emigrants: Vec<u64> = (0..count)
        .map(|country| {
            let push = (2 * ONE - score[country]).clamp(ONE / 4, 5 * ONE);
            let wanted = scale(scale(conditions[country].people, ground.leaving[country], ONE), push, ONE) / 12
                * i64::from(doors[country].flight)
                / 1000;
            let moving: u64 = plans[country].leaving.iter().map(|&l| u64::from(l)).sum();
            (wanted.max(0) as u64).min(moving * 6 / 10)
        })
        .collect();
    let draw: Vec<u64> = (0..count)
        .map(|country| {
            let base = scale(conditions[country].people, ground.coming[country], ONE).max(0);
            scale(base, score[country].clamp(ONE / 5, 4 * ONE), ONE) as u64 * u64::from(doors[country].open) / 1000
        })
        .collect();
    let lines: Vec<Vec<u64>> = emigrants
        .par_iter()
        .enumerate()
        .map(|(from, &leaving)| {
            // Languages and families weigh as much as distance.
            let weights: Vec<u64> =
                near[from * count..][..count].iter().zip(&draw).map(|(&near, &draw)| u64::from(near) * draw).collect();
            if weights.iter().all(|&weight| weight == 0) { vec![0; count] } else { apportion(leaving, &weights) }
        })
        .collect();
    let mut immigrants = vec![0; count];
    let mut left = vec![0; count];
    for (from, line) in lines.iter().enumerate() {
        for (to, &people) in line.iter().enumerate() {
            immigrants[to] += people;
            left[from] += people;
            corridors[from * count + to] = corridors[from * count + to].saturating_add(people as u32);
        }
    }

    let mut moves =
        Moves { leaving: Vec::new(), arriving: Vec::new(), emigrants: left, immigrants: immigrants.clone() };
    for (country, plan) in plans.into_iter().enumerate() {
        let id = CountryId(country as u32);
        let staying = plan.leaving.iter().map(|&l| u64::from(l)).sum::<u64>() - moves.emigrants[country];
        let arriving = apportion(staying + immigrants[country], &plan.weights);
        let regions = geography.regions_of(id);
        for (region, out) in regions.clone().zip(&plan.out) {
            passages[region][0] = passages[region][0].saturating_add(*out as u32);
        }
        for (town, &arriving) in geography.municipalities_of(id).zip(&arriving) {
            let region = geography.municipalities.regions[town].index();
            passages[region][1] = passages[region][1].saturating_add(arriving as u32);
        }
        let climate = &mut climates[country];
        let whole: i64 = plan.reasons.iter().sum::<i64>().max(1);
        climate.reasons = plan.reasons.map(|reason| scale(reason, ONE, whole));
        climate.crossed[0] += moves.immigrants[country];
        climate.crossed[1] += moves.emigrants[country];
        moves.leaving.extend(plan.leaving);
        moves.arriving.extend(arriving.into_iter().map(|people| people as u32));
    }
    moves
}

/// A year ends: what is being counted becomes the last year.
pub fn turn_year(
    passages: &mut [Passage],
    corridors: &mut Vec<u32>,
    last_corridors: &mut Vec<u32>,
    climates: &mut [Climate],
) {
    for passage in passages {
        *passage = [0, 0, passage[0], passage[1]];
    }
    std::mem::swap(corridors, last_corridors);
    corridors.iter_mut().for_each(|people| *people = 0);
    for climate in climates {
        climate.crossed = [0, 0, climate.crossed[0], climate.crossed[1]];
    }
}
