//! The world buys from itself (ECO-08): what one country imports, others export, to the last cent.

use rayon::prelude::*;
use sp_core::random::stream;
use sp_core::{Date, ONE, Random, Seed, apportion, codec, part, scale, toward};

use crate::links::Links;
use crate::nation::{FirstTrade, Nation, STRETCH};
use crate::sector::Product;

/// What the world remembers of its trade.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trade {
    /// How strong each country is in selling each product, one line for each country.
    pub strength: Vec<[i64; Product::COUNT]>,
    /// Prices of the world against the first day.
    pub prices: [i64; Product::COUNT],
    /// How much each one changed in the last month.
    pub changes: [i64; Product::COUNT],
    /// Months left of a world without enough food and of one without enough fuel.
    pub scarce: [u8; 2],
    /// How freely each country sells to each other, a line for each buyer. A hundred is as on the first day; treaties are above and sanctions below.
    pub terms: Vec<u8>,
}

codec!(Trade { strength, prices, changes, scarce, terms });

/// The strength of who sells fits in 40 bits, so that what is multiplied by it fits in 64.
const STRONGEST: i64 = 1 << 40;

/// What passes through a small country on its way to another can be worth twice what it makes, as in Luxembourg or Singapore, and not much more.
const MOST_SOLD: i64 = 2_300_000;

type Amounts = Vec<[i64; Product::COUNT]>;

impl Trade {
    /// Finds how strong each country has to be to sell what it sold, given who it is close to.
    pub fn new(links: &Links, first: &[FirstTrade]) -> (Self, Amounts, Amounts) {
        let bought: Amounts = first.iter().map(|trade| trade.imports).collect();
        let mut trade = Self {
            strength: first.iter().map(|trade| trade.exports).collect(),
            prices: [ONE; Product::COUNT],
            changes: [0; Product::COUNT],
            scarce: [0; 2],
            terms: vec![100; first.len() * first.len()],
        };
        let all_bought: [i64; Product::COUNT] = std::array::from_fn(|p| bought.iter().map(|b| b[p]).sum());
        let all_sold: [i64; Product::COUNT] = std::array::from_fn(|p| first.iter().map(|f| f.exports[p]).sum());
        for _ in 0..24 {
            let sold = trade.sell(links, &bought, None);
            for (country, strength) in trade.strength.iter_mut().enumerate() {
                for product in 0..Product::COUNT {
                    // The world of the statistics sells a little more or less than what it buys. Here both are the same.
                    let goal = scale(first[country].exports[product], all_bought[product], all_sold[product]);
                    let factor = scale(goal, ONE, sold[country][product].max(1)).clamp(ONE / 4, 4 * ONE);
                    strength[product] = part(strength[product], factor).clamp(i64::from(goal > 0), i64::MAX >> 24);
                }
            }
        }
        let sold = trade.sell(links, &bought, None);
        (trade, bought, sold)
    }

    /// Who sells to one buyer, by country.
    pub fn sellers(
        &self,
        links: &Links,
        buyer: usize,
        product: usize,
        amount: i64,
        nations: Option<&[Nation]>,
    ) -> Vec<u64> {
        let near = links.sellers_to(buyer);
        let terms = &self.terms[buyer * near.len()..][..near.len()];
        let weights: Vec<u64> = near
            .iter()
            .enumerate()
            .map(|(seller, &near)| {
                if near == 0 {
                    return 0;
                }
                let strength = self.strength[seller][product].max(0) as u64;
                // Strength is kept below 40 bits and closeness below 12.
                let cheap = nations.map_or(1000, |nations| nations[seller].appeal() as u64);
                let free = u64::from(terms[seller]);
                (strength >> 4).max(u64::from(strength > 0)) * u64::from(near) / 16 * cheap / 1000 * free / 100
            })
            .collect();
        apportion(amount.max(0) as u64, &weights)
    }

    /// What each country sells when each one buys these amounts, in dollars.
    pub fn sell(&self, links: &Links, bought: &Amounts, nations: Option<&[Nation]>) -> Amounts {
        (0..bought.len() * Product::COUNT)
            .into_par_iter()
            .fold(
                || vec![[0; Product::COUNT]; bought.len()],
                |mut sold, at| {
                    let (buyer, product) = (at / Product::COUNT, at % Product::COUNT);
                    let amount = bought[buyer][product];
                    if amount > 0 {
                        for (seller, part) in
                            self.sellers(links, buyer, product, amount, nations).into_iter().enumerate()
                        {
                            sold[seller][product] += part as i64;
                        }
                    }
                    sold
                },
            )
            .reduce(
                || vec![[0; Product::COUNT]; bought.len()],
                |mut one, other| {
                    for (one, other) in one.iter_mut().zip(other) {
                        one.iter_mut().zip(other).for_each(|(a, b)| *a += b);
                    }
                    one
                },
            )
    }

    /// Only who is stronger than whom matters. When discoveries make somebody too strong for the numbers, everybody is written smaller.
    fn keep_strength_small(&mut self) {
        for product in 0..Product::COUNT {
            while self.strength.iter().any(|strength| strength[product] > STRONGEST) {
                self.strength.iter_mut().for_each(|strength| strength[product] = (strength[product] + 1) / 2);
            }
        }
    }

    /// How strong somebody has to be to sell an amount of a product, when the world buys `asked` of it.
    pub fn strength_to_sell(&self, product: Product, amount: i64, asked: i64) -> i64 {
        let all: i64 = self.strength.iter().map(|strength| strength[product.index()]).sum();
        scale(amount.min(asked), all, asked.max(1)).max(1)
    }

    /// Who promises more than it can make does not deliver, and loses customers until it can. `sold` is what it sells against what it can make.
    pub fn lose_customers(&mut self, country: usize, heat: i64, sold: i64) {
        if heat > STRETCH || sold > MOST_SOLD {
            let (most, now) = if heat > STRETCH { (STRETCH, heat) } else { (MOST_SOLD, sold) };
            // Who sells never disappears: what the world buys has to come from somebody.
            let left = |strength: i64| scale(strength, most, now).max(strength.min(1));
            self.strength[country].iter_mut().for_each(|strength| *strength = left(*strength));
        }
    }

    /// Prices of the world move with how much it wants, with luck and with crises.
    pub fn move_prices(&mut self, seed: Seed, day: Date, heat: i64) {
        self.keep_strength_small();
        let mut random = Random::new(seed, stream::NATURE, u32::MAX, day);
        for product in 0..Product::COUNT {
            let wild = [16_000, 32_000, 26_000, 3_000, 2_000][product];
            let luck = i64::from(random.below(2 * wild + 1)) - i64::from(wild);
            let scarce = match product {
                0 if self.scarce[0] > 0 => 450_000,
                1 if self.scarce[1] > 0 => 800_000,
                _ => 0,
            };
            let pull = [1, 3, 3, 0, 0][product];
            let goal = ONE + scarce + (heat - ONE).clamp(-80_000, 60_000) * pull;
            let before = self.prices[product];
            let now = toward(before, goal, if scarce > 0 { 5 } else { 14 }) + part(before, luck);
            self.prices[product] = now.clamp(350_000, 3_500_000);
            self.changes[product] = scale(self.prices[product], ONE, before) - ONE;
        }
        self.scarce = self.scarce.map(|months| months.saturating_sub(1));
    }
}
