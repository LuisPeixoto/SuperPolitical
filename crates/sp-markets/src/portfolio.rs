//! What the player owns besides a company (ECO-11, ECO-12).

use sp_core::{CountryId, ONE, codec, part, scale};
use sp_institutions::Hands;

use crate::Markets;
use crate::rules::market_rules;

pub mod asset {
    pub const SHARE: u8 = 0;
    pub const LINKED: u8 = 1;
    pub const FIXED: u8 = 2;
    pub const FUND: u8 = 3;
    pub const PROPERTY: u8 = 4;
    pub const GOOD: u8 = 5;
    pub const COIN: u8 = 6;
    pub const MONEY: u8 = 7;
    pub const COUNT: u8 = 8;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub kind: u8,
    pub which: u32,
    /// In millionths of a unit.
    pub units: i64,
    /// What was paid for all of them, in cents.
    pub paid: i64,
}

codec!(Position { kind, which, units, paid });

impl Markets {
    /// The price of a unit for somebody of a country, in cents of its money. None is something that is not sold.
    pub fn price_of(&self, hands: &Hands<'_, '_>, home: CountryId, kind: u8, which: u32) -> Option<i64> {
        let worth = hands.scene.economy.nations[home.index()].worth;
        let market = self.markets.get(home.index())?;
        let price = match kind {
            asset::SHARE => {
                let one = self.listings.iter().find(|one| one.company == which)?;
                let other = hands.scene.economy.nations[one.country.index()].worth.max(1);
                scale(one.price.now, worth, other)
            }
            asset::LINKED => market.linked.now,
            asset::FIXED => market.fixed.now,
            asset::PROPERTY => market.property.now,
            asset::FUND => {
                let fund = market_rules().funds.get(which as usize)?;
                let parts = [market.index.now, market.fixed.now, market.property.now];
                parts.iter().zip(fund.mix).map(|(price, share)| price * share / 100).sum::<i64>().max(1)
            }
            asset::GOOD => part(self.goods.get(which as usize)?.now, worth),
            asset::COIN => part(self.coins.get(which as usize)?.now, worth),
            asset::MONEY => {
                let other = hands.scene.economy.nations.get(which as usize).filter(|one| one.active)?;
                scale(100_000, worth, other.worth.max(1))
            }
            _ => return None,
        };
        Some(price.max(1))
    }

    /// What everything is worth today, in cents.
    pub fn wealth(&self, hands: &Hands<'_, '_>, home: CountryId) -> i64 {
        self.positions
            .iter()
            .map(|one| self.price_of(hands, home, one.kind, one.which).map_or(0, |price| scale(one.units, price, ONE)))
            .sum()
    }

    /// Rents and what companies share with who owns them.
    pub(crate) fn collect(&mut self, hands: &mut Hands<'_, '_>, home: CountryId) {
        let mut income = 0;
        for one in &self.positions {
            let Some(price) = self.price_of(hands, home, one.kind, one.which) else { continue };
            let value = scale(one.units, price, ONE);
            income += match one.kind {
                asset::SHARE => {
                    let company = &hands.scene.companies.list[one.which as usize];
                    let listing = self.listings.iter().find(|other| other.company == one.which);
                    // A third of the profit goes to who has the shares.
                    listing
                        .map_or(0, |listing| scale(company.profit.max(0) / 36, one.units, ONE) / listing.units.max(1))
                }
                asset::PROPERTY => value / 260,
                _ => 0,
            };
        }
        if let Some(career) = &mut hands.elections.career {
            career.savings = career.savings.saturating_add(income);
        }
        // What is left of a company that closed is nothing.
        self.positions
            .retain(|one| one.kind != asset::SHARE || self.listings.iter().any(|listing| listing.company == one.which));
        let wealth = self.wealth(hands, home);
        self.past.insert(0, wealth);
        self.past.truncate(61);
    }
}
