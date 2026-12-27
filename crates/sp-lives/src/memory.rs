//! What people remember of each other. Memories explain what they do, fade with time, and join when they say the same.

use sp_core::codec;
use sp_core::{Date, EventId, PersonId};

/// Why somebody remembers another one.
pub mod why {
    pub const NAMED: u8 = 0;
    pub const DISMISSED: u8 = 1;
    pub const HELPED: u8 = 2;
    pub const BROKE: u8 = 3;
    pub const DEFEATED: u8 = 4;
    pub const RAN_TOGETHER: u8 = 5;
    pub const REFUSED: u8 = 6;
    pub const LAW: u8 = 7;
    pub const SPOKE_AGAINST: u8 = 8;
    pub const FAMILY: u8 = 9;
    pub const TALKED: u8 = 10;
    pub const LOOKED_INTO: u8 = 11;
    pub const COUNT: u8 = 12;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recall {
    pub who: PersonId,
    pub about: PersonId,
    pub why: u8,
    /// From -100 (cannot forgive) to 100.
    pub weight: i16,
    pub day: Date,
    pub event: EventId,
}

codec!(Recall { who, about, why, weight, day, event });

/// The most that one person keeps. What weighs least is forgotten first.
const MOST: usize = 8;

/// Everybody's memories, in the order of who remembers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recalls {
    list: Vec<Recall>,
}

codec!(Recalls { list });

impl Recalls {
    pub fn of(&self, who: PersonId) -> &[Recall] {
        let from = self.list.partition_point(|one| one.who < who);
        let to = self.list.partition_point(|one| one.who <= who);
        &self.list[from..to]
    }

    /// Who remembers somebody.
    pub fn about(&self, about: PersonId) -> impl Iterator<Item = &Recall> {
        self.list.iter().filter(move |one| one.about == about)
    }

    /// What one thinks of another, from -100 to 100, by everything they remember.
    pub fn feeling(&self, who: PersonId, about: PersonId) -> i64 {
        self.of(who)
            .iter()
            .filter(|one| one.about == about)
            .map(|one| i64::from(one.weight))
            .sum::<i64>()
            .clamp(-100, 100)
    }

    /// The memory that weighs the most between two people.
    pub fn strongest(&self, who: PersonId, about: PersonId) -> Option<&Recall> {
        self.of(who).iter().filter(|one| one.about == about).max_by_key(|one| one.weight.abs())
    }

    pub fn add(&mut self, new: Recall) {
        if new.who == new.about || new.weight == 0 {
            return;
        }
        let from = self.list.partition_point(|one| one.who < new.who);
        let to = self.list.partition_point(|one| one.who <= new.who);
        let own = &mut self.list[from..to];
        if let Some(same) = own.iter_mut().find(|one| one.about == new.about && one.why == new.why) {
            same.weight = (same.weight + new.weight).clamp(-100, 100);
            (same.day, same.event) = (new.day, new.event);
            return;
        }
        if own.len() < MOST {
            self.list.insert(to, new);
        } else if let Some(least) = own.iter_mut().min_by_key(|one| one.weight.abs())
            && least.weight.abs() < new.weight.abs()
        {
            *least = new;
        }
    }

    /// A month passes. A small thing is forgotten in a year, and a large one stays for many. Nobody remembers after they die.
    pub fn fade(&mut self, alive: impl Fn(PersonId) -> bool) {
        for one in &mut self.list {
            let left = i32::from(one.weight);
            // Family is not forgotten.
            let left = if one.why == why::FAMILY { left } else { left * 985 / 1000 };
            one.weight = left as i16;
        }
        self.list.retain(|one| one.weight.abs() > 4 && alive(one.who));
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn fits(&self, people: usize, next: EventId) -> bool {
        self.list.is_sorted_by_key(|one| one.who)
            && self.list.iter().all(|one| {
                one.who.index() < people
                    && one.about.index() < people
                    && one.why < why::COUNT
                    && one.weight.abs() <= 100
                    && one.event < next
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recall(who: u32, about: u32, why: u8, weight: i16) -> Recall {
        Recall { who: PersonId(who), about: PersonId(about), why, weight, day: Date::from_days(0), event: EventId(1) }
    }

    #[test]
    fn memories_join_fade_and_never_grow_without_end() {
        let mut all = Recalls::default();
        for about in 0..40 {
            all.add(recall(7, about + 100, why::LAW, 10 + about as i16));
        }
        assert_eq!(all.of(PersonId(7)).len(), MOST);
        all.add(recall(7, 139, why::LAW, 30));
        assert_eq!((all.of(PersonId(7)).len(), all.feeling(PersonId(7), PersonId(139))), (MOST, 79));
        all.add(recall(3, 7, why::DISMISSED, -40));
        assert!(all.list.is_sorted_by_key(|one| one.who));
        assert_eq!(all.feeling(PersonId(3), PersonId(7)), -40);
        for _ in 0..500 {
            all.fade(|_| true);
        }
        assert!(all.is_empty());
    }
}
