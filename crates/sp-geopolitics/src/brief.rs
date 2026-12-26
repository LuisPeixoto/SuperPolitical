//! What every country looks like to the others this month. It is worked out once, so that thirty thousand pairs can be read quickly.

use rayon::prelude::*;
use sp_core::{CountryId, ONE, Place, Topic, ratio, scale};
use sp_economy::{Area, Product};
use sp_government::View;
use sp_people::Traits;

use crate::state::{Affairs, regime};

#[derive(Clone, Debug)]
pub struct Brief {
    pub lived: bool,
    /// It has a foreign policy of its own: it does not belong to another country.
    pub whole: bool,
    /// Production of a year in cents of dollar.
    pub product: i64,
    pub people: i64,
    /// The head of the country.
    pub beliefs: [i64; 4],
    pub nature: [i64; 6],
    pub regime: u8,
    pub recession: bool,
    pub drought: bool,
    pub approval: i64,
    /// Fuel and ore that it sells or buys more than it sells or buys back, against its production, in thousandths.
    pub fuel: i64,
    pub ore: i64,
    pub food: i64,
    /// From 0 to 1000, against the strongest.
    pub power: i64,
    pub culture: u16,
    pub mine: bool,
}

/// The third root of an amount.
pub fn cube_root(value: u128) -> u64 {
    let (mut low, mut high) = (0_u128, 1_u128 << 42);
    while low < high {
        let middle = (low + high).div_ceil(2);
        if middle * middle * middle <= value { low = middle } else { high = middle - 1 }
    }
    low as u64
}

/// People, money, readiness and modern equipment, multiplied and brought back to a number that can be compared.
fn raw_power(affairs: &Affairs, at: usize, defence: i64) -> u128 {
    let forces = &affairs.postures[at].forces;
    let able: i64 = (0..3)
        .map(|branch| {
            let weight = [100, 160, 220][branch];
            forces.active[branch] * weight / 100 * (forces.ready[branch] + 400) / 1000 * (forces.modern[branch] + 400) / 1000
        })
        .sum::<i64>()
        + forces.called / 2
        + forces.reserve / 10;
    let able = able.max(0) as u128;
    // Money counts twice as much as people.
    let money = (defence / 100_000_000).max(1) as u128;
    able * money * money
}

/// The countries as they are this month.
pub fn briefs(scene: &View<'_>, affairs: &Affairs, mine: Option<CountryId>) -> Vec<Brief> {
    let ids: Vec<CountryId> = scene.geography.country_ids().collect();
    let strengths: Vec<u64> = ids
        .iter()
        .map(|id| {
            let nation = &scene.economy.nations[id.index()];
            if !nation.active {
                return 0;
            }
            let defence = scale(nation.areas[Area::Defence.index()], ONE, nation.worth.max(1));
            cube_root(raw_power(affairs, id.index(), defence))
        })
        .collect();
    let most = strengths.iter().copied().max().unwrap_or(1).max(1);
    ids.into_par_iter()
        .map(|id| {
            let nation = &scene.economy.nations[id.index()];
            let country = scene.geography.country(id);
            let traits: Option<Traits> = scene
                .offices
                .holder(scene.geography, Place::Country(id))
                .map(|(person, ..)| scene.traits(person));
            let net = |product: Product| {
                let gap = nation.exports[product.index()] - nation.imports[product.index()];
                ratio(gap, nation.months.first().copied().unwrap_or(1).max(1)) / 1000
            };
            let climate = &scene.society.climates[id.index()];
            Brief {
                lived: nation.active,
                whole: nation.active && country.standing != sp_geo::Standing::Dependent,
                product: if nation.active { scale(nation.year(), ONE, nation.worth.max(1)) } else { 0 },
                people: nation.people,
                beliefs: traits.as_ref().map_or([50; 4], |traits| traits.beliefs.map(i64::from)),
                nature: traits.as_ref().map_or([50; 6], |traits| traits.nature.map(i64::from)),
                regime: affairs.postures.get(id.index()).map_or(regime::VOTES, |posture| posture.regime),
                recession: nation.going[0],
                drought: nation.drought > 0,
                approval: climate.approval,
                fuel: net(Product::Fuel),
                ore: net(Product::Ore),
                food: net(Product::Food),
                power: (strengths[id.index()] * 1000 / most) as i64,
                culture: country.culture,
                mine: mine == Some(id),
            }
        })
        .collect()
}

/// What each kind of trouble remembers as its cause.
pub const TROUBLES: [Topic; 4] = [Topic::Mood, Topic::Production, Topic::Nature, Topic::Government];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_are_exact() {
        assert_eq!(cube_root(27), 3);
        assert_eq!(cube_root(26), 2);
        assert_eq!(cube_root(1_000_000_000_000_000_000), 1_000_000);
        assert_eq!(cube_root(0), 0);
    }
}
