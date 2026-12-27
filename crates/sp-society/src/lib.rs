//! How people live: the services of each town, crime and its causes, what each group thinks, diseases, and who moves (`docs/economy-guide.md`).

pub mod ground;
pub mod migration;
pub mod mood;
pub mod services;
pub mod society;

pub use ground::Ground;
pub use mood::Crowd;
pub use services::Service;
pub use society::{Climate, Conditions, Door, Rule, Society};
