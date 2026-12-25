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
pub use event::{Cause, Draft, Effect, Event, EventId, EventKind, EventLog, Outbox, Place};
pub use ids::{CountryId, LocalityId, MunicipalityId, PersonId, RegionId};
pub use number::{Money, Rate, apportion};
pub use random::{Random, Seed};
