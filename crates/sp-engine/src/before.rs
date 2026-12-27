//! Worlds saved by older versions (NF-12). Their people and their offices go on, and what did not exist yet starts on the day they stopped.

use std::sync::Arc;

use sp_core::codec::{Fingerprint, decode};
use sp_core::{Date, EventId, Seed, codec};
use sp_geo::Geography;
use sp_people::{PeopleBefore, Population};
use sp_politics::Offices;

use crate::world::{World, WorldError};

/// The data of version 0.3.0. The places are the same as today; what was added since is what the economy starts from.
pub const DATA_OF_0_3: [u8; 32] = [
    0xc3, 0xa4, 0x7b, 0xff, 0x70, 0x32, 0x37, 0xca, 0xbc, 0x16, 0x44, 0x4a, 0xab, 0xad, 0x1f, 0xce, 0x37, 0x1b, 0x64,
    0xd5, 0xe1, 0x45, 0xfb, 0xf8, 0x72, 0x25, 0x93, 0xa7, 0x2b, 0xe4, 0x7b, 0x24,
];

struct Months {
    months: Vec<Date>,
    people: Vec<u64>,
    children: Vec<u64>,
    old: Vec<u64>,
    births: Vec<u64>,
    deaths: Vec<u64>,
}

struct Snapshot {
    package: Vec<u8>,
    seed: Seed,
    start: Date,
    today: Date,
    next_event: EventId,
    groups: Vec<u32>,
    births: Vec<u64>,
    deaths: Vec<u64>,
    people: PeopleBefore,
    offices: Offices,
    _months: Months,
}

codec!(Months { months, people, children, old, births, deaths });
codec!(Snapshot { package, seed, start, today, next_event, groups, births, deaths, people, offices, _months });

/// Opens a copy of version 0.3.0 (format 2).
pub fn open(geography: Arc<Geography>, package: Fingerprint, bytes: &[u8]) -> Result<World, WorldError> {
    let copy: Snapshot = decode(bytes).map_err(WorldError::Damaged)?;
    if copy.package != DATA_OF_0_3 {
        return Err(WorldError::OtherPackage);
    }
    let population = Population::from_before(copy.groups, copy.births, copy.deaths);
    World::go_on(
        geography,
        package,
        (copy.seed, copy.start, copy.today, copy.next_event),
        population,
        copy.people.into(),
        copy.offices,
    )
}
