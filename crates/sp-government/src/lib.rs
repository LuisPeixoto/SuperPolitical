//! Who has power, what they may do with it and what comes out: parties and parliaments, ministries, laws, public works and crises. The player and
//! everybody else use the same actions (SIM-06).

pub mod law;
pub mod parliament;
pub mod rules;

pub use rules::{Level, Lever, Power, Rules, rules};
