//! Who lives in the world: everybody in groups, and the ones with a name.
//!
//! The people with a name are also counted in the groups. A group is a statistic, so nobody leaves it by name.

pub mod person;
pub mod population;
pub mod traits;

pub use person::{Life, NewPlayer, People, PeopleBefore, Player, Sex};
pub use population::{AGES, GROUPS, Group, INCOMES, Local, Moves, Population};
pub use traits::{Looks, Traits};
