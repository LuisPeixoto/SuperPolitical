//! Who has power, what they may do with it and what comes out: parties and parliaments, ministries, laws, public works and crises. The player and
//! everybody else use the same actions (SIM-06).

pub mod act;
pub mod law;
pub mod parliament;
pub mod rules;
pub mod run;
pub mod state;

pub use act::{Act, Decision, Me, Metric, Refusal};
pub use law::{Bill, InForce};
pub use parliament::{Parliament, Party, Tally};
pub use rules::{Level, Lever, Power, Rules, rules};
pub use run::{Scene, View};
pub use state::{Government, Governments, Ministry, Work};
