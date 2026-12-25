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
    /// The population of a country passed a round number, up or down.
    PopulationMilestone = 6,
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
    Seats = 3,
    /// The population after the event.
    Population = 4,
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

/// Why something happened: an event already on record, or another one of the same batch, by its position in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Known(EventId),
    Here(usize),
}

/// An event before it has a number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub kind: EventKind,
    pub place: Place,
    pub people: Vec<PersonId>,
    pub causes: Vec<Cause>,
    pub effects: Vec<Effect>,
}

/// Where a system leaves what it caused during a day.
#[derive(Default, Debug)]
pub struct Outbox(Vec<Draft>);

impl Outbox {
    pub fn new() -> Self {
        Self::default()
    }

    /// Leaves an event and says its position, to be the cause of the next ones.
    pub fn push(&mut self, draft: Draft) -> Cause {
        self.0.push(draft);
        Cause::Here(self.0.len() - 1)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Adds the events of another piece of the same work, after these ones.
    pub fn append(&mut self, other: Self) {
        let before = self.0.len();
        self.0.extend(other.0.into_iter().map(|mut draft| {
            for cause in &mut draft.causes {
                if let Cause::Here(position) = cause {
                    *position += before;
                }
            }
            draft
        }));
    }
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

    /// Writes what a system caused. An event without a cause is a fault of the system that made it, and is refused.
    pub fn commit(&mut self, day: Date, outbox: Outbox) -> Result<(), String> {
        let base = self.next().0;
        for (position, draft) in outbox.0.into_iter().enumerate() {
            let id = base + position as u64;
            let causes: Vec<EventId> = draft
                .causes
                .iter()
                .map(|cause| match *cause {
                    Cause::Known(id) => id,
                    Cause::Here(position) => EventId(base + position as u64),
                })
                .collect();
            if let Some(wrong) = causes.iter().find(|cause| cause.0 >= id) {
                return Err(format!(
                    "{:?} on {day} says it was caused by event {}, which comes later",
                    draft.kind, wrong.0
                ));
            }
            if causes.is_empty() && draft.kind != EventKind::WorldBegan {
                return Err(format!("{:?} on {day} has no cause", draft.kind));
            }
            self.events.push(Event {
                day,
                kind: draft.kind,
                place: draft.place,
                people: draft.people,
                causes,
                effects: draft.effects,
            });
        }
        Ok(())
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
            3 => Self::Seats,
            4 => Self::Population,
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

    fn draft(kind: EventKind, causes: Vec<Cause>) -> Draft {
        Draft { kind, place: Place::World, people: vec![], causes, effects: vec![] }
    }

    fn day() -> Date {
        "2026-01-01".parse().unwrap()
    }

    #[test]
    fn a_chain_of_causes_can_be_followed_to_the_beginning() {
        let mut log = EventLog::new();
        let mut outbox = Outbox::new();
        let began = outbox.push(draft(EventKind::WorldBegan, vec![]));
        let vote = outbox.push(draft(EventKind::ElectionHeld, vec![began]));
        outbox.push(draft(EventKind::TookOffice, vec![vote]));
        log.commit(day(), outbox).unwrap();
        let events: Vec<_> = log.iter().collect();
        assert_eq!(events[2].1.causes, [EventId(1)]);
        assert_eq!(events[1].1.causes, [EventId(0)]);
    }

    #[test]
    fn an_event_without_a_cause_or_caused_by_the_future_is_refused() {
        let mut log = EventLog::new();
        let refused = |log: &mut EventLog, causes| {
            let mut outbox = Outbox::new();
            outbox.push(draft(EventKind::PersonDied, causes));
            log.commit(day(), outbox).unwrap_err()
        };
        assert!(refused(&mut log, vec![]).contains("no cause"));
        assert!(refused(&mut log, vec![Cause::Known(EventId(5))]).contains("later"));
        assert!(refused(&mut log, vec![Cause::Here(0)]).contains("later"));
    }

    #[test]
    fn pieces_of_work_keep_their_causes_when_joined() {
        let mut log = EventLog::starting_at(EventId(100));
        let piece = || {
            let mut outbox = Outbox::new();
            let vote = outbox.push(draft(EventKind::ElectionHeld, vec![Cause::Known(EventId(3))]));
            outbox.push(draft(EventKind::TookOffice, vec![vote]));
            outbox
        };
        let mut all = piece();
        all.append(piece());
        log.commit(day(), all).unwrap();
        let causes: Vec<u64> = log.iter().map(|(_, event)| event.causes[0].0).collect();
        assert_eq!(causes, [3, 100, 3, 102]);
        assert_eq!(log.since(EventId(102)).len(), 2);
        log.drop_saved();
        assert_eq!((log.next(), log.in_memory(), log.since(EventId(100)).len()), (EventId(104), 0, 0));
    }

    #[test]
    fn every_kind_survives_the_disk() {
        for &kind in EventKind::ALL {
            let event = Event {
                day: day(),
                kind,
                place: Place::Municipality(MunicipalityId(9)),
                people: vec![PersonId(1)],
                causes: vec![EventId(4)],
                effects: vec![Effect { what: EffectKind::Holder, amount: 1 }],
            };
            assert_eq!(decode::<Event>(&encode(&event)), Ok(event));
        }
        assert!(decode::<EventKind>(&[0xff, 0xff]).is_err());
    }
}
