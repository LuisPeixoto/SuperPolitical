//! The permanent record of what happened, and the only way systems talk to each other (SIM-08, SIM-14).
//!
//! Every event says when, where, who, why and what it changed. The causes are other events, so any of them can answer “why did this happen?”.

use crate::codec;
use crate::codec::{Decode, DecodeError, Encode, Reader, Writer};
use crate::date::Date;
use crate::ids::{CountryId, LocalityId, MunicipalityId, PersonId, RegionId};

/// The position of an event in the record. A cause always has a smaller one than its effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId(pub u64);

macro_rules! kinds {
    ($($(#[$doc:meta])* $name:ident = $code:literal),* $(,)?) => {
        /// What kind of thing happened. The numbers are saved, so they never change meaning.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u16)]
        pub enum EventKind { $($(#[$doc])* $name = $code),* }

        impl EventKind {
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            fn from_code(code: u16) -> Option<Self> {
                match code { $($code => Some(Self::$name),)* _ => None }
            }
        }
    };
}

kinds! {
    /// The first day. Everything that has no other cause comes from here.
    WorldBegan = 1,
    /// A country, its regions or its municipalities voted.
    ElectionHeld = 2,
    /// Somebody took an office.
    TookOffice = 3,
    /// A person with a name died.
    PersonDied = 4,
    /// A fiscal year began.
    FiscalYearBegan = 5,
    /// The members elected to a parliament began their work.
    LegislatureBegan = 6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    World,
    Country(CountryId),
    Region(RegionId),
    Municipality(MunicipalityId),
    Locality(LocalityId),
}

/// Something that changed because of an event: what, and by how much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effect {
    pub what: EffectKind,
    pub amount: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EffectKind {
    /// An office got a new holder; the amount is the number of the person.
    Holder = 1,
    /// An office became empty; the amount is the number of the person who left it.
    Vacancy = 2,
    /// Offices disputed in an election.
    Offices = 3,
    /// Which offices: 0 the head of the country, 1 the parliament, 2 the regions, 3 the municipalities.
    Tier = 4,
    /// How old the person was.
    Age = 5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub day: Date,
    pub kind: EventKind,
    pub place: Place,
    pub people: Vec<PersonId>,
    pub causes: Vec<EventId>,
    pub effects: Vec<Effect>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventLog {
    events: Vec<Event>,
    /// How many events are already on disk and were dropped from memory.
    first: u64,
}

impl EventLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// A record that goes on from another one, whose events are kept somewhere else.
    pub fn starting_at(next: EventId) -> Self {
        Self { events: Vec::new(), first: next.0 }
    }

    /// The number the next event will have.
    pub fn next(&self) -> EventId {
        EventId(self.first + self.events.len() as u64)
    }

    /// Writes an event and says its number, to be the cause of the next ones.
    ///
    /// # Panics
    ///
    /// When it has no cause or its cause comes later: the system that made it is wrong, and going on would leave a record nobody can trust.
    pub fn record(&mut self, event: Event) -> EventId {
        let id = self.next();
        assert!(
            !event.causes.is_empty() || event.kind == EventKind::WorldBegan,
            "{:?} on {} has no cause",
            event.kind,
            event.day
        );
        assert!(
            event.causes.iter().all(|&cause| cause < id),
            "{:?} on {} was caused by something later",
            event.kind,
            event.day
        );
        self.events.push(event);
        id
    }

    /// Events from one on. Those already dropped from memory are not here.
    pub fn since(&self, id: EventId) -> &[Event] {
        let from = usize::try_from(id.0.saturating_sub(self.first)).unwrap_or(usize::MAX);
        self.events.get(from..).unwrap_or_default()
    }

    /// The events in memory, with their numbers.
    pub fn iter(&self) -> impl Iterator<Item = (EventId, &Event)> {
        self.events.iter().enumerate().map(|(position, event)| (EventId(self.first + position as u64), event))
    }

    pub fn in_memory(&self) -> usize {
        self.events.len()
    }

    /// Forgets the events that are safe on disk.
    pub fn drop_saved(&mut self) {
        self.first += self.events.len() as u64;
        self.events.clear();
    }
}

impl Encode for EventId {
    fn encode(&self, out: &mut Writer) {
        self.0.encode(out);
    }
}

impl Decode for EventId {
    const LEAST: usize = 8;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        u64::decode(from).map(Self)
    }
}

impl Encode for EventKind {
    fn encode(&self, out: &mut Writer) {
        (*self as u16).encode(out);
    }
}

impl Decode for EventKind {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Self::from_code(u16::decode(from)?).ok_or(DecodeError::Invalid("kind of event"))
    }
}

impl Encode for Place {
    fn encode(&self, out: &mut Writer) {
        let (level, id) = match *self {
            Self::World => (0u8, 0),
            Self::Country(id) => (1, id.0),
            Self::Region(id) => (2, id.0),
            Self::Municipality(id) => (3, id.0),
            Self::Locality(id) => (4, id.0),
        };
        level.encode(out);
        id.encode(out);
    }
}

impl Decode for Place {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let (level, id) = (u8::decode(from)?, u32::decode(from)?);
        match level {
            0 if id == 0 => Ok(Self::World),
            1 => Ok(Self::Country(CountryId(id))),
            2 => Ok(Self::Region(RegionId(id))),
            3 => Ok(Self::Municipality(MunicipalityId(id))),
            4 => Ok(Self::Locality(LocalityId(id))),
            _ => Err(DecodeError::Invalid("place")),
        }
    }
}

impl Encode for EffectKind {
    fn encode(&self, out: &mut Writer) {
        (*self as u8).encode(out);
    }
}

impl Decode for EffectKind {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(match u8::decode(from)? {
            1 => Self::Holder,
            2 => Self::Vacancy,
            3 => Self::Offices,
            4 => Self::Tier,
            5 => Self::Age,
            _ => return Err(DecodeError::Invalid("effect")),
        })
    }
}

codec!(Effect { what, amount });
codec!(Event { day, kind, place, people, causes, effects });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::{decode, encode};

    fn event(kind: EventKind, causes: &[EventId]) -> Event {
        Event {
            day: "2026-01-01".parse().unwrap(),
            kind,
            place: Place::World,
            people: vec![],
            causes: causes.to_vec(),
            effects: vec![],
        }
    }

    #[test]
    fn a_chain_of_causes_can_be_followed_to_the_beginning() {
        let mut log = EventLog::new();
        let began = log.record(event(EventKind::WorldBegan, &[]));
        let vote = log.record(event(EventKind::ElectionHeld, &[began]));
        log.record(event(EventKind::TookOffice, &[vote]));
        let causes: Vec<&[EventId]> = log.iter().map(|(_, event)| event.causes.as_slice()).collect();
        assert_eq!(causes, [&[][..], &[EventId(0)], &[EventId(1)]]);
    }

    #[test]
    #[should_panic(expected = "no cause")]
    fn an_event_without_a_cause_is_refused() {
        EventLog::new().record(event(EventKind::PersonDied, &[]));
    }

    #[test]
    #[should_panic(expected = "something later")]
    fn an_event_cannot_cause_itself() {
        EventLog::new().record(event(EventKind::PersonDied, &[EventId(0)]));
    }

    #[test]
    fn the_numbers_go_on_after_the_saved_ones_are_dropped() {
        let mut log = EventLog::starting_at(EventId(100));
        log.record(event(EventKind::ElectionHeld, &[EventId(3)]));
        log.record(event(EventKind::TookOffice, &[EventId(100)]));
        assert_eq!(log.since(EventId(101)).len(), 1);
        log.drop_saved();
        assert_eq!((log.next(), log.in_memory(), log.since(EventId(100)).len()), (EventId(102), 0, 0));
    }

    #[test]
    fn every_kind_survives_the_disk() {
        for &kind in EventKind::ALL {
            let mut event = event(kind, &[EventId(4)]);
            event.place = Place::Municipality(MunicipalityId(9));
            event.people = vec![PersonId(1)];
            event.effects = vec![Effect { what: EffectKind::Holder, amount: 1 }];
            assert_eq!(decode::<Event>(&encode(&event)), Ok(event));
        }
        assert!(decode::<EventKind>(&[0xff, 0xff]).is_err());
    }
}
