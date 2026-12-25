//! What every part of the engine shares: time, events, identifiers, randomness and exact numbers.
//!
//! Nothing here uses floating point or asks the computer for the time, so the same seed gives the same world everywhere
//! (`docs/adr/0005-same-world-everywhere.md`).

pub mod calendar;
pub mod codec;
pub mod date;
pub mod event;
pub mod ids;
pub mod number;
pub mod random;

pub use calendar::{Cycle, Moment, OfficeRule};
pub use codec::{Decode, Encode, Fingerprint, Reader, Writer};
pub use date::{Cadence, Date, Weekday};
pub use event::{Because, Effect, EffectKind, Event, EventId, EventKind, EventLog, Memory, News, Place, Topic};
pub use ids::{CountryId, LocalityId, MunicipalityId, PersonId, RegionId};
pub use number::{Money, ONE, Rate, apportion, part, ratio, scale, toward};
pub use random::{Random, Seed};
