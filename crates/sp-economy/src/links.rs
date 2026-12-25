//! What the economy needs from the map and never changes: how far countries are from each other and what each town is good at. It is worked out
//! when a game opens and is not saved.

use sp_core::{CountryId, MunicipalityId, apportion};
use sp_geo::{Field, Geography};

use crate::sector::Sector;

/// The cosine of each degree, in thousandths, to measure distances without floating point.
const COSINE: [i64; 91] = [
    1000, 1000, 999, 999, 998, 996, 995, 993, 990, 988, 985, 982, 978, 974, 970, 966, 961, 956, 951, 946, 940, 934,
    927, 921, 914, 906, 899, 891, 883, 875, 866, 857, 848, 839, 829, 819, 809, 799, 788, 777, 766, 755, 743, 731, 719,
    707, 695, 682, 669, 656, 643, 629, 616, 602, 588, 574, 559, 545, 530, 515, 500, 485, 469, 454, 438, 423, 407, 391,
    375, 358, 342, 326, 309, 292, 276, 259, 242, 225, 208, 191, 174, 156, 139, 122, 105, 87, 70, 52, 35, 17, 0,
];
/// Kilometres after which two countries trade half as much.
const HALF: i64 = 2500;
/// Kilometres of a degree.
const DEGREE: i64 = 111;

#[derive(Clone, Debug)]
pub struct Links {
    countries: usize,
    /// How easily each country sells to each other: a line for each buyer. Zero to itself.
    near: Vec<u32>,
    /// How much of each sector of the country goes to each town.
    weights: Vec<[u64; Sector::COUNT]>,
    /// Municipalities with people on the first day, by country.
    lived: Vec<bool>,
}

impl Links {
    pub fn new(geography: &Geography) -> Self {
        let count = geography.countries.len();
        let points: Vec<Option<(i64, i64)>> = geography.country_ids().map(|id| centre(geography, id)).collect();
        let mut near = vec![0; count * count];
        for buyer in 0..count {
            for seller in 0..count {
                let (Some(from), Some(to)) = (points[buyer], points[seller]) else { continue };
                if buyer == seller {
                    continue;
                }
                let (one, other) = (&geography.countries[buyer], &geography.countries[seller]);
                let mut ease = 1000 * HALF / (HALF + kilometres(from, to));
                if one.culture == other.culture {
                    ease = ease * 13 / 10;
                }
                if one.currency == other.currency {
                    ease = ease * 15 / 10;
                }
                near[buyer * count + seller] = ease.max(1) as u32;
            }
        }
        let mut weights = vec![[0; Sector::COUNT]; geography.municipalities.names.len()];
        for country in geography.country_ids() {
            talents(geography, country, &mut weights);
        }
        let lived = geography
            .country_ids()
            .map(|id| geography.total(geography.municipalities_of(id), Field::Population) > 0)
            .collect();
        Self { countries: count, near, weights, lived }
    }

    /// How easily every country sells to this one.
    pub fn sellers_to(&self, buyer: usize) -> &[u32] {
        &self.near[buyer * self.countries..][..self.countries]
    }

    pub fn weights(&self, town: MunicipalityId) -> &[u64; Sector::COUNT] {
        &self.weights[town.index()]
    }

    pub fn weights_of(&self, towns: std::ops::Range<usize>) -> &[[u64; Sector::COUNT]] {
        &self.weights[towns]
    }

    pub fn is_lived(&self, country: usize) -> bool {
        self.lived[country]
    }
}

/// Where the capital is or, without one, the largest place, in hundredths of a degree.
fn centre(geography: &Geography, country: CountryId) -> Option<(i64, i64)> {
    let places = &geography.localities;
    let towns = geography.municipalities_of(country);
    let all = towns.flat_map(|town| geography.localities_of(MunicipalityId::from_index(town)));
    let place = geography
        .country(country)
        .capital
        .map(sp_core::LocalityId::index)
        .or_else(|| all.max_by_key(|&place| (places.populations[place], std::cmp::Reverse(place))))?;
    Some((i64::from(places.latitudes[place]) / 1000, i64::from(places.longitudes[place]) / 1000))
}

fn kilometres(from: (i64, i64), to: (i64, i64)) -> i64 {
    let north = (from.0 - to.0).abs();
    let around = (from.1 - to.1).abs();
    let around = around.min(36_000 - around);
    let middle = ((from.0 + to.0).abs() / 200).min(90) as usize;
    let east = around * COSINE[middle] / 1000;
    ((north * north + east * east) as u64).isqrt() as i64 * DEGREE / 100
}

/// Small places live more from the land and large ones more from banks and technology. Together they produce what the data says of each one.
fn talents(geography: &Geography, country: CountryId, weights: &mut [[u64; Sector::COUNT]]) {
    let towns = geography.municipalities_of(country);
    let people = &geography.facts.column(Field::Population)[towns.clone()];
    let product = &geography.facts.column(Field::Gdp)[towns.clone()];
    let (all_people, all_product): (i128, i128) =
        (people.iter().map(|&p| i128::from(p)).sum(), product.iter().map(|&g| i128::from(g)).sum());
    if all_people == 0 || all_product == 0 {
        return;
    }
    let lines = &mut weights[towns];
    for ((line, &people), &product) in lines.iter_mut().zip(people).zip(product) {
        if people <= 0 || product <= 0 {
            continue;
        }
        let size = i64::from(people.ilog2()).clamp(8, 23) - 8;
        // How many times the production of a person passes the one of the country, in tenths: mines, wells and power stations.
        let rich =
            (i128::from(product) * all_people * 10 / (all_product * i128::from(people))).clamp(0, 80) as i64 - 10;
        let extra = rich.max(0);
        let pull: [i64; Sector::COUNT] = [
            (18 - size) * (18 - size),
            10 + extra * 12,
            60 + size.min(9) * 10 + extra * 2,
            40 + extra * 8,
            100,
            70 + size * 5,
            4 + size * size * 2,
            2 + size * size * 2,
            100,
        ];
        *line = pull.map(|pull| (i128::from(product) * i128::from(pull) / 1000).max(1) as u64);
    }
    // Towns with more of one sector have less of the others, until each one has its own total again.
    for _ in 0..3 {
        let mut columns = [0_u128; Sector::COUNT];
        for line in lines.iter() {
            columns.iter_mut().zip(line).for_each(|(sum, &w)| *sum += u128::from(w));
        }
        for (line, &product) in lines.iter_mut().zip(product) {
            let shares: [u128; Sector::COUNT] =
                std::array::from_fn(|s| u128::from(line[s]) * 1_000_000_000 / columns[s].max(1));
            let sum: u128 = shares.iter().sum();
            if sum > 0 {
                *line = shares.map(|share| (share * product.max(0) as u128 / sum) as u64);
            }
        }
    }
}

/// Divides an amount among towns, in proportion to a weight and to how well each one is doing.
pub fn divide(total: i64, weights: impl Iterator<Item = u64>) -> Vec<i64> {
    let weights: Vec<u64> = weights.collect();
    apportion(total.max(0) as u64, &weights).into_iter().map(|part| part as i64).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_are_close_to_the_real_ones() {
        let (brasilia, lisbon) = ((-1578, -4793), (3872, -914));
        let (tokyo, honolulu) = ((3569, 13969), (2131, -15786));
        // 7,280 and 6,210 km over the sphere. A flat measure is a little larger, and never the long way around.
        assert!((6900..8000).contains(&kilometres(brasilia, lisbon)), "{}", kilometres(brasilia, lisbon));
        assert!((5900..6700).contains(&kilometres(tokyo, honolulu)), "{}", kilometres(tokyo, honolulu));
        assert_eq!(kilometres(lisbon, lisbon), 0);
    }
}
