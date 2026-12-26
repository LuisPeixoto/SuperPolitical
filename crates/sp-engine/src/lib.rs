//! The whole world and its days. It knows nothing about files or windows.

pub mod before;
pub mod counsel;
pub mod forecast;
pub mod indicators;
pub mod legacy;
pub mod sandbox;
pub mod scenario;
pub mod seats;
pub mod statistics;
pub mod world;

pub use indicators::Social;
pub use statistics::{Series, Statistics};
pub use world::{Order, Spent, State, Unsaved, World, WorldError};
