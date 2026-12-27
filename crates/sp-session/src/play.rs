//! A game that is running: a thread lives the days, another one writes them to disk, and any other can look at the world between two days.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{Cadence, Date, Effect, EffectKind, Event, EventId, EventKind, Place};
use sp_engine::{Unsaved, World};
use sp_save::{Game, Record};

use crate::Result;

/// The fastest a player can choose, in days for each second.
const FASTEST: u32 = 1000;

/// When time stops by itself.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Stops {
    /// An election of the head of the country or of the parliament.
    elections: bool,
    /// Somebody new leads the country.
    leaders: bool,
    /// Who leads the country dies.
    deaths: bool,
    /// A crisis begins: a recession, a default, protests, an epidemic or a government that falls.
    crises: bool,
    /// Something happens to the character of the player.
    mine: bool,
    /// The day brings something to live. The calm days pass by themselves.
    #[serde(default)]
    scenes: bool,
    /// Only in this country. Without it, in any.
    country: Option<u32>,
}

#[derive(Debug, Default)]
struct Clock {
    /// Days for each second. Zero is stopped.
    speed: u32,
    /// Lives as fast as it can until this day.
    target: Option<Date>,
    stops: Stops,
    /// The event that stopped the time.
    stopped_by: Option<EventId>,
    /// The time stopped because this day has something to live.
    scene: bool,
    /// The thread must end.
    closing: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClockChange {
    speed: Option<u32>,
    advance: Option<Step>,
    stops: Option<Stops>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Step {
    Day,
    Week,
    Month,
    Year,
    Decade,
}

/// What the interface needs to know all the time. It is small and never waits for the world.
#[derive(Clone, Debug, Default)]
struct Pulse {
    day: Option<Date>,
    /// The latest events about whole countries, the newest first.
    news: VecDeque<EventId>,
    saved: Option<Date>,
    /// Why the last save failed.
    problem: Option<String>,
    /// Average time of a day, in microseconds.
    cost: u64,
}

const NEWS: usize = 12;

struct Shared {
    world: RwLock<World>,
    /// How many threads are waiting to look at the world. The days wait for them.
    waiting: AtomicUsize,
    clock: Mutex<Clock>,
    wake: Condvar,
    pulse: Mutex<Pulse>,
    /// The same file by another way, so nobody who reads waits for a save. It is closed before the game.
    record: Mutex<Record>,
    disk: Mutex<Game>,
    /// What was taken from the world and is still on its way to the disk. The record can always be read.
    writing: Mutex<VecDeque<Arc<Unsaved>>>,
    written: Condvar,
    /// The world on another day, for the history.
    past: RwLock<Option<World>>,
    /// The free world before its last change, to take it back. It is forgotten when a day passes or the game is saved.
    before: Mutex<Option<World>>,
    /// The copies that test an idea now, or the answer of the last ones.
    forecast: Mutex<Option<crate::horizon::Job>>,
}

pub struct Play {
    pub id: String,
    pub path: PathBuf,
    /// What does not change in the description of the game.
    pub about: Value,
    /// Nobody can go back and play again from a past day.
    pub forward: bool,
    shared: Arc<Shared>,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

fn hold<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A thread that stopped by mistake while holding this leaves simple values, which still make sense.
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Play {
    pub fn start(id: String, path: PathBuf, about: Value, forward: bool, game: Game, world: World) -> Result<Self> {
        let record = game.reader().map_err(|why| why.to_string())?;
        let today = world.today();
        let news = game.events_of_countries(EventId(i64::MAX as u64), NEWS as u32).unwrap_or_default();
        let shared = Arc::new(Shared {
            world: RwLock::new(world),
            waiting: AtomicUsize::new(0),
            clock: Mutex::default(),
            wake: Condvar::new(),
            pulse: Mutex::new(Pulse {
                day: Some(today),
                news: news.into_iter().map(|(id, _)| id).collect(),
                saved: Some(today),
                ..Pulse::default()
            }),
            record: Mutex::new(record),
            disk: Mutex::new(game),
            writing: Mutex::default(),
            written: Condvar::new(),
            past: RwLock::new(None),
            before: Mutex::default(),
            forecast: Mutex::default(),
        });
        let play = Self { id, path, about, forward, shared: shared.clone(), threads: Mutex::default() };
        let writer = {
            let (shared, about) = (shared.clone(), play.about.clone());
            std::thread::Builder::new().name("saves".into()).spawn(move || shared.write_saves(&about))
        };
        let days = std::thread::Builder::new().name("days".into()).stack_size(16 << 20).spawn(move || shared.live());
        hold(&play.threads).extend([writer, days].into_iter().flatten());
        Ok(play)
    }

    /// Looks at the world between two days.
    pub fn look<T>(&self, question: impl FnOnce(&World) -> T) -> Result<T> {
        self.shared.waiting.fetch_add(1, Ordering::SeqCst);
        let world = self.shared.world.read();
        self.shared.waiting.fetch_sub(1, Ordering::SeqCst);
        world
            .map(|world| question(&world))
            .map_err(|_| "The world stopped by mistake. Open the game again: nothing saved was lost.".into())
    }

    /// The player does something between two days.
    pub fn change<T>(&self, work: impl FnOnce(&mut World) -> T) -> Result<T> {
        self.shared.waiting.fetch_add(1, Ordering::SeqCst);
        let world = self.shared.world.write();
        self.shared.waiting.fetch_sub(1, Ordering::SeqCst);
        world
            .map(|mut world| work(&mut world))
            .map_err(|_| "The world stopped by mistake. Open the game again: nothing saved was lost.".into())
    }

    pub fn keep(&self, before: World) {
        *hold(&self.shared.before) = Some(before);
    }

    /// One idea is tried at a time: a new one stops the copies of the one before.
    pub fn set_forecast(&self, job: Option<crate::horizon::Job>) {
        let mut now = hold(&self.shared.forecast);
        if let Some(old) = now.take() {
            old.stop.store(true, Ordering::Relaxed);
        }
        *now = job;
    }

    pub fn forecast(&self) -> Option<crate::horizon::Job> {
        hold(&self.shared.forecast).clone()
    }

    pub fn can_undo(&self) -> bool {
        let day = self.look(World::today).ok();
        hold(&self.shared.before).as_ref().is_some_and(|world| Some(world.today()) == day)
    }

    /// Puts the world of before the last change in the place of this one.
    pub fn undo(&self) -> Result<bool> {
        if !self.can_undo() {
            return Ok(false);
        }
        let Some(before) = hold(&self.shared.before).take() else { return Ok(false) };
        self.change(|world| *world = before)?;
        Ok(true)
    }

    /// Looks at the day of the history that is open, or at today when there is none.
    pub fn look_back<T>(&self, question: impl FnOnce(&World) -> T) -> Result<T> {
        let past = self.shared.past.read().map_err(|_| "The history stopped by mistake.")?;
        match past.as_ref() {
            Some(world) => Ok(question(world)),
            None => self.look(question),
        }
    }

    /// Opens a past day. Living it again can take a few seconds, and the present goes on meanwhile.
    pub fn go_back(&self, day: Option<Date>) -> Result<Date> {
        let world = match day {
            None => None,
            Some(day) => {
                self.save()?;
                let near = self.shared.past.read().ok().and_then(|past| past.as_ref().map(World::today));
                if near == Some(day) {
                    return Ok(day);
                }
                Some(hold(&self.shared.disk).at(day).map_err(|why| why.to_string())?)
            }
        };
        let shown = match &world {
            Some(world) => world.today(),
            None => self.look(World::today)?,
        };
        *self.shared.past.write().map_err(|_| "The history stopped by mistake.")? = world;
        Ok(shown)
    }

    pub fn disk(&self) -> MutexGuard<'_, Game> {
        hold(&self.shared.disk)
    }

    pub fn record(&self) -> MutexGuard<'_, Record> {
        hold(&self.shared.record)
    }

    /// An event of the record, wherever it is now: in the world, on its way to the disk or on it.
    pub fn event(&self, id: EventId) -> Result<Option<Event>> {
        if let Some(event) =
            self.look(|world| world.log().iter().find(|(at, _)| *at == id).map(|(_, event)| event.clone()))?
        {
            return Ok(Some(event));
        }
        for unsaved in hold(&self.shared.writing).iter() {
            if let Some(event) = id.0.checked_sub(unsaved.first.0).and_then(|at| unsaved.events.get(at as usize)) {
                return Ok(Some(event.clone()));
            }
        }
        self.record().event(id).map_err(|why| why.to_string())
    }

    /// The latest events that pass, the newest first. `saved` asks the disk for the ones it has.
    pub fn latest(
        &self,
        limit: usize,
        passes: impl Fn(EventId, &Event) -> bool,
        saved: impl FnOnce(&Record) -> std::result::Result<Vec<(EventId, Event)>, sp_save::SaveError>,
    ) -> Result<Vec<(EventId, Event)>> {
        let mut found = self.look(|world| {
            world
                .log()
                .iter()
                .filter(|(id, event)| passes(*id, event))
                .map(|(id, e)| (id, e.clone()))
                .collect::<Vec<_>>()
        })?;
        for unsaved in hold(&self.shared.writing).iter() {
            let events =
                unsaved.events.iter().enumerate().map(|(at, event)| (EventId(unsaved.first.0 + at as u64), event));
            found.extend(events.filter(|(id, event)| passes(*id, event)).map(|(id, event)| (id, event.clone())));
        }
        if found.len() < limit {
            found.extend(saved(&self.record()).map_err(|why| why.to_string())?);
        }
        found.sort_by_key(|(id, _)| std::cmp::Reverse(*id));
        found.dedup_by_key(|(id, _)| *id);
        found.truncate(limit);
        Ok(found)
    }

    pub fn set_clock(&self, change: ClockChange) -> Result<Value> {
        let today = self.look(World::today)?;
        let mut clock = hold(&self.shared.clock);
        if let Some(stops) = change.stops {
            clock.stops = stops;
        }
        if let Some(speed) = change.speed {
            clock.speed = speed.min(FASTEST);
            clock.target = None;
            (clock.stopped_by, clock.scene) = (None, false);
        }
        if let Some(step) = change.advance {
            let (year, month, _) = today.parts();
            clock.target = Some(match step {
                Step::Day => today.plus_days(1),
                Step::Week => today.plus_days(7),
                // The first day of the next month: a month that is not always 30 days.
                Step::Month => {
                    if month == 12 { Date::new(year + 1, 1, 1) } else { Date::new(year, month + 1, 1) }.unwrap_or(today)
                }
                Step::Year => today.plus_years(1),
                Step::Decade => today.plus_years(10),
            });
            (clock.stopped_by, clock.scene) = (None, false);
        }
        drop(clock);
        self.shared.wake.notify_all();
        Ok(self.pulse())
    }

    pub fn pulse(&self) -> Value {
        let (speed, busy, stopped_by, scene) = {
            let clock = hold(&self.shared.clock);
            (clock.speed, clock.target.is_some(), clock.stopped_by, clock.scene)
        };
        let pulse = hold(&self.shared.pulse).clone();
        json!({
            "id": self.id, "mode": self.about["mode"], "day": pulse.day.map(Date::days), "speed": speed, "advancing": busy, "stoppedBy": stopped_by.map(|id| id.0), "scene": scene,
            "news": pulse.news.iter().map(|id| id.0).collect::<Vec<_>>(), "saved": pulse.saved.map(Date::days), "problem": pulse.problem,
            "cost": pulse.cost, "past": self.shared.past.read().ok().and_then(|past| past.as_ref().map(|world| world.today().days())),
        })
    }

    /// Saves now and waits for it.
    pub fn save(&self) -> Result<()> {
        self.shared.take_save(true)?;
        let mut writing = hold(&self.shared.writing);
        while !writing.is_empty() {
            writing = self.shared.written.wait(writing).unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(problem) = hold(&self.shared.pulse).problem.clone() {
                return Err(problem);
            }
        }
        Ok(())
    }

    /// Stops the time and saves. When the save fails the game goes on open, because it is the only copy of the last days.
    pub fn rest(&self) -> Result<()> {
        {
            let mut clock = hold(&self.shared.clock);
            (clock.speed, clock.target) = (0, None);
        }
        self.save()
    }

    fn end(&self) {
        self.set_forecast(None);
        hold(&self.shared.clock).closing = true;
        self.shared.wake.notify_all();
        self.shared.written.notify_all();
        for thread in hold(&self.threads).drain(..) {
            // A thread that stopped by mistake has nothing more to give.
            let _ = thread.join();
        }
    }
}

impl Drop for Play {
    fn drop(&mut self) {
        self.end();
    }
}

impl Shared {
    fn live(&self) {
        let mut next = Instant::now();
        loop {
            let (speed, stops, target) = {
                let mut clock = hold(&self.clock);
                loop {
                    if clock.closing {
                        return;
                    }
                    if clock.speed > 0 || clock.target.is_some() {
                        break;
                    }
                    clock = self.wake.wait(clock).unwrap_or_else(std::sync::PoisonError::into_inner);
                    next = Instant::now();
                }
                if clock.target.is_none() {
                    // The next day has its hour. A change of the clock wakes this thread before it.
                    let now = Instant::now();
                    if now < next {
                        drop(self.wake.wait_timeout(clock, next - now));
                        continue;
                    }
                }
                (clock.speed, clock.stops, clock.target)
            };
            self.let_them_look();
            let begin = Instant::now();
            let Ok(mut world) = self.world.write() else { return };
            let first = world.log().next();
            world.advance();
            let scene = stops.scenes && world.state().story.as_ref().is_some_and(|story| !story.cards.is_empty());
            let (today, stopped) = (world.today(), self.report(&world, first, stops, begin.elapsed()));
            drop(world);

            if today.is_due(Cadence::Monthly) && self.take_save(false).is_err() {
                return;
            }
            let mut clock = hold(&self.clock);
            if let Some(event) = stopped {
                (clock.speed, clock.target, clock.stopped_by) = (0, None, Some(event));
            } else if scene {
                (clock.speed, clock.target) = (0, None);
            } else if target.is_some() && clock.target == target && target.is_some_and(|target| today >= target) {
                clock.target = None;
            }
            clock.scene = scene;
            // Late days are not lived in a hurry afterwards.
            next = next.max(begin) + Duration::from_secs(1) / speed.max(1);
        }
    }

    /// Whoever asked something goes first. A screen waits for one day or for one copy, and never for both.
    fn let_them_look(&self) {
        while self.waiting.load(Ordering::SeqCst) > 0 {
            std::thread::sleep(Duration::from_micros(50));
        }
    }

    /// Tells what happened today and says whether time must stop.
    fn report(&self, world: &World, first: EventId, stops: Stops, cost: Duration) -> Option<EventId> {
        let mut stopped = None;
        let mut pulse = hold(&self.pulse);
        pulse.day = Some(world.today());
        let cost = u64::try_from(cost.as_micros()).unwrap_or(u64::MAX);
        pulse.cost = if pulse.cost == 0 { cost } else { (pulse.cost * 31 + cost) / 32 };
        for (event, id) in world.log().since(first).iter().zip(first.0..) {
            let id = EventId(id);
            if matches!(event.place, Place::Country(_)) && event.kind != EventKind::SceneLived {
                pulse.news.push_front(id);
                pulse.news.truncate(NEWS);
            }
            if stopped.is_none() && stops_time(world, event, stops) {
                stopped = Some(id);
            }
        }
        stopped
    }

    /// Takes what is not saved from the world and leaves it for the other thread to write.
    fn take_save(&self, always: bool) -> Result<()> {
        // What is on the disk cannot be taken back.
        *hold(&self.before) = None;
        let mut writing = hold(&self.writing);
        // The disk is slower than the days: wait instead of filling the memory.
        while writing.len() >= 2 {
            writing = self.written.wait(writing).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        self.let_them_look();
        let mut world = self.world.write().map_err(|_| "The world stopped by mistake.")?;
        let saved = hold(&self.pulse).saved;
        if always || saved != Some(world.today()) {
            writing.push_back(Arc::new(world.take_unsaved()));
        }
        drop(world);
        drop(writing);
        self.wake.notify_all();
        self.written.notify_all();
        Ok(())
    }

    fn write_saves(&self, about: &Value) {
        loop {
            let unsaved = {
                let mut writing = hold(&self.writing);
                loop {
                    if let Some(first) = writing.front() {
                        break first.clone();
                    }
                    if hold(&self.clock).closing {
                        return;
                    }
                    writing = self.written.wait(writing).unwrap_or_else(std::sync::PoisonError::into_inner);
                }
            };
            let about = self.world.read().map(|world| crate::library::describe(&world, about)).unwrap_or_default();
            let result = hold(&self.disk).write(&unsaved, &about);
            {
                let mut pulse = hold(&self.pulse);
                match &result {
                    Ok(()) => (pulse.saved, pulse.problem) = (Some(unsaved.day), None),
                    Err(why) => pulse.problem = Some(why.to_string()),
                }
            }
            if result.is_err() && !hold(&self.clock).closing {
                // The disk may be full: the days stay in memory, time stops, and it is tried again until it works.
                {
                    let mut clock = hold(&self.clock);
                    (clock.speed, clock.target) = (0, None);
                }
                self.written.notify_all();
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
            hold(&self.writing).pop_front();
            self.written.notify_all();
        }
    }
}

fn stops_time(world: &World, event: &Event, stops: Stops) -> bool {
    let me = world.state().people.player().map(|player| player.person);
    // What the player answered, or let go, is nothing new to them.
    if event.kind == EventKind::SceneLived {
        return false;
    }
    if stops.mine && event.people.iter().any(|&person| Some(person) == me) {
        return true;
    }
    let Place::Country(country) = event.place else { return false };
    if stops.country.is_some_and(|only| only != country.0) {
        return false;
    }
    let has = |what: EffectKind, passes: fn(i64) -> bool| {
        event.effects.iter().any(|Effect { what: this, amount }| *this == what && passes(*amount))
    };
    match event.kind {
        EventKind::ElectionHeld => stops.elections && has(EffectKind::Tier, |tier| tier < 2),
        EventKind::TookOffice => stops.leaders && has(EffectKind::Vacancy, |_| true),
        EventKind::PersonDied => stops.deaths,
        // Some minutes to answer. No setting can hide it.
        EventKind::ScreenLit | EventKind::FireFell => true,
        EventKind::RecessionBegan
        | EventKind::DebtDefaulted
        | EventKind::BanksRescued
        | EventKind::InflationSurged
        | EventKind::ProtestsBegan
        | EventKind::GovernmentFell
        | EventKind::EpidemicBegan => stops.crises,
        _ => false,
    }
}
