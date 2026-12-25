//! The state of a game and the order in which the systems work each day.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sp_core::codec;
use sp_core::codec::{DecodeError, Fingerprint, decode, encode};
use sp_core::{
    CountryId, Date, Effect, EffectKind, Event, EventId, EventKind, EventLog, LocalityId, MunicipalityId, PersonId,
    Place, Seed, apportion,
};
use sp_geo::{Field, Geography};
use sp_people::{AGES, NewPlayer, People, Population};
use sp_politics::Offices;
use sp_politics::office::Today;

use crate::statistics::Statistics;

/// The number of the first event of every game.
const BEGAN: EventId = EventId(0);
/// Where time ends. No game gets near it.
const LAST_YEAR: i32 = 9000;

/// Everything that changes. What does not change is in the geography.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub population: Population,
    pub people: People,
    pub offices: Offices,
    pub statistics: Statistics,
}

codec!(State { population, people, offices, statistics });

pub struct World {
    geography: Arc<Geography>,
    package: Fingerprint,
    seed: Seed,
    start: Date,
    today: Date,
    state: State,
    log: EventLog,
    spent: Spent,
}

/// What a save has to write.
pub struct Unsaved {
    pub day: Date,
    /// The number of the first of the events.
    pub first: EventId,
    pub events: Vec<Event>,
    pub snapshot: Vec<u8>,
}

/// The time each system took since the game was opened. It is only for measuring and is never part of the state.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spent {
    pub days: u32,
    pub population: Duration,
    pub people: Duration,
    pub offices: Duration,
    pub slowest_day: Duration,
}

/// A whole copy of a game, as it is saved.
struct Snapshot {
    package: Vec<u8>,
    seed: Seed,
    start: Date,
    today: Date,
    next_event: EventId,
    state: State,
}

codec!(Snapshot { package, seed, start, today, next_event, state });

#[derive(Debug, PartialEq, Eq)]
pub enum WorldError {
    Damaged(DecodeError),
    /// The game was started with other data.
    OtherPackage,
    /// The parts do not fit each other or the geography.
    Inconsistent(&'static str),
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Damaged(why) => write!(f, "This copy of the world is damaged: {why}."),
            Self::OtherPackage => write!(f, "This game was started with another version of the world data."),
            Self::Inconsistent(what) => write!(f, "This copy of the world is wrong: {what}."),
        }
    }
}

impl std::error::Error for WorldError {}

impl World {
    /// Day one. The same data, seed, day and player always give the same world. Without a player, it is the world alone.
    pub fn new(
        geography: Arc<Geography>,
        package: Fingerprint,
        seed: Seed,
        start: Date,
        player: Option<NewPlayer>,
    ) -> Self {
        let mut log = EventLog::new();
        log.record(Event {
            day: start,
            kind: EventKind::WorldBegan,
            place: Place::World,
            people: vec![],
            causes: vec![],
            effects: vec![],
        });
        let mut people = People::default();
        let mut today = Today { geography: &geography, people: &mut people, log: &mut log, seed, day: start };
        let offices = Offices::new(&mut today, BEGAN);
        if let Some(player) = player {
            people.play(&geography, player, BEGAN);
        }
        let population = Population::new(&geography);
        let mut statistics = Statistics::default();
        statistics.record(&geography, &population, start);
        let state = State { population, people, offices, statistics };
        Self { geography, package, seed, start, today: start, state, log, spent: Spent::default() }
    }

    /// Goes to the next day. The systems always work in this order; each one sees what the ones before left in the record today.
    pub fn advance(&mut self) {
        self.today = self.today.plus_days(1);
        let (geography, seed, day) = (&*self.geography, self.seed, self.today);
        let begin = Instant::now();

        self.state.population.advance(geography, seed, day);
        let population = Instant::now();

        let dead = self.state.people.advance(seed, day);
        let deaths: Vec<(PersonId, EventId)> =
            dead.iter().map(|life| (life.person, self.record_death(life.person, life.age))).collect();
        let people = Instant::now();

        let mut today =
            Today { geography: &self.geography, people: &mut self.state.people, log: &mut self.log, seed, day };
        self.state.offices.advance(&mut today, BEGAN, &deaths);
        self.state.statistics.record(&self.geography, &self.state.population, day);
        let end = Instant::now();

        self.spent.days += 1;
        self.spent.population += population - begin;
        self.spent.people += people - population;
        self.spent.offices += end - people;
        self.spent.slowest_day = self.spent.slowest_day.max(end - begin);
    }

    fn record_death(&mut self, person: PersonId, age: i32) -> EventId {
        let people = &self.state.people;
        let place = self.state.offices.post(&self.geography, person).unwrap_or(Place::Country(people.country(person)));
        self.log.record(Event {
            day: self.today,
            kind: EventKind::PersonDied,
            place,
            people: vec![person],
            // What brought this person to the record. Phase 4 adds the causes of death.
            causes: vec![people.origin(person)],
            effects: vec![Effect { what: EffectKind::Age, amount: i64::from(age) }],
        })
    }

    pub fn geography(&self) -> &Geography {
        &self.geography
    }

    pub fn seed(&self) -> Seed {
        self.seed
    }

    pub fn start(&self) -> Date {
        self.start
    }

    pub fn today(&self) -> Date {
        self.today
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn log(&self) -> &EventLog {
        &self.log
    }

    pub fn spent(&self) -> Spent {
        self.spent
    }

    /// Hands over what is not on disk yet: a full copy and the new events, which the world forgets. Writing them can take its time while the
    /// world goes on.
    pub fn take_unsaved(&mut self) -> Unsaved {
        let events = self.log.since(EventId(0)).to_vec();
        let first = EventId(self.log.next().0 - events.len() as u64);
        self.log.drop_saved();
        Unsaved { day: self.today, first, events, snapshot: self.snapshot() }
    }

    /// Forgets the events without keeping them, to measure or to look at the past.
    pub fn forget_events(&mut self) {
        self.log.drop_saved();
    }

    /// The people of each place of a municipality today, in the proportion of the first day. They always add up to the municipality.
    pub fn locality_populations(&self, town: MunicipalityId) -> Vec<(LocalityId, u64)> {
        let places = self.geography.localities_of(town);
        let weights: Vec<u64> =
            self.geography.localities.populations[places.clone()].iter().map(|&count| u64::from(count)).collect();
        places.map(LocalityId::from_index).zip(apportion(self.state.population.of(town), &weights)).collect()
    }

    /// The bytes of a full copy.
    pub fn snapshot(&self) -> Vec<u8> {
        encode(&SnapshotRef(self))
    }

    /// Two worlds with the same fingerprint are the same, down to the last person.
    pub fn fingerprint(&self) -> Fingerprint {
        Fingerprint::of(&self.snapshot())
    }

    /// Opens a full copy. The bytes may come from anywhere, so nothing in them is trusted.
    pub fn restore(geography: Arc<Geography>, package: Fingerprint, bytes: &[u8]) -> Result<Self, WorldError> {
        let mut copy: Snapshot = decode(bytes).map_err(WorldError::Damaged)?;
        if copy.package != package.0 {
            return Err(WorldError::OtherPackage);
        }
        let years = 1900..LAST_YEAR;
        if copy.today < copy.start || !years.contains(&copy.start.year()) || !years.contains(&copy.today.year()) {
            return Err(WorldError::Inconsistent("its dates"));
        }
        if !copy.state.population.fits(&geography) {
            return Err(WorldError::Inconsistent("its population"));
        }
        if !copy.state.people.fits(&geography, copy.today, copy.next_event) {
            return Err(WorldError::Inconsistent("its people"));
        }
        if !copy.state.offices.fits(&geography, copy.state.people.count(), copy.today, copy.next_event) {
            return Err(WorldError::Inconsistent("its offices"));
        }
        if !copy.state.statistics.fits(&geography, copy.today) {
            return Err(WorldError::Inconsistent("its statistics"));
        }
        copy.state.offices.link();
        Ok(Self {
            geography,
            package,
            seed: copy.seed,
            start: copy.start,
            today: copy.today,
            state: copy.state,
            log: EventLog::starting_at(copy.next_event),
            spent: Spent::default(),
        })
    }

    /// What must be true on any day. Returns every fault found, in words.
    pub fn verify(&self) -> Vec<String> {
        let (geography, state) = (&*self.geography, &self.state);
        let mut faults = Vec::new();
        if geography.countries.iter().any(|country| country.vital.deaths.len() != AGES) {
            faults.push("the data does not have the ages this program uses".into());
        }
        for country in geography.country_ids() {
            let towns = geography.municipalities_of(country);
            let first = geography.total(towns.clone(), Field::Population) as u64;
            let (births, deaths) = state.population.changes(country);
            let now = state.population.of_towns(towns);
            if first + births != now + deaths {
                faults.push(format!(
                    "{}: {first} people, {births} births and {deaths} deaths do not give {now}",
                    self.name(country)
                ));
            }
            let regions: u64 = geography
                .regions_of(country)
                .map(|region| {
                    state.population.of_towns(geography.municipalities_of_region(sp_core::RegionId::from_index(region)))
                })
                .sum();
            if regions != now {
                faults.push(format!("{}: the regions have {regions} people and the country {now}", self.name(country)));
            }
        }
        for town in (0..geography.municipalities.names.len()).map(MunicipalityId::from_index) {
            let places = self.locality_populations(town);
            let sum: u64 = places.iter().map(|(_, people)| people).sum();
            if !places.is_empty() && sum != state.population.of(town) {
                faults.push(format!("{}: its places do not add up", geography.municipalities.names[town.index()]));
            }
        }
        for person in state.offices.holders().filter(|&person| !state.people.is_alive(person)) {
            faults.push(format!("{} died and still governs", state.people.name(geography, person)));
        }
        faults
    }

    fn name(&self, country: CountryId) -> &str {
        &self.geography.country(country).name
    }
}

/// Writes the same bytes as `Snapshot` without copying the world first.
struct SnapshotRef<'a>(&'a World);

impl codec::Encode for SnapshotRef<'_> {
    fn encode(&self, out: &mut codec::Writer) {
        let world = self.0;
        world.package.0.as_slice().encode(out);
        world.seed.encode(out);
        world.start.encode(out);
        world.today.encode(out);
        world.log.next().encode(out);
        world.state.encode(out);
    }
}
