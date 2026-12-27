//! Families of the town of the player, followed for as long as the player lives. A law is a number for a country and a plate for them.

use sp_core::random::stream;
use sp_core::{Date, ONE, codec, scale};

use crate::{Hands, Story};

pub const MOST: usize = 6;
const NOTES: usize = 24;

/// What a family lives of.
pub const TRADES: [&str; 6] = ["servant", "driver", "seller", "builder", "cleaner", "retired"];

/// What happened to a family, for its page.
pub mod note {
    pub const LOST_JOB: u8 = 0;
    pub const FOUND_JOB: u8 = 1;
    pub const BORN: u8 = 2;
    pub const LEFT_SCHOOL: u8 = 3;
    pub const GRADUATED: u8 = 4;
    pub const EMPTY_TABLE: u8 = 5;
    pub const FULL_TABLE: u8 = 6;
    pub const MOVED_ROOM: u8 = 7;
    pub const COUNT: u8 = 8;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Family {
    /// The number their faces and names come from.
    pub seed: u32,
    pub trade: u8,
    pub works: bool,
    /// The birth of each child.
    pub children: Vec<Date>,
    pub school: bool,
    /// What comes in and what goes out in a month, in thousandths of the average wage.
    pub income: i32,
    pub costs: i32,
    /// From 0 (nothing) to 4 (more than enough).
    pub table: u8,
    /// What they think of the player, from -100 to 100.
    pub view: i16,
    pub notes: Vec<(Date, u8)>,
}

codec!(Family { seed, trade, works, children, school, income, costs, table, view, notes });

/// What the world of prices tells a family.
#[derive(Clone, Copy, Debug)]
pub struct Market {
    /// Bread, meat, fuel and medicine against the wages of the first day, in thousandths.
    pub prices: [i64; 4],
    pub shortage: i64,
}

impl Family {
    pub fn fits(&self) -> bool {
        usize::from(self.trade) < TRADES.len()
            && self.children.len() <= 5
            && self.table <= 4
            && (-100..=100).contains(&self.view)
            && self.notes.len() <= NOTES
            && self.notes.iter().all(|(_, kind)| *kind < note::COUNT)
    }

    fn write(&mut self, day: Date, kind: u8) {
        if self.notes.len() >= NOTES {
            self.notes.remove(0);
        }
        self.notes.push((day, kind));
    }
}

impl Story {
    /// A month at each table.
    pub fn families_month(&mut self, hands: &mut Hands<'_, '_>, market: Market) {
        let day = hands.world.day;
        let Some(career) = hands.elections.career.as_ref() else { return };
        let (home, country) = (career.home, hands.world.geography.country_of(career.home));
        let town = &hands.world.society.towns[home.index()];
        let nation = &hands.world.economy.nations[country.index()];
        let idle = scale(nation.past_idle.last().copied().unwrap_or(nation.usual_idle), 1_000, ONE);
        let idle = (idle * i64::from(town.without_work) / 1_000).clamp(10, 500) as u32;
        let governs = hands.governments.me.is_some();
        while self.families.len() < MOST {
            let at = self.families.len() as u32;
            let mut random = hands.world.random(stream::STORY, 1 << 18 | at);
            // Who lives of a pension raises nobody any more.
            let many = if at as usize == TRADES.len() - 1 { 0 } else { 1 + random.below(3) };
            let children = (0..many).map(|_| day.plus_days(-(400 + random.below(5_600) as i32))).collect();
            self.families.push(Family {
                seed: home.0.wrapping_mul(31).wrapping_add(at * 7_919 + 11),
                trade: at as u8 % TRADES.len() as u8,
                works: true,
                children,
                school: true,
                income: 0,
                costs: 0,
                table: 2,
                view: 0,
                notes: Vec::new(),
            });
        }
        for (at, family) in self.families.iter_mut().enumerate() {
            let mut random = hands.world.random(stream::STORY, 1 << 17 | at as u32);
            let retired = usize::from(family.trade) == TRADES.len() - 1;
            if !retired && family.works && random.chance(idle.min(400), 9_000) {
                family.works = false;
                family.write(day, note::LOST_JOB);
            } else if !family.works && random.chance(1_000 - idle.min(900), 6_000) {
                family.works = true;
                family.write(day, note::FOUND_JOB);
            }
            let pay = [980, 860, 620, 640, 470, 520][usize::from(family.trade)];
            family.income = if family.works || retired { pay } else { 150 };
            let mouths = 2 + family.children.len() as i64;
            let [bread, meat, fuel, medicine] = market.prices;
            let food = (bread * 6 + meat * 4) * mouths / 100;
            // Rent takes the same whether there is work or not.
            family.costs = (food + fuel / 12 + medicine / 22 + 170).clamp(0, 100_000) as i32;
            let left = i64::from(family.income) * 1_000 / i64::from(family.costs.max(1)) - market.shortage * 4;
            let before = family.table;
            family.table = match left {
                ..520 => 0,
                520..860 => 1,
                860..1_350 => 2,
                1_350..2_100 => 3,
                _ => 4,
            };
            if family.table == 0 && before > 0 {
                family.write(day, note::EMPTY_TABLE);
            } else if family.table >= 3 && before < 3 {
                family.write(day, note::FULL_TABLE);
            }
            let old = |child: &Date| (day.days() - child.days()) / 365;
            if family.school
                && family.table == 0
                && family.children.iter().any(|child| (13..18).contains(&old(child)))
                && random.chance(1, 5)
            {
                family.school = false;
                family.write(day, note::LEFT_SCHOOL);
            }
            if family.children.iter().any(|child| old(child) == 18 && (day.days() - child.days()) % 365 < 31)
                && family.school
            {
                family.write(day, note::GRADUATED);
            }
            // Who is grown leaves the table, and somebody may arrive.
            family.children.retain(|child| old(child) < 19);
            if family.children.len() < 4 && !retired && random.chance(1, 260) {
                family.children.push(day);
                family.write(day, note::BORN);
            }
            // They judge who governs by the plate. Whoever has no office is only judged by what they do.
            if governs {
                let wish = [-46, -16, 6, 24, 34][usize::from(family.table)];
                family.view += (wish - family.view).signum();
            }
        }
    }
}
