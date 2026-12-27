//! What each pair of countries thinks of each other (GEO-02). It is kept in columns, one line for each pair, so that two hundred countries fit in
//! little space.

use sp_core::codec;
use sp_core::{CountryId, EventId, ONE, part, ratio, toward};
use sp_economy::{Economy, Links};
use sp_geo::Geography;

/// What is true between two countries. The pair of flags with a side says who did it: first the one with the smaller number.
pub mod flag {
    pub const EMBASSY: u16 = 1;
    pub const BROKEN: u16 = 1 << 1;
    pub const SANCTION: [u16; 2] = [1 << 2, 1 << 3];
    pub const EMBARGO: [u16; 2] = [1 << 4, 1 << 5];
    pub const EXPELLED: u16 = 1 << 6;
    pub const WAR: u16 = 1 << 7;
    pub const TARIFF: u16 = 1 << 8;
    pub const HARSH: u16 = BROKEN | SANCTION[0] | SANCTION[1] | EMBARGO[0] | EMBARGO[1] | WAR;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ties {
    /// From 0 to 1000. In the middle, countries are polite.
    pub trust: Vec<i16>,
    pub tension: Vec<i16>,
    pub flags: Vec<u16>,
    /// How much the one that depends most buys from or sells to the other, in thousandths of its production.
    pub trade: Vec<u16>,
    /// 2 are neighbours, 1 are close, 0 are far.
    pub near: Vec<u8>,
    /// The last thing that happened between two countries, for the pairs with something to tell.
    pub last: Vec<(u32, EventId)>,
}

codec!(Ties { trust, tension, flags, trade, near, last });

/// The line of a pair.
pub fn pair(a: CountryId, b: CountryId) -> usize {
    let (low, high) = if a.0 < b.0 { (a.index(), b.index()) } else { (b.index(), a.index()) };
    high * high.saturating_sub(1) / 2 + low
}

/// The side of somebody in a pair: 0 for the one with the smaller number.
pub fn side(own: CountryId, other: CountryId) -> usize {
    usize::from(own.0 > other.0)
}

/// Kilometres, near enough for this, from hundred-thousandths of a degree.
pub fn kilometres((lat, lon): (i64, i64), (lat2, lon2): (i64, i64)) -> i64 {
    let up = (lat - lat2).abs() * 111 / 100_000;
    let turn = (lon - lon2).abs() % 36_000_000;
    let middle = ((lat + lat2) / 200_000).abs().min(89);
    // The cosine of the latitude, close to 1 - x²/2 of it.
    let narrow = 1000 - middle * middle * 1000 / 8_100;
    let across = turn.min(36_000_000 - turn) * 111 / 100_000 * narrow / 1000;
    (up * up + across * across).isqrt()
}

/// How close countries are: by the distance between their closest regions.
fn closeness(geography: &Geography) -> Vec<u8> {
    let count = geography.countries.len();
    let places = &geography.localities;
    let points: Vec<Vec<(i64, i64)>> = geography
        .country_ids()
        .map(|id| {
            geography
                .regions_of(id)
                .filter_map(|region| {
                    let towns = geography.municipalities_of_region(sp_core::RegionId::from_index(region));
                    // The largest place of the region stands for it.
                    towns
                        .flat_map(|town| geography.localities_of(sp_core::MunicipalityId::from_index(town)))
                        .max_by_key(|&place| places.populations[place])
                        .map(|place| (i64::from(places.latitudes[place]), i64::from(places.longitudes[place])))
                })
                .collect()
        })
        .collect();
    let mut near = vec![0; count * count.saturating_sub(1) / 2];
    for high in 1..count {
        for low in 0..high {
            let (Some(&first), Some(&other)) = (points[high].first(), points[low].first()) else { continue };
            // Countries on other sides of the world are not worth measuring region by region.
            if kilometres(first, other) > 9_000 {
                continue;
            }
            let least = points[high]
                .iter()
                .flat_map(|&a| points[low].iter().map(move |&b| kilometres(a, b)))
                .min()
                .unwrap_or(i64::MAX);
            near[high * (high - 1) / 2 + low] = if least < 330 { 2 } else { u8::from(least < 1_400) };
        }
    }
    near
}

impl Ties {
    pub fn new(geography: &Geography) -> Self {
        let near = closeness(geography);
        let count = near.len();
        Self {
            trust: vec![500; count],
            tension: vec![0; count],
            flags: vec![0; count],
            trade: vec![0; count],
            near,
            last: Vec::new(),
        }
    }

    pub fn is(&self, a: CountryId, b: CountryId, flag: u16) -> bool {
        a != b && self.flags[pair(a, b)] & flag != 0
    }

    pub fn set(&mut self, a: CountryId, b: CountryId, flag: u16, on: bool) {
        if a != b {
            let flags = &mut self.flags[pair(a, b)];
            *flags = if on { *flags | flag } else { *flags & !flag };
        }
    }

    /// How two countries are with each other when a world begins, when it is not as usual.
    pub fn begin(&mut self, a: CountryId, b: CountryId, trust: i16, tension: i16) {
        let at = pair(a, b);
        (self.trust[at], self.tension[at]) = (trust.clamp(0, 1_000), tension.clamp(0, 1_000));
    }

    pub fn trust(&self, a: CountryId, b: CountryId) -> i64 {
        if a == b { 1000 } else { self.trust[pair(a, b)].into() }
    }

    pub fn change(&mut self, a: CountryId, b: CountryId, points: i64) {
        if a != b {
            let trust = &mut self.trust[pair(a, b)];
            *trust = (i64::from(*trust) + points).clamp(0, 1000) as i16;
        }
    }

    pub fn note(&mut self, a: CountryId, b: CountryId, event: EventId) {
        let at = pair(a, b) as u32;
        match self.last.binary_search_by_key(&at, |(pair, _)| *pair) {
            Ok(found) => self.last[found].1 = event,
            Err(place) => self.last.insert(place, (at, event)),
        }
    }

    pub fn last(&self, a: CountryId, b: CountryId) -> Option<EventId> {
        let at = pair(a, b) as u32;
        self.last.binary_search_by_key(&at, |(pair, _)| *pair).ok().map(|found| self.last[found].1)
    }

    /// How much each pair lives from the other, from what they buy today.
    pub fn count_trade(&mut self, economy: &Economy, links: &Links) {
        let count = economy.nations.len();
        self.trade.iter_mut().for_each(|share| *share = 0);
        for buyer in 0..count {
            let nation = &economy.nations[buyer];
            if !nation.active {
                continue;
            }
            for (product, &amount) in nation.imports.iter().enumerate() {
                let sellers = economy.trade.sellers(links, buyer, product, amount, Some(&economy.nations));
                for (seller, &sold) in sellers.iter().enumerate().filter(|&(seller, &sold)| sold > 0 && seller != buyer)
                {
                    let least = nation.months[0].min(economy.nations[seller].months[0]).max(1);
                    let share = (ratio(sold as i64, least) / 1000).min(900) as u16;
                    let line = &mut self.trade[pair(CountryId(buyer as u32), CountryId(seller as u32))];
                    *line = line.saturating_add(share).min(1000);
                }
            }
        }
    }

    /// Trust goes to where friendship, distance and disputes take it.
    pub fn settle(&mut self, at: usize, bonds: i64, tension: i64) {
        let flags = self.flags[at];
        let cost = [(flag::BROKEN, 220), (flag::EXPELLED, 80), (flag::TARIFF, 60), (flag::WAR, 500)]
            .iter()
            .filter(|(flag, _)| flags & flag != 0)
            .map(|(_, cost)| cost)
            .sum::<i64>()
            + [flag::SANCTION, flag::EMBARGO].iter().flatten().filter(|&&flag| flags & flag != 0).count() as i64 * 110;
        let goal = 462 + bonds * 9 / 5 + i64::from(self.trade[at]).min(260) / 3 - tension / 3 - cost;
        self.trust[at] = toward(self.trust[at].into(), goal.clamp(5, 990), 22) as i16;
        self.tension[at] = toward(self.tension[at].into(), tension.clamp(0, 1000), 6) as i16;
    }

    /// How freely one buys from the other, in hundredths of the first day.
    pub fn terms(&self, at: usize, treaties: i64) -> u8 {
        let flags = self.flags[at];
        if flags & flag::WAR != 0 {
            return 3;
        }
        let mut terms = 100 + treaties * 14;
        for (flag, cost) in [
            (flag::SANCTION[0], 28),
            (flag::SANCTION[1], 28),
            (flag::EMBARGO[0], 70),
            (flag::EMBARGO[1], 70),
            (flag::BROKEN, 35),
            (flag::TARIFF, 25),
        ] {
            if flags & flag != 0 {
                terms -= part(terms, cost * ONE / 100);
            }
        }
        terms.clamp(3, 200) as u8
    }

    pub fn fits(&self, countries: usize, next: EventId) -> bool {
        let count = countries * countries.saturating_sub(1) / 2;
        [self.trust.len(), self.tension.len(), self.flags.len(), self.trade.len(), self.near.len()]
            .iter()
            .all(|&len| len == count)
            && self.trust.iter().chain(&self.tension).all(|value| (0..=1000).contains(value))
            && self.near.iter().all(|&near| near <= 2)
            && self.last.iter().all(|&(at, event)| (at as usize) < count && event < next)
            && self.last.is_sorted_by_key(|(at, _)| *at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pair_has_its_own_line() {
        let mut seen = std::collections::BTreeSet::new();
        for a in 0..40 {
            for b in 0..a {
                assert_eq!(pair(CountryId(a), CountryId(b)), pair(CountryId(b), CountryId(a)));
                assert!(seen.insert(pair(CountryId(a), CountryId(b))));
            }
        }
        assert_eq!(seen.last(), Some(&(40 * 39 / 2 - 1)));
        assert_ne!(side(CountryId(1), CountryId(2)), side(CountryId(2), CountryId(1)));
    }

    #[test]
    fn distances_are_close_to_the_real_ones() {
        // São Paulo and Buenos Aires are 1 680 km apart, and Lisbon and New York 5 420.
        let away = kilometres((-2_355_000, -4_663_000), (-3_461_000, -5_837_000));
        assert!((1_550..1_850).contains(&away), "{away}");
        let away = kilometres((3_871_000, -913_000), (4_071_000, -7_400_000));
        assert!((5_000..6_200).contains(&away), "{away}");
    }
}
