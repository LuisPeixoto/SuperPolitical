//! Who lives in the world: everybody in groups, and the ones with a name.
//!
//! The people with a name are also counted in the groups. A group is a statistic, so nobody leaves it by name.

pub mod person;
pub mod population;

pub use person::{Life, People, Sex};
pub use population::{AGES, GROUPS, Group, Population};
