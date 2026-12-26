//! Prices that move every day (ECO-11): shares follow what companies earn and the interest, goods follow the trade of the world, and coins follow
//! nothing that anybody can explain.

use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, EventKind, News, ONE, Random, Topic, codec, part, ratio, scale, toward};
use sp_economy::Nation;
use sp_institutions::Hands;

use crate::Markets;
use crate::rules::market_rules;

/// Companies of each country with shares for sale.
const LISTED: usize = 6;
const DAYS: usize = 31;
const MONTHS: usize = 61;
/// The points of every index on the first day.
pub const POINTS: i64 = 100_000;
/// Billions of times what a bond is worth on its first day. A price stops here instead of breaking the sums that use it.
const CEILING: i64 = 1 << 46;

/// A price and what it was, the newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Price {
    pub now: i64,
    pub days: Vec<i64>,
    pub months: Vec<i64>,
}

codec!(Price { now, days, months });

impl Price {
    pub fn new(now: i64) -> Self {
        Self { now, days: vec![now], months: vec![now] }
    }

    /// Keeps it in a range that every sum can hold, even after a life of runaway prices.
    fn note(&mut self, month: bool) {
        self.now = self.now.clamp(1, CEILING);
        self.days.insert(0, self.now);
        self.days.truncate(DAYS);
        if month {
            self.months.insert(0, self.now);
            self.months.truncate(MONTHS);
        }
    }

    /// How much it moved in some days or months, in millionths.
    pub fn moved(&self, days: usize) -> i64 {
        let before = self.days.get(days).or(self.days.last()).copied().unwrap_or(self.now);
        ratio(self.now, before.max(1)) - ONE
    }

    pub fn moved_months(&self, months: usize) -> i64 {
        let before = self.months.get(months).or(self.months.last()).copied().unwrap_or(self.now);
        ratio(self.now, before.max(1)) - ONE
    }

    fn fits(&self) -> bool {
        self.now > 0
            && self.now <= CEILING
            && self.days.len() <= DAYS
            && self.months.len() <= MONTHS
            && self.days.iter().chain(&self.months).all(|&one| one > 0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub company: u32,
    pub country: CountryId,
    /// How many shares there are.
    pub units: i64,
    /// Of one share, in cents of the money of the country.
    pub price: Price,
}

codec!(Listing { company, country, units, price });

/// What a country has as a whole: its index and the price of its houses, and what a bond of each kind became.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Market {
    pub index: Price,
    pub property: Price,
    pub linked: Price,
    pub fixed: Price,
    /// The day of the last large fall, so it is told once.
    pub crashed: Option<sp_core::Date>,
}

codec!(Market { index, property, linked, fixed, crashed });

/// Interest of the public debt for ten years, in millionths: the policy, the risk and what prices do.
pub fn long_rate(nation: &Nation, policy: i64) -> i64 {
    (policy * 6 / 10 + (nation.expected + 22_000) * 4 / 10 + nation.premium).clamp(2_000, 900_000)
}

/// What a company is worth for who only looks at what it earns.
fn fair(profit: i64, revenue: i64, rate: i64, growth: i64) -> i64 {
    let asks = (rate + 45_000 - growth.clamp(-20_000, 30_000)).max(60_000);
    // Even who loses money has machines and clients, and nobody believes that a very good year is for ever.
    ratio(profit.clamp(revenue / 60, (revenue / 9).max(revenue / 60)), asks).max(100)
}

fn draw(random: &mut Random, most: i64) -> i64 {
    // The sum of three is close to how prices move: a little most days and a lot sometimes.
    let one = |random: &mut Random| i64::from(random.below(2_001)) - 1_000;
    (one(random) + one(random) + one(random)) * most / 1_700
}

impl Markets {
    /// Which companies are sold, and at which price they begin.
    pub(crate) fn list_companies(&mut self, hands: &Hands<'_, '_>, country: CountryId) {
        let nation = &hands.scene.economy.nations[country.index()];
        let policy = hands.scene.economy.currency_of(hands.scene.geography, country).policy;
        let rate = long_rate(nation, policy);
        let mut largest: Vec<(i64, u32)> = hands
            .scene
            .companies
            .of(country)
            .filter(|(at, one)| one.owner.is_some() && !self.listings.iter().any(|other| other.company == *at))
            .map(|(at, one)| (one.revenue, at))
            .collect();
        largest.sort_by_key(|&(revenue, at)| (std::cmp::Reverse(revenue), at));
        let here = self.listings.iter().filter(|one| one.country == country).count();
        for (_, at) in largest.into_iter().take(LISTED.saturating_sub(here)) {
            let company = &hands.scene.companies.list[at as usize];
            let value = fair(company.profit, company.revenue, rate, nation.growth());
            let mut random = hands.scene.random(stream::MARKETS, at | 1 << 28);
            let first = 400 + i64::from(random.below(9_000));
            self.listings.push(Listing {
                company: at,
                country,
                units: (value / first).max(1),
                price: Price::new(first),
            });
        }
    }

    /// A day of every price.
    pub(crate) fn move_prices(&mut self, hands: &mut Hands<'_, '_>) {
        let rules = market_rules();
        let (_, _, day) = hands.scene.day.parts();
        let month = day == 1;
        for country in hands.scene.lived() {
            if month {
                self.list_companies(hands, country);
            }
            self.move_bonds(hands, country, month);
        }
        // Who closed or was bought is not sold any more.
        self.listings.retain(|one| hands.scene.companies.list[one.company as usize].ended.is_none());
        let mut moods = vec![0_i64; self.markets.len()];
        let mut world = hands.scene.random(stream::MARKETS, 1 << 30);
        let everywhere = draw(&mut world, 5_000);
        for (at, mood) in moods.iter_mut().enumerate() {
            let mut random = hands.scene.random(stream::MARKETS, at as u32 | 1 << 29);
            let nation = &hands.scene.economy.nations[at];
            *mood = everywhere + draw(&mut random, 7_000) + (nation.confidence - ONE) / 400;
            // One day everybody sells at once. It comes more often when people already doubt.
            let calm = if nation.confidence < 930_000 { 1_400 } else { 5_200 };
            if random.chance(1, calm) {
                *mood -= 190_000 + i64::from(random.below(120_000));
            }
        }
        let mut sums = vec![(0_i64, 0_i64); self.markets.len()];
        for one in &mut self.listings {
            let at = one.country.index();
            let nation = &hands.scene.economy.nations[at];
            let company = &hands.scene.companies.list[one.company as usize];
            let policy = hands.scene.economy.currency_of(hands.scene.geography, one.country).policy;
            let goal = fair(company.profit, company.revenue, long_rate(nation, policy), nation.growth()) / one.units;
            let mut random = hands.scene.random(stream::MARKETS, one.company);
            let before = one.price.now;
            // It goes to what it is worth in a year or two, with the mood of the day.
            let pull = ((goal - before) / 500).clamp(-before / 900, before / 900);
            one.price.now = (before + pull + part(before, moods[at] + draw(&mut random, 14_000))).max(1);
            one.price.note(month);
            sums[at].0 += before.saturating_mul(one.units) / 1000;
            sums[at].1 += one.price.now.saturating_mul(one.units) / 1000;
        }
        for (at, (before, now)) in sums.into_iter().enumerate() {
            let market = &mut self.markets[at];
            if before > 0 {
                market.index.now = scale(market.index.now, now.max(1), before).max(10);
            }
            market.index.note(month);
        }
        self.look_for_falls(hands);
        for (at, (one, rule)) in self.goods.iter_mut().zip(&rules.goods).enumerate() {
            let mut random = hands.scene.random(stream::MARKETS, at as u32 | 1 << 27);
            let goal = part(rule.price, hands.scene.economy.trade.prices[rule.product]);
            let pull = (goal - one.now) / 80;
            one.now = (one.now + pull + part(one.now, draw(&mut random, rule.moves * 100))).max(1);
            one.note(month);
        }
        for (at, (one, rule)) in self.coins.iter_mut().zip(&rules.coins).enumerate() {
            let mut random = hands.scene.random(stream::MARKETS, at as u32 | 1 << 26);
            // Once in a while everybody wants one, or nobody does.
            let mania = if random.chance(1, 160) { draw(&mut random, 240_000) } else { 0 };
            one.now = (one.now + part(one.now, draw(&mut random, rule.moves * 100) + mania + 120)).max(1);
            one.note(month);
        }
    }

    fn move_bonds(&mut self, hands: &Hands<'_, '_>, country: CountryId, month: bool) {
        let nation = &hands.scene.economy.nations[country.index()];
        let policy = hands.scene.economy.currency_of(hands.scene.geography, country).policy;
        let rate = long_rate(nation, policy);
        let market = &mut self.markets[country.index()];
        // A year of interest, one day at a time. The linked one pays what prices do and a little more.
        let grow = |price: &mut Price, yearly: i64| {
            price.now += part(price.now, yearly) / 365 + i64::from(part(price.now, yearly) % 365 > 182);
            price.note(month);
        };
        grow(&mut market.fixed, rate);
        grow(&mut market.linked, nation.inflation().max(-20_000) + 38_000 + nation.premium / 2);
        if month {
            // Houses follow what families earn, and interest makes them wait.
            let goal = part(ONE, nation.level) * 1000 / ONE * (1_060 - (rate - nation.expected).max(0) / 1_600) / 1000;
            market.property.now = toward(market.property.now, (goal * 10).max(100), 24).max(1);
        }
        market.property.note(month);
    }

    /// An index that loses a fifth in a month is news everywhere.
    fn look_for_falls(&mut self, hands: &mut Hands<'_, '_>) {
        let today = hands.scene.day;
        for country in hands.scene.lived() {
            let market = &mut self.markets[country.index()];
            let fell = market.index.moved(30);
            let told = market.crashed.is_some_and(|day| today.days() - day.days() < 400);
            if fell > -180_000 || told || market.index.days.len() < 25 {
                continue;
            }
            market.crashed = Some(today);
            hands.scene.write(
                News::of(EventKind::MarketCrashed, country)
                    .because(Because::Of(Topic::Production))
                    .because(Because::Of(Topic::Interest))
                    .about(Topic::Companies)
                    .with(EffectKind::Change, fell),
            );
            let nation = &mut hands.scene.economy.nations[country.index()];
            nation.confidence = (nation.confidence - 35_000).max(600_000);
        }
    }

    pub(crate) fn prices_fit(&self, countries: usize, companies: usize) -> bool {
        self.markets.len() == countries
            && self
                .markets
                .iter()
                .all(|one| [&one.index, &one.property, &one.linked, &one.fixed].into_iter().all(Price::fits))
            && self.listings.iter().all(|one| {
                one.country.index() < countries
                    && (one.company as usize) < companies
                    && one.units > 0
                    && one.price.fits()
            })
            && self.goods.len() == market_rules().goods.len()
            && self.coins.len() == market_rules().coins.len()
            && self.goods.iter().chain(&self.coins).all(Price::fits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_price_never_leaves_what_the_sums_can_hold() {
        let mut price = Price::new(10_000);
        for day in 0..200 * 365 {
            // The dearest interest there is, for two hundred years.
            price.now += part(price.now, 900_000) / 365;
            price.note(day % 30 == 0);
        }
        assert_eq!(price.now, CEILING);
        assert!(price.fits());
        price.now = -5;
        price.note(false);
        assert_eq!((price.now, price.fits()), (1, true));
    }
}
