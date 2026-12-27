//! The money of each region and of each town: what it receives, what it spends and what it owes (SIM-03, ECO-14).

use std::ops::Range;

use sp_core::{ONE, apportion, codec, part, toward};

/// More cents than any place can have or owe. Only a damaged file says more.
const RICHEST: i64 = 1 << 52;

/// One line for each place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Locals {
    pub cash: Vec<i64>,
    pub debt: Vec<i64>,
    /// Last month.
    pub revenue: Vec<i64>,
    /// Next month.
    pub spending: Vec<i64>,
    /// How much each place charges against what is usual, in thousandths.
    pub effort: Vec<u16>,
}

codec!(Locals { cash, debt, revenue, spending, effort });

/// The places of one country, to work on several countries at the same time.
pub struct Part<'a> {
    pub cash: &'a mut [i64],
    pub debt: &'a mut [i64],
    pub revenue: &'a mut [i64],
    pub spending: &'a mut [i64],
    pub effort: &'a [u16],
}

/// What the places of a country did together, for the book of the country.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Together {
    pub cash_lost: i64,
    pub debt_lost: i64,
    pub interest: i64,
    pub borrowed: i64,
    pub spending: i64,
    /// What companies paid beyond the usual taxes, or less when it is below zero.
    pub extra: i64,
}

impl Locals {
    pub fn new(places: usize) -> Self {
        Self {
            cash: vec![0; places],
            debt: vec![0; places],
            revenue: vec![0; places],
            spending: vec![0; places],
            effort: vec![1000; places],
        }
    }

    /// Splits the columns by country. The ranges are in order and together are everything.
    pub fn split<'a>(&'a mut self, ranges: impl Iterator<Item = Range<usize>>) -> Vec<Part<'a>> {
        let (mut cash, mut debt) = (&mut self.cash[..], &mut self.debt[..]);
        let (mut revenue, mut spending) = (&mut self.revenue[..], &mut self.spending[..]);
        let mut effort = &self.effort[..];
        ranges
            .map(|range| {
                fn cut<'b>(rest: &mut &'b mut [i64], count: usize) -> &'b mut [i64] {
                    let (own, others) = std::mem::take(rest).split_at_mut(count);
                    *rest = others;
                    own
                }
                let count = range.len();
                let (own, others) = effort.split_at(count);
                effort = others;
                Part {
                    cash: cut(&mut cash, count),
                    debt: cut(&mut debt, count),
                    revenue: cut(&mut revenue, count),
                    spending: cut(&mut spending, count),
                    effort: own,
                }
            })
            .collect()
    }

    pub fn fits(&self, places: usize) -> bool {
        [&self.cash, &self.debt, &self.revenue, &self.spending]
            .iter()
            .all(|column| column.len() == places && column.iter().all(|amount| amount.abs() <= RICHEST))
            && self.effort.len() == places
            && self.effort.iter().all(|effort| (200..=3000).contains(effort))
    }
}

impl Part<'_> {
    /// The first day: money and debt of the country by the people of each place.
    pub fn begin(&mut self, cash: i64, debt: i64, spending: i64, weights: &[u64]) {
        for (column, total) in [(&mut self.cash, cash), (&mut self.debt, debt), (&mut self.spending, spending)] {
            fill(column, total, weights);
        }
        self.revenue.copy_from_slice(self.spending);
    }

    /// A month: prices eat a part of the money and of the debt, taxes and transfers arrive, and what was planned is paid.
    pub fn month(
        &mut self,
        eaten: i64,
        (transfers, by_need): (i64, &[u64]),
        (taxes, by_output): (i64, &[u64]),
        interest: i64,
    ) -> Together {
        let mut all = Together::default();
        let given = apportion(transfers.max(0) as u64, by_need);
        let own = apportion(taxes.max(0) as u64, by_output);
        for place in 0..self.cash.len() {
            let (cash, debt) = (&mut self.cash[place], &mut self.debt[place]);
            let lost = (part(*cash, eaten), part(*debt, eaten));
            (*cash, *debt) = (*cash - lost.0, *debt - lost.1);
            let usual = (given[place] + own[place]) as i64;
            let extra = usual * (i64::from(self.effort[place]) - 1000) / 1000;
            let revenue = usual + extra;
            all.extra += extra;
            let paid = part(*debt, interest) / 12;
            let spent = self.spending[place];
            *cash += revenue - paid - spent;
            // Nobody lends to a place that owes more than a year of its revenue.
            let room = (revenue * 12 - *debt).max(0);
            let missing = spent / 3 - *cash;
            let borrowed = if missing > 0 { missing.min(room) } else { -((-missing - spent).max(0) / 6).min(*debt) };
            *cash += borrowed;
            *debt += borrowed;
            let goal = revenue - paid + (*cash - spent) / 24;
            self.spending[place] = toward(spent, goal, 6).max(0);
            self.revenue[place] = revenue;
            all.cash_lost += lost.0;
            all.debt_lost += lost.1;
            all.interest += paid;
            all.borrowed += borrowed;
            all.spending += self.spending[place];
        }
        debug_assert!(eaten < ONE);
        all
    }
}

fn fill(column: &mut [i64], total: i64, weights: &[u64]) {
    for (place, amount) in column.iter_mut().zip(apportion(total.max(0) as u64, weights)) {
        *place = amount as i64;
    }
}
