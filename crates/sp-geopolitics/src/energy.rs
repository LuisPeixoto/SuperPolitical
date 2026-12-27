//! Where the power comes from, when it is not enough, and what is under and over the land (INF-05, INF-06).

use sp_core::random::stream;
use sp_core::{CountryId, ONE, RegionId, part, ratio, scale, toward};
use sp_economy::{Economy, Product};
use sp_geo::{Country, Geography, Measure};
use sp_government::View;

use crate::rules::{RESOURCES, SOURCES, WorldRules};
use crate::state::{Energy, Plant};

pub const HYDRO: usize = 0;
pub const SOLAR: usize = 1;
pub const WIND: usize = 2;
pub const NUCLEAR: usize = 3;
pub const OIL: usize = 4;
pub const BIOMASS: usize = 5;
pub const GAS: usize = 6;
pub const COAL: usize = 7;
/// Sources that burn something that may not come.
const BURNS: [usize; 3] = [OIL, GAS, COAL];
/// The normal amount of water.
const FULL: i64 = 640;

/// A mix for a country without one in the files: from what it sells, what it buys and where it is.
fn worked_out(country: &Country, turn: i64) -> [i64; SOURCES] {
    let fuel = country.measure(Measure::FuelExports);
    let poor = country.measure(Measure::Electricity) < 700_000;
    let mut mix = [140, 60, 60, 0, 220, 50, 330, 140];
    if fuel > 300_000 {
        mix = [30, 40, 20, 0, 260, 5, 625, 20];
    } else if poor {
        mix = [380, 60, 20, 0, 390, 60, 70, 20];
    }
    // Neighbours are not all the same.
    let shift = turn % 90;
    mix[HYDRO] += shift;
    mix[OIL] -= shift;
    mix
}

impl Energy {
    pub fn first_day(scene: &View<'_>, rules: &WorldRules, country: CountryId) -> Self {
        let geography = scene.geography;
        let place = geography.country(country);
        let nation = &scene.economy.nations[country.index()];
        let known = rules.energy_of(&place.code);
        let mut random = scene.random(stream::ENERGY, country.0);
        let (all, mix) = known.unwrap_or_else(|| {
            // About a kilowatt for each person in a country of middle income, and more where there is more money.
            let each = scale(nation.year().max(0), ONE, nation.worth.max(1)) / nation.people.max(1) / 100;
            let kilowatts = nation.people * each.clamp(300, 60_000) / 12_000;
            ((kilowatts / 1000).max(1), worked_out(place, i64::from(random.below(90))))
        });
        let whole: i64 = mix.iter().sum::<i64>().max(1);
        let power = mix.map(|share| all * share / whole);
        let sum: i64 = power.iter().sum::<i64>().max(1);
        let need = sum * 1000 / (1130 + i64::from(random.below(110)));
        let mut energy = Self::new(power, known.is_some(), need.max(1), nation.months.first().copied().unwrap_or(1));
        energy.water = FULL + i64::from(random.below(161)) - 80;
        energy.carbon = energy.count_carbon(rules);
        energy.margin = energy.count_margin([1000; 3]);
        energy.past = vec![(energy.water as i16, energy.margin as i16)];
        energy
    }

    pub fn all(&self) -> i64 {
        self.power.iter().sum()
    }

    /// The share of each source, in thousandths.
    pub fn mix(&self) -> [i64; SOURCES] {
        let all = self.all().max(1);
        self.power.map(|power| power * 1000 / all)
    }

    /// How much of it does not burn coal, gas or oil, in thousandths.
    pub fn clean(&self) -> i64 {
        let mix = self.mix();
        1000 - BURNS.iter().map(|&at| mix[at]).sum::<i64>()
    }

    pub(crate) fn count_carbon(&self, rules: &WorldRules) -> i64 {
        self.mix().iter().zip(&rules.sources).map(|(share, source)| share * source.carbon).sum::<i64>() / 1000
    }

    /// What is left over what is needed. `fuel` is how much of the oil, gas and coal that they need arrives, in thousandths.
    fn count_margin(&self, fuel: [i64; 3]) -> i64 {
        let mut works = 0;
        for (at, &power) in self.power.iter().enumerate() {
            let share = match at {
                // Half of the power of a river comes even with little rain.
                HYDRO => 500 + (self.water * 500 / FULL).min(540),
                _ => BURNS.iter().position(|&burns| burns == at).map_or(1000, |burns| fuel[burns]),
            };
            works += power * share;
        }
        (works / self.need.max(1) - 1000).clamp(-900, 3000)
    }

    /// The risk of not having enough in the next months, from 0 to 1000.
    pub fn risk(&self) -> i64 {
        let water = self.mix()[HYDRO] * (FULL - self.water).max(0) / 900;
        (520 - self.margin * 3 + water).clamp(10, 990)
    }

    /// A month of power: rain, fuel, what is built and what is needed. Returns whether it began to be short, and what opened.
    pub fn month(
        &mut self,
        scene: &View<'_>,
        rules: &WorldRules,
        country: CountryId,
        fuel: i64,
        destroyed: i64,
    ) -> (bool, Vec<Plant>) {
        let nation = &scene.economy.nations[country.index()];
        let mut random = scene.random(stream::ENERGY, country.0 | 1 << 20);
        // Rain follows the year, and the south has it the other way.
        let (_, month, _) = scene.day.parts();
        let south = scene
            .geography
            .country(country)
            .capital
            .is_some_and(|capital| scene.geography.localities.latitudes[capital.index()] < 0);
        let of_year = (i64::from(month) + if south { 0 } else { 6 }) % 12;
        let season = [70, 90, 80, 40, 0, -40, -70, -90, -80, -40, 0, 40][of_year as usize];
        let dry = if nation.drought > 0 { -330 } else { 0 };
        let rain = FULL + season + dry + i64::from(random.below(181)) - 90;
        self.water = toward(self.water, rain.clamp(60, 980), 5).clamp(40, 1000);

        let (first_need, first_product) = self.first();
        // Better machines need a little less each year.
        let years = i64::from(scene.day.year() - 2026).clamp(0, 200);
        let thrift = (1000 - years * 7).max(500);
        // Richer people use more power, but not as much more as they earn.
        let product = scale(first_need, nation.months[0], first_product);
        let product = first_need + (product - first_need) * 3 / 4;
        self.need = toward(self.need, (product * thrift / 1000).max(1), 6).max(1);

        let mut opened = Vec::new();
        for plant in &mut self.plants {
            plant.left = plant.left.saturating_sub(1);
            if plant.left == 0 {
                self.power[usize::from(plant.source)] += plant.power;
                opened.push(*plant);
            }
        }
        self.plants.retain(|plant| plant.left > 0);
        // Carbon that costs more closes the oldest plants, and help for the sun opens small ones on the roofs.
        if self.choices[2] > 0 {
            for at in [COAL, OIL] {
                let closes = part(self.power[at], self.choices[2] * 14);
                self.power[at] -= closes;
                self.power[GAS] += closes / 2;
            }
        }
        let roofs = self.choices[1] * self.all() / 1_600_000;
        self.power[SOLAR] += roofs;
        if destroyed > 0 {
            for power in &mut self.power {
                *power -= part(*power, destroyed);
            }
        }
        self.carbon = self.count_carbon(rules);
        self.margin = self.count_margin([fuel, fuel, (fuel + 1000) / 2]);
        self.past.insert(0, (self.water as i16, self.margin as i16));
        self.past.truncate(24);
        let before = self.short;
        self.short = if self.margin < 0 { self.short.saturating_add(1) } else { 0 };
        (before == 0 && self.short > 0, opened)
    }

    /// What a government would build: cheap and clean when it can, close to what it already knows how to do.
    pub fn wish(&self, rules: &WorldRules, nature: i64, water: bool, turn: u32) -> usize {
        let mix = self.mix();
        (0..SOURCES)
            .filter(|&at| at != HYDRO || water)
            .filter(|&at| at != NUCLEAR || mix[NUCLEAR] > 0 || self.all() > 40_000)
            .max_by_key(|&at| {
                let source = &rules.sources[at];
                let luck = i64::from((turn >> (at * 3)) & 63);
                (300 - source.price * 2) + (700 - source.carbon) * nature / 260 + mix[at] / 8 - source.months * 2
                    + luck * 2
            })
            .unwrap_or(SOLAR)
    }

    /// Money for a plant, in cents of dollar.
    pub fn price_of(rules: &WorldRules, source: usize, power: i64) -> i64 {
        rules.sources[source].build * power * 100_000
    }
}

/// How much of the fuel that a country needs arrives, in thousandths: a world without enough of it, and who stopped selling.
pub fn fuel_that_comes(economy: &Economy, country: CountryId, cut: i64, promised: bool) -> i64 {
    let nation = &economy.nations[country.index()];
    let bought = nation.imports[Product::Fuel.index()];
    let sold = nation.exports[Product::Fuel.index()];
    let depends = if bought <= sold { 0 } else { ratio(bought - sold, bought) / 1000 };
    let scarce = if economy.trade.scarce[1] > 0 && !promised { 170 } else { 0 };
    1000 - (depends * (scarce + cut) / 1000).min(700)
}

/// What a year takes from the ground. What ends stops being sold. Returns the resources that ended.
pub fn dig(left: &mut [i64; RESOURCES], taken: &mut [i64; RESOURCES], grows: i64) -> Vec<usize> {
    let mut ended = Vec::new();
    // Water, land, forests and fish are not taken in this way.
    for at in 0..9 {
        if taken[at] == 0 || left[at] == 0 {
            continue;
        }
        left[at] = (left[at] - taken[at]).max(0);
        taken[at] = part(taken[at], grows.clamp(900_000, 1_100_000)).min(left[at]).max(i64::from(left[at] > 0));
        if left[at] == 0 {
            taken[at] = 0;
            ended.push(at);
        }
    }
    ended
}

/// The region where a source makes sense: with dams, where there is more land than people; with the sun, close to the equator.
pub fn place_for(geography: &Geography, country: CountryId, source: usize, turn: u32) -> RegionId {
    let mut regions: Vec<(i64, usize)> = geography
        .regions_of(country)
        .map(|region| {
            let towns = geography.municipalities_of_region(RegionId::from_index(region));
            (geography.total(towns, sp_geo::Field::Population), region)
        })
        .filter(|&(people, _)| people > 0)
        .collect();
    regions.sort_unstable();
    if regions.is_empty() {
        return RegionId::from_index(geography.regions_of(country).start);
    }
    let half = regions.len().div_ceil(2);
    // Clean sources go where there is room, and the others where people are.
    let pool = if matches!(source, HYDRO | SOLAR | WIND) { &regions[..half] } else { &regions[regions.len() - half..] };
    RegionId::from_index(pool[turn as usize % pool.len()].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn little_water_is_a_risk_only_for_who_lives_from_rivers() {
        let of = |power: [i64; SOURCES]| {
            let mut energy = Energy::new(power, true, 880, 1);
            let wet = energy.count_margin([1000; 3]);
            energy.water = 200;
            wet - energy.count_margin([1000; 3])
        };
        assert!(of([800, 0, 0, 0, 0, 0, 200, 0]) > 250);
        assert_eq!(of([0, 0, 0, 0, 0, 0, 1000, 0]), 0);
    }

    #[test]
    fn what_is_dug_is_not_there_any_more() {
        let mut left = [0; RESOURCES];
        let mut taken = [0; RESOURCES];
        (left[0], taken[0]) = (25, 10);
        assert!(dig(&mut left, &mut taken, ONE).is_empty());
        dig(&mut left, &mut taken, ONE);
        assert_eq!(dig(&mut left, &mut taken, ONE), [0]);
        assert_eq!((left[0], taken[0]), (0, 0));
    }
}
