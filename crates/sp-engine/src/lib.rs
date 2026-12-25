//! The whole world and its days. It knows nothing about files or windows.

pub mod statistics;
pub mod world;

pub use statistics::{Series, Statistics};
pub use world::{Spent, State, Unsaved, World, WorldError};
