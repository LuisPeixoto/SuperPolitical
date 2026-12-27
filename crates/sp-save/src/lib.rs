//! A game on disk: one SQLite file with the record of events and full copies of the world (ADR 0007).

mod lock;

use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lock::Lock;
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, Row, Transaction, params};
use sp_core::codec::{Fingerprint, decode, encode};
use sp_core::{Date, Effect, Event, EventId, EventKind, PersonId, Place, Seed};
use sp_engine::{Unsaved, World, WorldError, before};
use sp_geo::Geography;

/// “SPOL”, which tells this file from any other SQLite file.
const APPLICATION: i32 = 0x5350_4f4c;
const FORMAT: i32 = 4;
/// The format of version 0.3.0. Its games open and become games of this version.
const OLD_FORMAT: i32 = 2;
/// Version 1.0. Its state is the one of today without what is at the end of it: the days of who plays.
const FORMAT_1_0: i32 = 3;
/// Nobody has a story yet, here or in another seat, and nobody looked behind the counter of any country.
const NO_STORY: [u8; 137] = [0; 137];
/// The copy of the largest world after 30 years has about 70 MB. More than this is damage or an attack.
const LARGEST_COPY: u64 = 1 << 30;
/// A copy of one year in every so many stays for good.
const KEPT_YEARS: i32 = 3;

const TABLES: &str = "
CREATE TABLE game (id INTEGER PRIMARY KEY CHECK (id = 1), seed INTEGER NOT NULL, start INTEGER NOT NULL, package BLOB NOT NULL, countries TEXT, forward INTEGER NOT NULL, day INTEGER NOT NULL, about TEXT NOT NULL) STRICT;
CREATE TABLE copies (day INTEGER PRIMARY KEY, next_event INTEGER NOT NULL, fingerprint BLOB NOT NULL, state BLOB NOT NULL) STRICT;
CREATE TABLE events (id INTEGER PRIMARY KEY, day INTEGER NOT NULL, kind INTEGER NOT NULL, place INTEGER NOT NULL, details BLOB NOT NULL) STRICT;
CREATE INDEX events_by_place ON events (place, id);
CREATE INDEX events_of_countries ON events (id) WHERE place < 8589934592;
CREATE TABLE event_people (person INTEGER NOT NULL, event INTEGER NOT NULL, PRIMARY KEY (person, event)) STRICT, WITHOUT ROWID;
";

#[derive(Debug)]
pub enum SaveError {
    /// The file is not a game.
    NotAGame,
    /// Another program has this game open.
    InUse,
    /// Made by a version of the game that writes another format.
    OtherFormat(i32),
    /// There is already a file with this name.
    AlreadyExists,
    /// No copy of the world in the file can be opened.
    NothingToOpen(WorldError),
    /// The date is before the game or after what was lived.
    NotLivedYet(Date),
    Disk(rusqlite::Error),
    File(std::io::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAGame => write!(f, "This file is not a game of Superpolitical."),
            Self::InUse => write!(f, "This game is open in another window. Close it there first."),
            Self::OtherFormat(format) => {
                write!(f, "This game has format {format} and this version opens format {FORMAT}.")
            }
            Self::AlreadyExists => write!(f, "There is already a file with this name. Choose another one."),
            Self::NothingToOpen(why) => write!(f, "{why} There is no other copy in this game."),
            Self::NotLivedYet(day) => write!(f, "This game has no {day}."),
            Self::Disk(why) => write!(f, "The game could not be read or written: {why}."),
            Self::File(why) => write!(f, "The game could not be read or written: {why}."),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<rusqlite::Error> for SaveError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::InUse,
            Some(ErrorCode::NotADatabase) => Self::NotAGame,
            _ => Self::Disk(error),
        }
    }
}

type Result<T> = std::result::Result<T, SaveError>;

/// The game that is open, to live it and save it.
pub struct Game {
    record: Record,
    geography: Arc<Geography>,
    package: Fingerprint,
    path: PathBuf,
    /// The last one, because it is let go after the file is closed.
    _lock: Lock,
}

/// What happened in a game. It is another way into the same file, so reading never waits for a save.
pub struct Record {
    disk: Connection,
}

impl std::ops::Deref for Game {
    type Target = Record;

    fn deref(&self) -> &Record {
        &self.record
    }
}

/// How a game begins.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rules<'a> {
    /// Which countries it has, when it does not have them all.
    pub countries: Option<&'a str>,
    /// Nobody can go back in time and play again from there.
    pub forward: bool,
}

/// What can be said about a game without opening its world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glance {
    pub seed: Seed,
    pub start: Date,
    pub day: Date,
    pub forward: bool,
    /// What the interface wrote about it in the last save. The engine does not read it.
    pub about: String,
    pub package: Vec<u8>,
    /// It was made by an older version and becomes one of this version when it opens.
    pub old: bool,
    /// The first day that can be seen again.
    pub from: Date,
}

/// More than this is not a description.
const LONGEST_ABOUT: usize = 16 * 1024;

impl Game {
    /// Starts a file for a world and saves it.
    pub fn create(
        path: &Path,
        world: &mut World,
        geography: Arc<Geography>,
        package: Fingerprint,
        rules: Rules<'_>,
        about: &str,
    ) -> Result<Self> {
        if path.exists() {
            return Err(SaveError::AlreadyExists);
        }
        let lock = Lock::take(path)?;
        let disk = connect(path, OpenFlags::SQLITE_OPEN_CREATE)?;
        disk.pragma_update(None, "application_id", APPLICATION)?;
        disk.pragma_update(None, "user_version", FORMAT)?;
        disk.execute_batch(TABLES)?;
        disk.execute(
            "INSERT INTO game VALUES (1, ?1, ?2, ?3, ?4, ?5, ?2, '')",
            params![
                world.seed().number().cast_signed(),
                world.start().days(),
                package.0,
                rules.countries,
                rules.forward
            ],
        )?;
        let mut game = Self { record: Record { disk }, geography, package, path: path.into(), _lock: lock };
        game.write(&world.take_unsaved(), about)?;
        Ok(game)
    }

    /// Reads the first page of a game, without its world. It is fast enough to list all of them.
    pub fn glance(path: &Path) -> Result<Glance> {
        let disk = guarded(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
        let old = check_kind(&disk)? != FORMAT;
        let question = "SELECT seed, start, day, forward, about, package, (SELECT min(day) FROM copies) FROM game";
        let glance = disk.query_row(question, [], |row| {
            Ok(Glance {
                seed: Seed::new(row.get::<_, i64>(0)?.cast_unsigned()),
                start: Date::from_days(row.get(1)?),
                day: Date::from_days(row.get(2)?),
                forward: row.get(3)?,
                about: row.get(4)?,
                package: row.get(5)?,
                old,
                from: Date::from_days(row.get::<_, Option<i32>>(6)?.unwrap_or(row.get(2)?)),
            })
        })?;
        if glance.about.len() > LONGEST_ABOUT { Err(SaveError::NotAGame) } else { Ok(glance) }
    }

    /// Opens a game in its latest copy that is whole. `load` receives the countries of the game and returns its geography.
    pub fn open(
        path: &Path,
        load: impl FnOnce(Option<&str>) -> (Arc<Geography>, Fingerprint),
    ) -> Result<(Self, World)> {
        let lock = Lock::take(path)?;
        let disk = connect(path, OpenFlags::empty())?;
        let format = check_kind(&disk)?;
        let countries: Option<String> = disk.query_row("SELECT countries FROM game", [], |row| row.get(0))?;
        let (geography, package) = load(countries.as_deref());
        let mut game = Self { record: Record { disk }, geography, package, path: path.into(), _lock: lock };
        if format != FORMAT {
            let world = game.upgrade(format)?;
            return Ok((game, world));
        }
        let world = game.latest()?;
        game.forget_after(&world)?;
        Ok((game, world))
    }

    /// Makes a game of an older version one of this version. The file it had stays beside it, in case somebody wants to go back.
    fn upgrade(&mut self, format: i32) -> Result<World> {
        let mut query = self.disk.prepare("SELECT day FROM copies ORDER BY day DESC")?;
        let days: Vec<i32> = query.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
        drop(query);
        let mut problem = SaveError::NotAGame;
        let mut world = None;
        for day in days {
            let open = |mut snapshot: Vec<u8>| {
                if format == OLD_FORMAT {
                    return before::open(self.geography.clone(), self.package, &snapshot);
                }
                snapshot.extend(NO_STORY);
                World::restore(self.geography.clone(), self.package, &snapshot)
            };
            match self.state_of(day).and_then(open) {
                Ok(found) => {
                    world = Some(found);
                    break;
                }
                Err(why) => problem = SaveError::NothingToOpen(why),
            }
        }
        let Some(mut world) = world else { return Err(problem) };
        let mut kept = self.path.clone().into_os_string();
        kept.push(if format == OLD_FORMAT { "-0.3.0" } else { "-1.0.0" });
        if !Path::new(&kept).exists() {
            self.disk.execute("VACUUM INTO ?1", [kept.to_string_lossy()])?;
        }
        self.forget_after(&world)?;
        let about: String = self.disk.query_row("SELECT about FROM game", [], |row| row.get(0))?;
        let unsaved = world.take_unsaved();
        let state = zstd::encode_all(unsaved.snapshot.as_slice(), 1).map_err(SaveError::File)?;
        let writing = self.record.disk.transaction()?;
        for (id, event) in (unsaved.first.0..).zip(&unsaved.events) {
            write_event(&writing, EventId(id), event)?;
        }
        // Days from before had other rules, so they cannot be lived again.
        writing.execute("DELETE FROM copies", [])?;
        writing.execute(
            "INSERT INTO copies VALUES (?1, ?2, ?3, ?4)",
            params![
                unsaved.day.days(),
                (unsaved.first.0 + unsaved.events.len() as u64).cast_signed(),
                Fingerprint::of(&unsaved.snapshot).0,
                state
            ],
        )?;
        writing.execute(
            "UPDATE game SET package = ?1, day = ?2, about = ?3",
            params![self.package.0, unsaved.day.days(), about],
        )?;
        writing.pragma_update(None, "user_version", FORMAT)?;
        writing.commit()?;
        Ok(world)
    }

    /// The record of this game, to read it while the game is being saved.
    pub fn reader(&self) -> Result<Record> {
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let disk = guarded(&self.path, flags)?;
        disk.pragma_update(None, "query_only", true)?;
        Ok(Record { disk })
    }

    /// Deletes a game, if it is one and nobody has it open.
    pub fn delete(path: &Path) -> Result<()> {
        let _lock = Lock::take(path)?;
        match Self::glance(path) {
            Ok(_) | Err(SaveError::OtherFormat(_)) => {}
            Err(why) => return Err(why),
        }
        std::fs::remove_file(path).map_err(SaveError::File)?;
        for extra in ["-wal", "-shm"] {
            let mut name = path.as_os_str().to_owned();
            name.push(extra);
            let _ = std::fs::remove_file(PathBuf::from(name));
        }
        Ok(())
    }

    /// Writes the new events and a full copy, all or nothing. `about` is what the interface wants to remember about the game.
    pub fn write(&mut self, unsaved: &Unsaved, about: &str) -> Result<()> {
        let state = zstd::encode_all(unsaved.snapshot.as_slice(), 1).map_err(SaveError::File)?;
        let next = unsaved.first.0 + unsaved.events.len() as u64;
        let writing = self.record.disk.transaction()?;
        for (id, event) in (unsaved.first.0..).zip(&unsaved.events) {
            write_event(&writing, EventId(id), event)?;
        }
        writing.execute(
            "INSERT OR REPLACE INTO copies VALUES (?1, ?2, ?3, ?4)",
            params![unsaved.day.days(), next.cast_signed(), Fingerprint::of(&unsaved.snapshot).0, state],
        )?;
        writing.execute("UPDATE game SET day = ?1, about = ?2", params![unsaved.day.days(), about])?;
        forget_old_copies(&writing)?;
        Ok(writing.commit()?)
    }

    /// Makes another game out of this one, as it was on a day. This one stays as it is.
    pub fn branch(&self, path: &Path, day: Date, about: &str) -> Result<()> {
        if path.exists() {
            return Err(SaveError::AlreadyExists);
        }
        let mut world = self.at(day)?;
        let lock = Lock::take(path)?;
        self.disk.execute("VACUUM INTO ?1", [path.to_string_lossy()])?;
        let disk = connect(path, OpenFlags::empty())?;
        disk.pragma_update(None, "application_id", APPLICATION)?;
        disk.pragma_update(None, "user_version", FORMAT)?;
        let mut other = Self {
            record: Record { disk },
            geography: self.geography.clone(),
            package: self.package,
            path: path.into(),
            _lock: lock,
        };
        other.forget_after(&world)?;
        world.forget_events();
        other.write(&world.take_unsaved(), about)
    }

    /// The world as it was on a day: the nearest copy before it, and the days since then lived again.
    pub fn at(&self, day: Date) -> Result<World> {
        let last: Option<i32> = self.disk.query_row("SELECT max(day) FROM copies", [], |row| row.get(0))?;
        let days: Vec<i32> = self
            .disk
            .prepare("SELECT day FROM copies WHERE day <= ?1 ORDER BY day DESC")?
            .query_map([day.days()], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        let mut world = None;
        if last.is_some_and(|last| day.days() <= last) {
            world = days.into_iter().find_map(|copy| self.copy(copy).ok());
        }
        let mut world = world.ok_or(SaveError::NotLivedYet(day))?;
        if world.today() < day {
            // What the player did on those days is in the latest copy, and is done again.
            let orders = last.and_then(|last| self.copy(last).ok()).map(|latest| latest.state().orders.clone());
            while world.today() < day {
                world.repeat(orders.as_deref().unwrap_or_default());
                world.advance();
                world.forget_events();
            }
        }
        Ok(world)
    }

    /// What must be true in a file, besides what the world checks about itself. Returns every fault, in words.
    pub fn verify(&self) -> Result<Vec<String>> {
        let mut faults = Vec::new();
        let answer: String = self.disk.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))?;
        if answer != "ok" {
            faults.push(format!("the file is damaged: {answer}"));
        }
        for day in self.copies()? {
            if let Err(why) = self.copy(day.days()) {
                faults.push(format!("the copy of {day}: {why}"));
            }
        }
        let next: i64 =
            self.disk.query_row("SELECT next_event FROM copies ORDER BY day DESC LIMIT 1", [], |row| row.get(0))?;
        let (count, last): (i64, i64) =
            self.disk.query_row("SELECT count(*), max(id) FROM events", [], |row| Ok((row.get(0)?, row.get(1)?)))?;
        if count != next || last != next - 1 {
            faults.push(format!("the record has {count} events and the world lived {next}"));
        }
        let mut query = self.disk.prepare("SELECT id, day, kind, place, details FROM events ORDER BY id")?;
        for event in query.query_map([], read_event)? {
            let (id, event) = event?;
            if event.causes.iter().any(|cause| *cause >= id)
                || (event.causes.is_empty() && event.kind != EventKind::WorldBegan)
            {
                faults.push(format!("event {} has no cause before it", id.0));
            }
        }
        Ok(faults)
    }

    fn latest(&self) -> Result<World> {
        let mut query = self.disk.prepare("SELECT day FROM copies ORDER BY day DESC")?;
        let mut problem = None;
        for day in query.query_map([], |row| row.get(0))? {
            match self.copy(day?) {
                Ok(world) => return Ok(world),
                Err(why) => problem = problem.or(Some(why)),
            }
        }
        Err(problem.map_or(SaveError::NotAGame, SaveError::NothingToOpen))
    }

    fn copy(&self, day: i32) -> std::result::Result<World, WorldError> {
        World::restore(self.geography.clone(), self.package, &self.state_of(day)?)
    }

    /// The bytes of a copy, if they are the ones that were written.
    fn state_of(&self, day: i32) -> std::result::Result<Vec<u8>, WorldError> {
        let damaged = || WorldError::Inconsistent("the file is damaged");
        let (promised, state): (Vec<u8>, Vec<u8>) = self
            .disk
            .query_row("SELECT fingerprint, state FROM copies WHERE day = ?1", [day], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .map_err(|_| damaged())?;
        let mut snapshot = Vec::new();
        zstd::Decoder::new(state.as_slice())
            .and_then(|decoder| decoder.take(LARGEST_COPY).read_to_end(&mut snapshot))
            .map_err(|_| damaged())?;
        if Fingerprint::of(&snapshot).0.as_slice() != promised {
            return Err(damaged());
        }
        Ok(snapshot)
    }

    /// When the latest copy was damaged and an older one was opened, what came after it will be lived again.
    fn forget_after(&mut self, world: &World) -> Result<()> {
        let next = world.log().next().0.cast_signed();
        let writing = self.record.disk.transaction()?;
        writing.execute("DELETE FROM event_people WHERE event >= ?1", [next])?;
        writing.execute("DELETE FROM events WHERE id >= ?1", [next])?;
        writing.execute("DELETE FROM copies WHERE day > ?1", [world.today().days()])?;
        Ok(writing.commit()?)
    }
}

impl Record {
    /// The days that have a full copy.
    pub fn copies(&self) -> Result<Vec<Date>> {
        let mut query = self.disk.prepare("SELECT day FROM copies ORDER BY day")?;
        let days = query.query_map([], |row| row.get(0).map(Date::from_days))?;
        Ok(days.collect::<rusqlite::Result<_>>()?)
    }

    pub fn event(&self, id: EventId) -> Result<Option<Event>> {
        let mut query = self.disk.prepare_cached("SELECT id, day, kind, place, details FROM events WHERE id = ?1")?;
        Ok(query.query_row([id.0.cast_signed()], read_event).optional()?.map(|(_, event)| event))
    }

    /// The latest events of a place, the newest first.
    pub fn events_at(&self, place: Place, limit: u32) -> Result<Vec<(EventId, Event)>> {
        self.events_until(place, Date::from_days(i32::MAX), limit)
    }

    /// The latest events of a place up to a day, the newest first.
    pub fn events_until(&self, place: Place, day: Date, limit: u32) -> Result<Vec<(EventId, Event)>> {
        let mut query = self.disk.prepare_cached(
            "SELECT id, day, kind, place, details FROM events WHERE place = ?1 AND day <= ?2 ORDER BY id DESC LIMIT ?3",
        )?;
        let events = query.query_map(params![place_key(place), day.days(), limit], read_event)?;
        Ok(events.collect::<rusqlite::Result<_>>()?)
    }

    /// The latest events about whole countries, the newest first, before a number.
    pub fn events_of_countries(&self, before: EventId, limit: u32) -> Result<Vec<(EventId, Event)>> {
        let mut query = self.disk.prepare_cached(
            "SELECT id, day, kind, place, details FROM events WHERE place < 8589934592 AND id < ?1 ORDER BY id DESC LIMIT ?2",
        )?;
        let events = query.query_map(params![before.0.cast_signed(), limit], read_event)?;
        Ok(events.collect::<rusqlite::Result<_>>()?)
    }

    /// The latest events of a person, the newest first.
    pub fn events_of(&self, person: PersonId, limit: u32) -> Result<Vec<(EventId, Event)>> {
        let mut query = self.disk.prepare_cached(
            "SELECT id, day, kind, place, details FROM event_people JOIN events ON events.id = event WHERE person = ?1 ORDER BY event DESC LIMIT ?2",
        )?;
        let events = query.query_map(params![person.0, limit], read_event)?;
        Ok(events.collect::<rusqlite::Result<_>>()?)
    }

    pub fn count_events(&self) -> Result<u64> {
        Ok(self.disk.query_row("SELECT count(*) FROM events", [], |row| row.get::<_, i64>(0))?.cast_unsigned())
    }
}

fn check_kind(disk: &Connection) -> Result<i32> {
    let application: i32 = disk.pragma_query_value(None, "application_id", |row| row.get(0))?;
    if application != APPLICATION {
        return Err(SaveError::NotAGame);
    }
    match disk.pragma_query_value(None, "user_version", |row| row.get(0))? {
        format @ (FORMAT | FORMAT_1_0 | OLD_FORMAT) => Ok(format),
        format => Err(SaveError::OtherFormat(format)),
    }
}

/// Opens the file without trusting what is inside.
fn guarded(path: &Path, flags: OpenFlags) -> Result<Connection> {
    let disk = Connection::open_with_flags(path, flags)?;
    disk.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    disk.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    Ok(disk)
}

/// Opens the file to write in it, ready to survive a loss of power. Who calls has the lock.
fn connect(path: &Path, extra: OpenFlags) -> Result<Connection> {
    let disk = guarded(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX | extra)?;
    disk.pragma_update(None, "journal_mode", "WAL")?;
    disk.pragma_update(None, "synchronous", "FULL")?;
    Ok(disk)
}

/// The two latest copies stay, and the first one of every fifth year.
fn forget_old_copies(writing: &Transaction<'_>) -> Result<()> {
    let days: Vec<i32> = writing
        .prepare("SELECT day FROM copies ORDER BY day")?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut last_kept = None;
    for (position, &day) in days.iter().enumerate() {
        let period = Date::from_days(day).year().div_euclid(KEPT_YEARS);
        if position + 2 >= days.len() || last_kept != Some(period) {
            last_kept = Some(period);
        } else {
            writing.execute("DELETE FROM copies WHERE day = ?1", [day])?;
        }
    }
    Ok(())
}

/// A place as one number, to search by it: the level and the identifier.
fn place_key(place: Place) -> i64 {
    let (level, id) = match place {
        Place::World => (0, 0),
        Place::Country(id) => (1, id.0),
        Place::Region(id) => (2, id.0),
        Place::Municipality(id) => (3, id.0),
        Place::Locality(id) => (4, id.0),
    };
    level << 32 | i64::from(id)
}

/// The kind and the place are also columns, to search by them. The whole event is in the details.
fn write_event(writing: &Transaction<'_>, id: EventId, event: &Event) -> Result<()> {
    let id = id.0.cast_signed();
    writing.prepare_cached("INSERT INTO events VALUES (?1, ?2, ?3, ?4, ?5)")?.execute(params![
        id,
        event.day.days(),
        event.kind as u16,
        place_key(event.place),
        encode(&Details {
            place: event.place,
            people: event.people.clone(),
            causes: event.causes.clone(),
            effects: event.effects.clone()
        })
    ])?;
    for person in &event.people {
        writing.prepare_cached("INSERT OR IGNORE INTO event_people VALUES (?1, ?2)")?.execute(params![person.0, id])?;
    }
    Ok(())
}

struct Details {
    place: Place,
    people: Vec<PersonId>,
    causes: Vec<EventId>,
    effects: Vec<Effect>,
}

sp_core::codec!(Details { place, people, causes, effects });

fn read_event(row: &Row<'_>) -> rusqlite::Result<(EventId, Event)> {
    let damaged =
        |column, why| rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Blob, Box::new(why));
    let details: Details = decode(row.get_ref(4)?.as_blob()?).map_err(|why| damaged(4, why))?;
    let kind: EventKind = decode(&row.get::<_, u16>(2)?.to_le_bytes()).map_err(|why| damaged(2, why))?;
    let Details { place, people, causes, effects } = details;
    let event = Event { day: Date::from_days(row.get(1)?), kind, place, people, causes, effects };
    Ok((EventId(row.get::<_, i64>(0)?.cast_unsigned()), event))
}
