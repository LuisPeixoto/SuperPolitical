//! The state of a game and the order in which the systems work each day.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rayon::prelude::*;
use sp_ages::Ages;
use sp_core::codec;
use sp_core::codec::{DecodeError, Fingerprint, decode, encode};
use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, Effect, EffectKind, Event, EventId, EventKind, EventLog, LocalityId, Memory,
    MunicipalityId, News, ONE, PersonId, Place, Random, Seed, Topic, apportion, ratio, scale,
};
use sp_culture::{Culture, Custom};
use sp_economy::{Area, Around, Companies, Economy, Links, Outside, Sector};
use sp_elections::{Elections, Order as Consequence, Step};
use sp_geo::{Field, Geography};
use sp_geopolitics::{Affairs, Duty, Move};
use sp_government::law::Floor;
use sp_government::{Act, Governments, Parliament, Refusal, Scene, View, rules};
use sp_institutions::{Hands, Institutions, Measure};
use sp_lives::{Deed, Lives, step::After};
use sp_markets::{Markets, Start, Venture};
use sp_people::{AGES, GROUPS, Local, NewPlayer, People, Population};
use sp_planet::{Order as PlanetOrder, Planet};
use sp_politics::Offices;
use sp_politics::office::Today;
use sp_progress::{Plan, Progress};
use sp_regimes::{Duty as Turn, Order as RegimeOrder, Regimes};
use sp_society::society::Purses;
use sp_society::{Conditions, Ground, Service, Society, services};
use sp_story::book::When;
use sp_story::families::Market;
use sp_story::{Hands as Stage, Sight, Story, Tale};
use sp_supply::{Order as SupplyOrder, Supply};
use sp_war::{Duty as Fate, Order as WarOrder, War};

use crate::counsel::{self, Advice, Ask};
use crate::indicators;
use crate::legacy;
use crate::sandbox;
use crate::sandbox::Tool;
use crate::scenario::Quest;
use crate::seats::{Pact, Seats};
use crate::statistics::{Line, Series, Statistics};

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
    pub economy: Economy,
    pub companies: Companies,
    pub society: Society,
    /// The last event of each topic in each country, where the next ones find their causes.
    pub memory: Memory,
    pub statistics: Statistics,
    pub governments: Governments,
    pub elections: Elections,
    pub affairs: Affairs,
    pub lives: Lives,
    pub institutions: Institutions,
    pub progress: Progress,
    pub culture: Culture,
    pub markets: Markets,
    /// What advisers said, the newest first.
    pub counsel: Vec<Advice>,
    /// How many times the hand of the player changed the world, when it is a free one.
    pub free: Option<u32>,
    /// Everything the player decided, to live any day again as it was.
    pub orders: Vec<Order>,
    /// Who else plays in this world.
    pub seats: Seats,
    /// What the scenario of this world asks to reach.
    pub quest: Option<Quest>,
    /// The days of who plays: the people around them and the scenes they live.
    pub story: Option<Story>,
    /// The ones of who is not in the place now, by their seat. They are at the end of the state, and not in the seats, so that a game of version 1.0
    /// opens as it is with nothing after what it had.
    pub stories: Vec<Option<Story>>,
    /// From the field to the table, in every country. Empty in a game of version 1.0 until the first month.
    pub supply: Supply,
    /// What each country remembers, and what it stops finding strange.
    pub ages: Ages,
    /// The rules of each country, who holds them up and what is on its way to change them.
    pub regimes: Regimes,
    /// The war of each country that somebody plays, as it is seen from the table.
    pub war: War,
    /// Signs, projects of decades, tables, secrets and what belongs to one country only.
    pub planet: Planet,
    /// The text of the scenes that were added to this game, so that it opens anywhere.
    pub packs: Vec<String>,
}

codec!(State {
    population,
    people,
    offices,
    economy,
    companies,
    society,
    memory,
    statistics,
    governments,
    elections,
    affairs,
    lives,
    institutions,
    progress,
    culture,
    markets,
    counsel,
    free,
    orders,
    seats,
    quest,
    story,
    stories,
    supply,
    ages,
    regimes,
    war,
    planet,
    packs
});

/// Something the player did, as they asked for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub day: Date,
    /// Who asked for it, in a world of several people.
    pub seat: u32,
    pub act: String,
}

codec!(Order { day, seat, act });

/// What comes from the geography or from the state and would only take space in a game.
struct Derived {
    links: Links,
    ground: Ground,
    /// Of each country, how many of the people of 15 to 64 want to work, in millionths.
    willing: Vec<i64>,
}

/// What life in each town changes in the people of the month, one column for each thing.
#[derive(Default)]
struct Columns {
    births: Vec<u16>,
    deaths: Vec<u16>,
    school: Vec<u16>,
    development: Vec<u16>,
    quality: Vec<u16>,
}

impl Columns {
    fn of(society: &Society) -> Self {
        let column = |of: fn(&sp_society::society::Town) -> u16| society.towns.par_iter().map(of).collect();
        Self {
            births: column(|town| town.births),
            deaths: column(|town| town.deaths),
            school: column(|town| town.school),
            development: column(|town| town.development),
            quality: column(|town| services::quality(&town.offer)),
        }
    }
}

impl Derived {
    fn new(geography: &Geography) -> Self {
        let willing = geography
            .country_ids()
            .map(|id| {
                let towns = geography.municipalities_of(id);
                // Who works, and who looks for work, in the proportion that was published.
                let force = geography.total(towns.clone(), Field::LabourForce);
                let idle = ratio(geography.total(towns, Field::Unemployed), force).clamp(0, 600_000);
                let working = i64::from(geography.country(id).vital.working) * 1000;
                scale(working, ONE, ONE - idle).clamp(200_000, 985_000)
            })
            .collect();
        Self { links: Links::new(geography), ground: Ground::new(geography), willing }
    }
}

pub struct World {
    geography: Arc<Geography>,
    package: Fingerprint,
    seed: Seed,
    start: Date,
    today: Date,
    state: State,
    derived: Arc<Derived>,
    columns: Columns,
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
    /// The month of the economy, of the society and of what they write down.
    pub economy: Duration,
    pub society: Duration,
    pub government: Duration,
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
        let derived = Arc::new(Derived::new(&geography));
        let mut people = People::default();
        let offices = Offices::new(
            &mut Today {
                geography: &geography,
                people: &mut people,
                log: &mut log,
                seed,
                day: start,
                approval: &|_| 450_000,
                streets: &|_| None,
                chosen: &|_| None,
                suspended: &|_| false,
            },
            BEGAN,
        );
        // Two ways to begin are not offices.
        let way = player.as_ref().and_then(way_of);
        let office = player.as_ref().and_then(|player| player.office.clone().map(|office| (office, player.home)));
        let person = player.map(|player| people.play(&geography, player, BEGAN));
        let population = Population::new(&geography);
        let mut world =
            Self::found(geography, package, derived, (seed, start, start), population, people, offices, log);
        if let Some(person) = person {
            world.settle(person, office, way);
        }
        world
    }

    /// Lends everything a scene of the player can touch. Without a player there is no story.
    pub fn with_story<T>(&mut self, work: impl FnOnce(&mut Option<Story>, &mut Stage<'_, '_>) -> T) -> T {
        let mut story = self.state.story.take();
        if let Some(story) = story.as_mut().filter(|story| story.packs.len() != self.state.packs.len()) {
            story.packs = self.state.packs.iter().map(|text| sp_story::packs::tag(text)).collect();
        }
        let done = self.with_lives(|lives, elections, governments, scene| {
            work(&mut story, &mut Stage { world: scene, lives, elections, governments })
        });
        self.state.story = story;
        done
    }

    /// What a scene looks at before it happens.
    pub fn sight(&self) -> Sight<'_> {
        Sight {
            geography: &self.geography,
            people: &self.state.people,
            me: self.state.governments.me.as_ref(),
            day: self.today,
            seed: self.seed,
        }
    }

    /// Whether what a text of a scene asks for is true now, with these people.
    pub fn scene_allows(&self, when: &When, cast: &[(String, PersonId)]) -> bool {
        self.state.story.as_ref().is_some_and(|story| story.holds(&self.sight(), when, cast))
    }

    /// The player lives a part of their day.
    pub fn live_scene(&mut self, tale: &Tale) -> Result<EventId, Refusal> {
        let event = self.with_story(|story, stage| match story {
            Some(story) => story.act(stage, tale),
            None => Err(Refusal::Gone),
        })?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(tale).unwrap_or_default(),
        });
        Ok(event)
    }

    /// Somebody who plays arrives in a world that was already there.
    pub(crate) fn bring(&mut self, player: NewPlayer) {
        let way = way_of(&player);
        let office = player.office.clone().map(|office| (office, player.home));
        let person = self.state.people.play(&self.geography, player, BEGAN);
        self.settle(person, office, way);
        self.with_lives(|lives, _, governments, scene| lives.begin(scene, governments, BEGAN));
    }

    /// The first day of who plays: their office, their name in politics and their work.
    fn settle(&mut self, person: PersonId, office: Option<(String, MunicipalityId)>, way: Option<Start>) {
        if let Some((office, home)) = office {
            self.start_in_office(person, &office, home);
        }
        self.with_elections(|elections, governments, scene| {
            let home = scene.people.player().map_or(MunicipalityId(0), |player| player.home);
            elections.begin(scene, governments, person, home);
        });
        if let Some(way) = way {
            let name = self.state.people.name(&self.geography, person);
            let family = name.rsplit(' ').next().unwrap_or(&name).to_owned();
            self.with_lives(|lives, _, governments, scene| lives.begin(scene, governments, BEGAN));
            self.with_markets(|markets, _, hands| markets.begin(hands, way, family, BEGAN));
        }
        self.with_story(|story, stage| *story = Story::begin(stage, BEGAN));
    }

    /// The player begins with an office: the one of the city, of the region or of the country where they were born.
    fn start_in_office(&mut self, person: PersonId, office: &str, home: MunicipalityId) {
        let geography = self.geography.clone();
        let Some(rule) = rules().office(office) else { return };
        let place = match rule.level {
            sp_government::Level::Nation => Place::Country(geography.country_of(home)),
            sp_government::Level::Region => Place::Region(geography.municipalities.regions[home.index()]),
            sp_government::Level::Town => Place::Municipality(home),
        };
        if rule.powers.contains(&sp_government::Power::Sanction) {
            let State { people, offices, .. } = &mut self.state;
            let mut today = Today {
                geography: &geography,
                people,
                log: &mut self.log,
                seed: self.seed,
                day: self.today,
                approval: &|_| 450_000,
                streets: &|_| None,
                chosen: &|_| None,
                suspended: &|_| false,
            };
            offices.install(&mut today, place, person, BEGAN);
        }
        self.with_governments(|governments, scene| governments.take_office(scene, person, office, place, BEGAN));
    }

    /// Everything a vote or a government looks at.
    pub fn view(&self) -> View<'_> {
        let State { population, people, offices, economy, society, .. } = &self.state;
        View {
            geography: &self.geography,
            population,
            people,
            offices,
            economy,
            society,
            seed: self.seed,
            day: self.today,
        }
    }

    fn with_governments<T>(&mut self, work: impl FnOnce(&mut Governments, &mut Scene<'_>) -> T) -> T {
        self.with_elections(|_, governments, scene| work(governments, scene))
    }

    /// Makes this world a free one, where the player changes what they want.
    pub fn set_free(&mut self) {
        self.state.free = Some(0);
    }

    /// The hand of the player changes the world. Only a free one lets it.
    pub fn shape(&mut self, tool: &Tool) -> Result<EventId, Refusal> {
        let changes = self.state.free.ok_or(Refusal::NotYourPower)?;
        let event = sandbox::apply(self, tool)?;
        self.state.free = Some(changes + 1);
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(tool).unwrap_or_default(),
        });
        Ok(event)
    }

    /// Somebody else begins to govern a country, because of a coup, a war or the hand of the player.
    pub(crate) fn replace_head(&mut self, country: CountryId, person: Option<PersonId>, cause: EventId) {
        let geography = self.geography.clone();
        let before = self.log.next();
        let State { people, offices, .. } = &mut self.state;
        let mut today = Today {
            geography: &geography,
            people,
            log: &mut self.log,
            seed: self.seed,
            day: self.today,
            approval: &|_| 450_000,
            streets: &|_| None,
            chosen: &|_| None,
            suspended: &|_| false,
        };
        match person {
            Some(person) => offices.install(&mut today, Place::Country(country), person, cause),
            None => offices.fall(&mut today, country, cause),
        }
        self.remember_from(before);
    }

    /// Somebody dies today because of something, and who comes after takes their place.
    pub(crate) fn end_of(&mut self, person: PersonId, cause: EventId) {
        let age = self.state.people.age(person, self.today);
        self.state.people.end(person, self.today);
        let place = self.state.offices.post(&self.geography, person);
        let country = self.state.people.country(person);
        let event = self.log.record(Event {
            day: self.today,
            kind: EventKind::PersonDied,
            place: place.unwrap_or(Place::Country(country)),
            people: vec![person],
            causes: vec![cause],
            effects: vec![Effect { what: EffectKind::Age, amount: i64::from(age) }],
        });
        if let Some(place) = place {
            self.empty_office(place, event);
        }
        if self.state.people.player().is_some_and(|player| player.person == person) {
            self.end_life(0);
        }
    }

    pub(crate) fn empty_office(&mut self, place: Place, cause: EventId) {
        let geography = self.geography.clone();
        let before = self.log.next();
        let State { people, offices, .. } = &mut self.state;
        let mut today = Today {
            geography: &geography,
            people,
            log: &mut self.log,
            seed: self.seed,
            day: self.today,
            approval: &|_| 450_000,
            streets: &|_| None,
            chosen: &|_| None,
            suspended: &|_| false,
        };
        offices.vacate(&mut today, place, cause);
        self.remember_from(before);
    }

    /// Lends everything that happens between countries, with all that a government can touch.
    pub fn with_affairs<T>(&mut self, work: impl FnOnce(&mut Affairs, &mut Governments, &mut Scene<'_>) -> T) -> T {
        let State { population, people, offices, economy, companies, society, memory, governments, affairs, .. } =
            &mut self.state;
        let mut scene = Scene {
            rules: rules(),
            geography: &self.geography,
            population,
            people,
            offices,
            economy,
            companies,
            society,
            log: &mut self.log,
            memory,
            seed: self.seed,
            day: self.today,
        };
        work(affairs, governments, &mut scene)
    }

    /// Lends everything about people, with what they do in governments and in elections.
    pub fn with_lives<T>(
        &mut self,
        work: impl FnOnce(&mut Lives, &mut Elections, &mut Governments, &mut Scene<'_>) -> T,
    ) -> T {
        let State {
            population,
            people,
            offices,
            economy,
            companies,
            society,
            memory,
            governments,
            elections,
            lives,
            ..
        } = &mut self.state;
        let mut scene = Scene {
            rules: rules(),
            geography: &self.geography,
            population,
            people,
            offices,
            economy,
            companies,
            society,
            log: &mut self.log,
            memory,
            seed: self.seed,
            day: self.today,
        };
        work(lives, elections, governments, &mut scene)
    }

    /// Lends everything there is, with what the offices have to do after.
    pub fn with_institutions<T>(&mut self, work: impl FnOnce(&mut Institutions, &mut Hands<'_, '_>) -> T) -> T {
        let State {
            population,
            people,
            offices,
            economy,
            companies,
            society,
            memory,
            governments,
            elections,
            affairs,
            lives,
            institutions,
            ..
        } = &mut self.state;
        let mut scene = Scene {
            rules: rules(),
            geography: &self.geography,
            population,
            people,
            offices,
            economy,
            companies,
            society,
            log: &mut self.log,
            memory,
            seed: self.seed,
            day: self.today,
        };
        let mut hands = Hands { scene: &mut scene, governments, elections, affairs, lives, duties: Vec::new() };
        let done = work(institutions, &mut hands);
        let duties = hands.duties;
        for duty in duties {
            self.serve(duty);
        }
        done
    }

    /// Lends science and nature, with everything they touch.
    pub fn with_progress<T>(&mut self, work: impl FnOnce(&mut Progress, &mut Hands<'_, '_>) -> T) -> T {
        let mut progress = std::mem::take(&mut self.state.progress);
        let done = self.with_institutions(|_, hands| work(&mut progress, hands));
        self.state.progress = progress;
        done
    }

    /// Lends life outside politics, with everything it touches.
    pub fn with_culture<T>(&mut self, work: impl FnOnce(&mut Culture, &mut Hands<'_, '_>) -> T) -> T {
        let mut culture = std::mem::take(&mut self.state.culture);
        let done = self.with_institutions(|_, hands| work(&mut culture, hands));
        self.state.culture = culture;
        done
    }

    /// Lends the markets, with institutions that watch who buys what.
    pub fn with_markets<T>(
        &mut self,
        work: impl FnOnce(&mut Markets, &mut Institutions, &mut Hands<'_, '_>) -> T,
    ) -> T {
        let mut markets = std::mem::take(&mut self.state.markets);
        let done = self.with_institutions(|institutions, hands| work(&mut markets, institutions, hands));
        self.state.markets = markets;
        done
    }

    pub(crate) fn counsel_mut(&mut self) -> &mut Vec<Advice> {
        &mut self.state.counsel
    }

    /// The player asks an adviser what something will be.
    pub fn ask_adviser(&mut self, ask: &Ask) -> Result<EventId, Refusal> {
        let event = counsel::ask(self, ask)?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(ask).unwrap_or_default(),
        });
        Ok(event)
    }

    /// The player buys, sells, builds or negotiates something.
    pub fn venture(&mut self, venture: &Venture) -> Result<EventId, Refusal> {
        let event = self.with_markets(|markets, institutions, hands| markets.act(institutions, hands, venture))?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(venture).unwrap_or_default(),
        });
        Ok(event)
    }

    /// The player decides something about science, nature or a disease.
    pub fn plan(&mut self, plan: &Plan) -> Result<EventId, Refusal> {
        let event = self.with_progress(|progress, hands| progress.act(hands, plan))?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(plan).unwrap_or_default(),
        });
        Ok(event)
    }

    /// The player decides something about visitors, culture, sport or faith.
    pub fn custom(&mut self, custom: &Custom) -> Result<EventId, Refusal> {
        let event = self.with_culture(|culture, hands| culture.act(hands, custom))?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(custom).unwrap_or_default(),
        });
        Ok(event)
    }

    /// What a court, a parliament or a count of votes asks from the offices.
    fn serve(&mut self, duty: sp_institutions::Duty) {
        match duty {
            sp_institutions::Duty::Fall(country, event) => {
                self.leave_office(Place::Country(country));
                self.replace_head(country, None, event);
            }
            sp_institutions::Duty::Vacate(place, event) => {
                self.leave_office(place);
                self.empty_office(place, event);
            }
            sp_institutions::Duty::Elect(place, person) => self.state.offices.elect(&self.geography, place, person),
        }
    }

    /// The player does not govern any more what they lost today.
    fn leave_office(&mut self, place: Place) {
        if self.state.governments.me.as_ref().is_some_and(|me| me.place == place && me.governs(rules())) {
            self.state.governments.me = None;
        }
    }

    /// The player does something about a case, a court, the network, a group or a secret.
    pub fn measure(&mut self, measure: &Measure) -> Result<EventId, Refusal> {
        let event = self.with_institutions(|institutions, hands| institutions.act(hands, measure))?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(measure).unwrap_or_default(),
        });
        Ok(event)
    }

    /// The player does something with their own life, or with the people around them.
    pub fn live_on(&mut self, deed: &Deed) -> Result<EventId, Refusal> {
        // A fight can go on from the other side: the rival, or whoever drove the car for twenty years.
        let others = self.others();
        let other = match *deed {
            Deed::GoOn { person } if others.iter().any(|(one, _)| one.0 == person) => Some(PersonId(person)),
            _ => None,
        };
        let (event, after) = match other.zip(self.state.lives.past.last().map(|past| past.event)) {
            Some((person, event)) => (event, After::GoOn(person)),
            None => {
                self.with_lives(|lives, elections, governments, scene| lives.act(scene, governments, elections, deed))?
            }
        };
        let event = match after {
            After::Nothing => event,
            After::Judge => self.end_life(1),
            After::GoOn(person) => {
                let event = self.go_on_as(person, event);
                self.with_story(|story, stage| *story = Story::begin(stage, event));
                event
            }
            After::Watch => {
                self.state.elections.career = None;
                self.state.lives.waiting = false;
                self.state.lives.work = None;
                self.state.story = None;
                event
            }
        };
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(deed).unwrap_or_default(),
        });
        Ok(event)
    }

    /// Who can go on with this world without being of the family or of the government: the rival (3) and the aide (4).
    pub fn others(&self) -> Vec<(PersonId, u8)> {
        let Some(story) = self.state.story.as_ref().filter(|_| self.state.lives.waiting) else { return Vec::new() };
        let of = |key: &str, kind: u8| story.bond(key).map(|bond| (bond.person, kind));
        let able =
            |one: &(PersonId, u8)| self.state.people.is_alive(one.0) && self.state.people.age(one.0, self.today) >= 18;
        [of("rival", 3), of("aide", 4)].into_iter().flatten().filter(able).collect()
    }

    /// The life of the player ends, by death (0) or by choice (1), and history says what it was.
    fn end_life(&mut self, how: u8) -> EventId {
        let Some(mut past) = legacy::judge(self, how) else { return BEGAN };
        // Who leaves by choice leaves the office too.
        if let Some(me) = self.state.governments.me.take().filter(|me| me.governs(rules())) {
            self.follow(&[Consequence::Vacate(me.place)]);
        }
        let origin = self.state.people.origin(past.person);
        let country = self.state.people.country(past.person);
        let cause = self.state.memory.of(Some(country), Topic::Government);
        let State { memory, lives, .. } = &mut self.state;
        past.event = News::of(EventKind::LegacyWritten, country)
            .because(Because::Event(origin))
            .because(Because::Event(cause))
            .person(past.person)
            .with(EffectKind::Score, past.score.into())
            .with(EffectKind::Topic, past.title.into())
            .write(&mut self.log, memory, self.today);
        lives.past.push(past);
        lives.waiting = true;
        past.event
    }

    /// The player goes on as somebody who was already there.
    fn go_on_as(&mut self, person: PersonId, cause: EventId) -> EventId {
        let geography = self.geography.clone();
        let mortal = self.state.people.player().is_none_or(|player| player.mortal);
        let before = self.state.elections.career.take();
        let post = self.state.offices.post(&geography, person);
        // They live where they govern, or where the family lives.
        let home = match (post, &before) {
            (Some(Place::Municipality(town)), _) => town,
            (Some(Place::Region(region)), _) => geography
                .municipalities_of_region(region)
                .max_by_key(|&town| {
                    (self.state.population.of(MunicipalityId::from_index(town)), std::cmp::Reverse(town))
                })
                .map_or(MunicipalityId(0), MunicipalityId::from_index),
            (_, Some(career)) => career.home,
            _ => MunicipalityId(0),
        };
        self.state.people.go_on_as(&geography, self.seed, person, home, mortal);
        let kin = before.as_ref().is_some_and(|career| {
            self.state
                .lives
                .kin(career.person)
                .is_some_and(|kin| kin.children.contains(&person) || kin.partner == Some(person))
        });
        let country = self.state.people.country(person);
        self.with_lives(|lives, elections, governments, scene| {
            governments.me = None;
            if let Some(place) = post {
                let office = match place {
                    Place::Country(_) => "head",
                    Place::Region(_) => "governor",
                    _ => "mayor",
                };
                governments.take_office(scene, person, office, place, cause);
            }
            elections.begin(scene, governments, person, home);
            if let (Some(career), Some(before)) = (&mut elections.career, &before) {
                // A name opens doors, and closes some.
                let share = if kin { 62 } else { 38 };
                if before.regions.len() == career.regions.len() {
                    for (own, old) in career.regions.iter_mut().zip(&before.regions) {
                        *own = (*own).max((i32::from(*old) * share / 100) as i16);
                    }
                }
                career.town = career.town.max((i32::from(before.town) * share / 100) as i16);
                for (own, old) in career.opinion.iter_mut().zip(before.opinion) {
                    *own = old / 2;
                }
                career.party = career.party.or(before.party);
                if kin {
                    // The state keeps a part of what is inherited.
                    career.savings += before.savings.max(0) * 85 / 100;
                    career.founded.clone_from(&before.founded);
                }
            }
            lives.begin(scene, governments, cause);
            scene.write(
                News::of(EventKind::WentOn, country)
                    .because(Because::Event(cause))
                    .person(person)
                    .with(EffectKind::Choice, i64::from(kin)),
            )
        })
    }

    /// The player does something with another country, with the forces or with the energy of theirs.
    pub fn deal(&mut self, step: &Move) -> Result<EventId, Refusal> {
        let (event, duties) = self.with_affairs(|affairs, governments, scene| affairs.act(scene, governments, step))?;
        self.obey(&duties);
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(step).unwrap_or_default(),
        });
        Ok(event)
    }

    /// What a coup or a war asks from the offices.
    fn obey(&mut self, duties: &[Duty]) {
        for &Duty::Fall(country, event) in duties {
            let before = self.log.next();
            let State { people, offices, .. } = &mut self.state;
            let mut today = Today {
                geography: &self.geography,
                people,
                log: &mut self.log,
                seed: self.seed,
                day: self.today,
                approval: &|_| 450_000,
                streets: &|_| None,
                chosen: &|_| None,
                suspended: &|_| false,
            };
            offices.fall(&mut today, country, event);
            self.remember_from(before);
        }
    }

    /// Lends everything a government, or somebody who wants to be one, can see and touch.
    pub fn with_elections<T>(&mut self, work: impl FnOnce(&mut Elections, &mut Governments, &mut Scene<'_>) -> T) -> T {
        let State { population, people, offices, economy, companies, society, memory, governments, elections, .. } =
            &mut self.state;
        let mut scene = Scene {
            rules: rules(),
            geography: &self.geography,
            population,
            people,
            offices,
            economy,
            companies,
            society,
            log: &mut self.log,
            memory,
            seed: self.seed,
            day: self.today,
        };
        work(elections, governments, &mut scene)
    }

    /// The player decides something. What the office cannot do is refused and nothing changes.
    pub fn act(&mut self, act: &Act) -> Result<EventId, Refusal> {
        let event = self.with_governments(|governments, scene| governments.act(scene, act))?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(act).unwrap_or_default(),
        });
        Ok(event)
    }

    /// The player does something for a campaign, a party or a cause.
    pub fn step(&mut self, step: &Step) -> Result<EventId, Refusal> {
        let (event, orders) =
            self.with_elections(|elections, governments, scene| elections.step(scene, governments, step))?;
        self.follow(&orders);
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(step).unwrap_or_default(),
        });
        Ok(event)
    }

    /// What a vote or a step asks from the offices.
    fn follow(&mut self, orders: &[Consequence]) {
        for order in orders {
            match *order {
                Consequence::Elect(place, person) => self.state.offices.elect(&self.geography, place, person),
                Consequence::Vacate(place) => {
                    let country = match place {
                        Place::Region(id) => self.geography.regions[id.index()].country,
                        Place::Municipality(id) => self.geography.country_of(id),
                        Place::Country(id) => id,
                        _ => continue,
                    };
                    let State { people, offices, memory, .. } = &mut self.state;
                    let cause = memory.of(Some(country), Topic::Votes);
                    let mut today = Today {
                        geography: &self.geography,
                        people,
                        log: &mut self.log,
                        seed: self.seed,
                        day: self.today,
                        approval: &|_| 450_000,
                        streets: &|_| None,
                        chosen: &|_| None,
                        suspended: &|_| false,
                    };
                    offices.vacate(&mut today, place, cause);
                }
            }
        }
    }

    /// What the members of a room look at when they vote today.
    pub fn floor<'a>(&self, parliament: &'a Parliament, country: CountryId) -> Floor<'a> {
        let climate = &self.state.society.climates[country.index()];
        Floor {
            rules: rules(),
            parliament,
            seed: self.seed,
            country,
            day: self.today,
            approval: climate.approval,
            sizes: climate.sizes,
        }
    }

    /// How many people approve who governs a place, in millionths.
    pub fn approval_of(&self, place: Place) -> i64 {
        let State { society, population, people, offices, .. } = &self.state;
        let country = match place {
            Place::Country(id) => return society.climates[id.index()].approval,
            Place::Region(id) => self.geography.regions[id.index()].country,
            Place::Municipality(id) => self.geography.country_of(id),
            Place::World | Place::Locality(_) => return 0,
        };
        let towns = match place {
            Place::Region(id) => self.geography.municipalities_of_region(id),
            Place::Municipality(id) => id.index()..id.index() + 1,
            _ => 0..0,
        };
        let (months, charm) = offices.holder(&self.geography, place).map_or((24, 50), |(person, since, _)| {
            let charm = people.traits(&self.geography, self.seed, person).nature[4];
            (i64::from(self.today.days() - since.days()) / 30, i64::from(charm))
        });
        society.approval_of(population, towns, country, months, charm)
    }

    /// Whether the player could do something now.
    pub fn may(&mut self, act: &Act) -> Result<(), Refusal> {
        self.with_governments(|governments, scene| governments.may(scene, act))
    }

    /// Does one written order again. Each kind has its own tag, so only one of them can read it.
    fn again(&mut self, act: &str) -> Option<Result<(), Refusal>> {
        macro_rules! first {
            ($($kind:ty => $does:ident),+ $(,)?) => {
                $(if let Ok(order) = serde_json::from_str::<$kind>(act) {
                    return Some(self.$does(&order).map(|_| ()));
                })+
            };
        }
        first!(
            Act => act,
            Step => step,
            Move => deal,
            Deed => live_on,
            Tool => shape,
            Measure => measure,
            Plan => plan,
            Venture => venture,
            Custom => custom,
            Pact => agree,
            Tale => live_scene,
            SupplyOrder => provide,
            RegimeOrder => rule,
            WarOrder => command,
            PlanetOrder => decide_far,
            Ask => ask_adviser,
        );
        None
    }

    /// Does again what the player did on this day, from a list that may have more of them. Used when the past is lived again.
    pub fn repeat(&mut self, orders: &[Order]) {
        while let Some(order) = orders.get(self.state.orders.len()).filter(|order| order.day == self.today) {
            self.sit(order.seat as usize);
            let done = self.again(&order.act);
            if !matches!(done, Some(Ok(()))) {
                break;
            }
        }
    }

    /// Everything that starts together: money, companies, services and what is written down about them.
    #[expect(clippy::too_many_arguments, reason = "it is the whole world")]
    fn found(
        geography: Arc<Geography>,
        package: Fingerprint,
        derived: Arc<Derived>,
        (seed, start, today): (Seed, Date, Date),
        population: Population,
        mut people: People,
        offices: Offices,
        log: EventLog,
    ) -> Self {
        let (economy, society) = begin(&geography, &derived, &population, &people, &offices, seed, today);
        let columns = Columns::of(&society);
        let statistics = Statistics::new(geography.countries.len());
        let companies =
            Companies::new(&geography, &derived.links, &economy.nations, seed, today, &mut |country, random| {
                let person = people.invent(&geography, country, (38, 78), today, BEGAN, random);
                (person, people.name_parts(person).1)
            });
        let memory = Memory::new(geography.countries.len(), BEGAN);
        let governments = Governments {
            nations: Vec::new(),
            local: sp_government::state::Local::new(&geography, rules()),
            local_bills: Vec::new(),
            me: None,
            guests: Vec::new(),
            decisions: Vec::new(),
        };
        let affairs = Affairs {
            ties: sp_geopolitics::ties::Ties::new(&geography),
            postures: Vec::new(),
            treaties: Vec::new(),
            loans: Vec::new(),
            blocs: Vec::new(),
            motions: Vec::new(),
            disputes: Vec::new(),
            conflicts: Vec::new(),
            missions: Vec::new(),
            controls: Vec::new(),
            changes: Vec::new(),
            desk: None,
            next: 0,
        };
        let state = State {
            affairs,
            lives: Lives::default(),
            institutions: Institutions::default(),
            progress: Progress::default(),
            culture: Culture::default(),
            markets: Markets::default(),
            counsel: Vec::new(),
            free: None,
            seats: Seats::default(),
            quest: None,
            story: None,
            stories: Vec::new(),
            supply: Supply::default(),
            ages: Ages::default(),
            regimes: Regimes::default(),
            war: War::default(),
            planet: Planet::default(),
            packs: Vec::new(),
            population,
            people,
            offices,
            economy,
            companies,
            society,
            memory,
            statistics,
            governments,
            elections: Elections::default(),
            orders: Vec::new(),
        };
        let mut world =
            Self { geography, package, seed, start, today, state, derived, columns, log, spent: Spent::default() };
        let governments = world.with_governments(|_, scene| Governments::new(scene, BEGAN));
        world.state.governments = governments;
        let derived = world.derived.clone();
        let affairs = world.with_affairs(|_, _, scene| Affairs::new(scene, &derived.links));
        world.state.affairs = affairs;
        let lives = world.with_lives(|_, _, governments, scene| Lives::new(scene, governments, BEGAN));
        world.state.lives = lives;
        let institutions = world.with_institutions(|_, hands| Institutions::new(hands, BEGAN));
        world.state.institutions = institutions;
        let progress = world.with_progress(|_, hands| Progress::new(hands));
        world.state.progress = progress;
        let culture = world.with_culture(|_, hands| Culture::new(hands));
        world.state.culture = culture;
        let markets = world.with_markets(|_, _, hands| Markets::new(hands));
        world.state.markets = markets;
        world.name_bankers();
        world.write_down();
        world
    }

    /// Goes on with a world of an older version, whose people and offices are the ones it had.
    pub(crate) fn go_on(
        geography: Arc<Geography>,
        package: Fingerprint,
        (seed, start, today, next): (Seed, Date, Date, EventId),
        population: Population,
        people: People,
        mut offices: Offices,
    ) -> Result<Self, WorldError> {
        check_dates(start, today)?;
        check_people(&geography, &population, &people, &offices, today, next)?;
        offices.link();
        let derived = Arc::new(Derived::new(&geography));
        let log = EventLog::starting_at(next);
        Ok(Self::found(geography, package, derived, (seed, start, today), population, people, offices, log))
    }

    /// Goes to the next day. The systems always work in this order; each one sees what the ones before left in the record today.
    pub fn advance(&mut self) {
        // The world is always lived with the first person in the place, so that who looked at it last does not change it.
        let back = self.state.seats.now as usize;
        self.sit(0);
        self.today = self.today.plus_days(1);
        let (geography, seed, day) = (&*self.geography, self.seed, self.today);
        let begin = Instant::now();
        let first = self.log.next();

        let life = Local {
            births: &self.columns.births,
            deaths: &self.columns.deaths,
            school: &self.columns.school,
            development: &self.columns.development,
        };
        self.state.population.advance(geography, seed, day, &life);
        let population = Instant::now();

        let dead = self.state.people.advance(seed, day);
        let deaths: Vec<(PersonId, EventId)> =
            dead.iter().map(|life| (life.person, self.record_death(life.person, life.age))).collect();
        let people = Instant::now();

        let orders = self.with_elections(|elections, governments, scene| elections.count(scene, governments));
        self.advance_offices(&deaths);
        self.follow(&orders);
        let offices = Instant::now();
        // The month does not fall on one day: money on the first, people on the second and towns on the third. So no day is much longer than
        // the others, and a screen that asks something never waits for all of them.
        let (_, _, of_month) = day.parts();
        if of_month == 1 {
            self.live_economy();
            self.name_bankers();
        }
        self.decide_budgets();
        if of_month == 1 {
            self.write_down();
        }
        let society = Instant::now();
        if of_month == 2 {
            self.live_society();
        }
        self.decide_locally();
        let end = Instant::now();
        if of_month == 5 {
            self.live_supply();
        }
        if of_month == 6 {
            self.live_regimes();
        }
        if of_month % 10 == 7 {
            self.live_war(of_month == 7);
        }
        if of_month == 9 {
            self.live_planet();
        }
        self.govern(first, of_month == 4);
        self.live_seats(first);
        self.remember(first);
        if of_month == 2 {
            self.follow_quest();
        }
        self.sit(back);
        let governed = Instant::now();

        self.spent.days += 1;
        self.spent.population += population - begin;
        self.spent.people += people - population;
        self.spent.offices += offices - people;
        self.spent.economy += society - offices;
        self.spent.society += end - society;
        self.spent.government += governed - end;
        self.spent.slowest_day = self.spent.slowest_day.max(governed - begin);
    }

    /// Governments hear what happened today and go on with their work.
    fn govern(&mut self, first: EventId, month: bool) {
        let news = self.told_since(first);
        self.with_governments(|governments, scene| {
            governments.day(scene, &news);
            if month {
                governments.month(scene);
            }
        });
        let orders = self.with_elections(|elections, governments, scene| elections.day(scene, governments, &news));
        self.follow(&orders);
        let derived = self.derived.clone();
        let duties =
            self.with_affairs(|affairs, governments, scene| affairs.day(scene, governments, &derived.links, &news));
        self.obey(&duties);
        // People and institutions also hear what governments did a moment ago.
        let news = self.told_since(first);
        self.with_lives(|lives, elections, governments, scene| lives.day(scene, governments, elections, &news));
        self.with_institutions(|institutions, hands| institutions.day(hands, &news));
        self.with_progress(|progress, hands| progress.day(hands, &news));
        let patents: Vec<i64> = self.state.progress.knowhow.iter().map(|one| one.patents[0]).collect();
        self.with_culture(|culture, hands| culture.day(hands, &patents));
        self.with_markets(|markets, institutions, hands| markets.day(institutions, hands));
        self.live_story(first);
        counsel::judge(self);
        self.end_if_over();
    }

    /// What happened today goes to the memory of its country, and old dates are felt again.
    fn remember(&mut self, first: EventId) {
        let news = self.told_since(first);
        let (_, month, day) = self.today.parts();
        let mut ages = std::mem::take(&mut self.state.ages);
        self.with_governments(|governments, scene| {
            ages.day(scene, &news);
            if day == 15 {
                ages.anniversary(governments, scene);
                if month == 1 {
                    ages.year(scene);
                }
            }
        });
        self.state.ages = ages;
    }

    /// A month of what people buy every day, and of the tables the player follows.
    fn live_supply(&mut self) {
        let mut supply = std::mem::take(&mut self.state.supply);
        self.with_governments(|governments, scene| supply.month(governments, scene));
        self.state.supply = supply;
        for seat in 0..self.state.seats.all.len().max(1) {
            self.sit(seat);
            self.live_families();
        }
        self.sit(0);
    }

    fn live_families(&mut self) {
        let Some(home) = self.state.elections.career.as_ref().map(|career| career.home) else { return };
        let country = self.geography.country_of(home);
        // Wages follow prices and what a job produces, so a plate is measured against both.
        let nation = &self.state.economy.nations[country.index()];
        let wages = scale(nation.level, nation.productivity, sp_core::ONE).max(1);
        let table = &self.state.supply.tables[country.index()];
        let market = Market {
            prices: std::array::from_fn(|chain| scale(table.chains[chain].price, 1_000, wages)),
            shortage: table.chains.iter().map(|chain| chain.shortage).max().unwrap_or(0),
        };
        self.with_story(|story, stage| {
            if let Some(story) = story {
                story.families_month(stage, market);
            }
        });
    }

    /// A month of the rules of each country. What changes in them changes who governs, and whether people are asked.
    fn live_regimes(&mut self) {
        let mut regimes = std::mem::take(&mut self.state.regimes);
        let now: Vec<u8> = self.state.affairs.postures.iter().map(|posture| posture.regime).collect();
        let turns = self.with_governments(|governments, scene| {
            regimes.month(governments, scene, &|country| now.get(country.index()).copied().unwrap_or(0))
        });
        self.state.regimes = regimes;
        for turn in turns {
            self.turn(turn);
        }
    }

    fn turn(&mut self, turn: Turn) {
        let me = self.state.people.player().map(|player| player.person);
        match turn {
            Turn::Regime(country, now, event) => {
                self.with_affairs(|affairs, governments, scene| {
                    affairs.change_regime(scene, governments, country, now, event)
                });
            }
            Turn::Take(country, event) => {
                let Some(me) = me else { return };
                if let Some(place) =
                    self.state.governments.me.as_ref().filter(|one| one.governs(rules())).map(|one| one.place)
                {
                    self.empty_office(place, event);
                }
                self.replace_head(country, Some(me), event);
                self.with_governments(|governments, scene| {
                    governments.take_office(scene, me, "head", Place::Country(country), event);
                });
                self.with_story(|story, stage| {
                    if let Some(story) = story {
                        story.remember("took-by-force", stage.world.day);
                    }
                });
            }
            Turn::Lose(event) => {
                if let Some(place) =
                    self.state.governments.me.as_ref().filter(|one| one.governs(rules())).map(|one| one.place)
                {
                    self.empty_office(place, event);
                }
                self.state.governments.me = None;
                self.with_story(|story, stage| {
                    if let Some(career) = &mut stage.elections.career {
                        (career.strength, career.town) = (0, career.town / 2);
                    }
                    if let Some(story) = story {
                        story.remember("coup-failed", stage.world.day);
                    }
                });
            }
        }
    }

    /// Makes every pillar of a country hold the same. For tests and for a world that is changed by hand.
    pub fn set_pillars(&mut self, country: usize, with: i16) {
        if let Some(charter) = self.state.regimes.charters.get_mut(country) {
            charter.pillars.fill(with.clamp(0, 100));
        }
    }

    /// Adds scenes to a game that is beginning. The answer is what is wrong with them.
    pub fn add_scenes(&mut self, text: &str) -> Result<(), Vec<String>> {
        if self.state.packs.len() >= sp_story::packs::MOST {
            return Err(vec!["this game has too many packs".into()]);
        }
        sp_story::packs::install(text)?;
        if !self.state.packs.iter().any(|own| own == text) {
            self.state.packs.push(text.to_owned());
        }
        self.with_story(|_, _| ());
        Ok(())
    }

    /// The countries that somebody governs now.
    fn governed(&self) -> Vec<CountryId> {
        let head = |me: &sp_government::act::Me| match me.place {
            Place::Country(country) if me.governs(rules()) => Some(country),
            _ => None,
        };
        let seats = self.state.seats.all.iter().filter_map(|seat| seat.me.as_ref());
        self.state.governments.me.iter().chain(seats).filter_map(head).collect()
    }

    fn live_planet(&mut self) {
        let players = self.governed();
        let mut planet = std::mem::take(&mut self.state.planet);
        self.with_affairs(|affairs, governments, scene| planet.month(governments, affairs, scene, &players));
        self.state.planet = planet;
    }

    /// The player decides something that is not for this year.
    pub fn decide_far(&mut self, order: &PlanetOrder) -> Result<EventId, Refusal> {
        let mut planet = std::mem::take(&mut self.state.planet);
        let done = self.with_affairs(|affairs, governments, scene| planet.act(governments, affairs, scene, order));
        self.state.planet = planet;
        let event = done?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(order).unwrap_or_default(),
        });
        Ok(event)
    }

    /// Ten days of the wars of who plays.
    fn live_war(&mut self, month: bool) {
        let players = self.governed();
        if players.is_empty() && self.state.war.homes.is_empty() {
            return;
        }
        let mut war = std::mem::take(&mut self.state.war);
        self.with_affairs(|affairs, governments, scene| {
            war.week(affairs, scene, &players);
            if month {
                war.month(governments, affairs, scene);
            }
        });
        self.state.war = war;
        // Who lives in a country at war meets it in the kitchen, in the car and at the door.
        let home = self.state.governments.me.as_ref().map(|me| me.country(&self.geography));
        let fights = home.is_some_and(|home| {
            self.state.war.rooms.iter().any(|room| {
                let conflict = self.state.affairs.conflict(room.conflict);
                conflict.is_some_and(|one| one.sides[usize::from(room.side)] == Some(home))
            })
        });
        let day = self.today;
        if let Some(story) = &mut self.state.story {
            let before = story.has("at-war");
            story.state("at-war", fights, day);
            let ration = home.and_then(|home| self.state.war.home(home)).is_some_and(|home| home.ration > 0);
            story.state("rationed", ration, day);
            if before && !fights {
                story.state("war-over", true, day);
            }
        }
    }

    /// The player decides something about a war, about bread at home, or about a light on a screen.
    pub fn command(&mut self, order: &WarOrder) -> Result<EventId, Refusal> {
        let mut war = std::mem::take(&mut self.state.war);
        let done = self.with_affairs(|affairs, governments, scene| war.act(governments, affairs, scene, order));
        self.state.war = war;
        let (event, fate) = done?;
        if let Some(Fate::Fire(one, other, cause)) = fate {
            self.burn(one, other, cause);
        }
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(order).unwrap_or_default(),
        });
        Ok(event)
    }

    /// Puts a light on the screen of a country, for tests.
    #[doc(hidden)]
    pub fn set_alarm(&mut self, country: CountryId, alarm: sp_war::Alarm) {
        self.state.war.light(country, alarm);
    }

    /// Nobody wins. Both countries lose cities, and the world keeps the date.
    fn burn(&mut self, one: CountryId, other: CountryId, cause: EventId) {
        self.with_affairs(|affairs, governments, scene| {
            for (country, with) in [(one, other), (other, one)] {
                let people = scene.economy.nations[country.index()].people;
                let dead = affairs.lose_people(scene, country, None, people / 14);
                let nation = &mut scene.economy.nations[country.index()];
                nation.capital = nation.capital * 6 / 10;
                nation.confidence = 600_000;
                governments.nations[country.index()].said.fill(-1_000);
                affairs.ties.change(country, with, -1_000);
                scene.write(
                    News::of(EventKind::FireFell, country)
                        .because(Because::Event(cause))
                        .about(Topic::War)
                        .with(EffectKind::Dead, dead),
                );
            }
        });
        self.with_story(|story, stage| {
            if let Some(story) = story {
                story.remember("fire-fell", stage.world.day);
            }
        });
    }

    /// The player touches the rules of the country, or who holds them up.
    pub fn rule(&mut self, order: &RegimeOrder) -> Result<EventId, Refusal> {
        let mut regimes = std::mem::take(&mut self.state.regimes);
        let done = self.with_governments(|governments, scene| regimes.act(governments, scene, order));
        self.state.regimes = regimes;
        let event = done?;
        // An election that is called again brings the votes back at once.
        if matches!(order, RegimeOrder::Rule { how: 4 })
            && let Some(country) = self.state.governments.me.as_ref().map(|me| me.country(&self.geography))
        {
            self.turn(Turn::Regime(country, 0, event));
        }
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(order).unwrap_or_default(),
        });
        Ok(event)
    }

    /// The player does something about prices, the machine of the State or what lives outside of it.
    pub fn provide(&mut self, order: &SupplyOrder) -> Result<EventId, Refusal> {
        let mut supply = std::mem::take(&mut self.state.supply);
        let done = self.with_governments(|governments, scene| supply.act(governments, scene, order));
        self.state.supply = supply;
        let event = done?;
        self.state.orders.push(Order {
            day: self.today,
            seat: self.state.seats.now,
            act: serde_json::to_string(order).unwrap_or_default(),
        });
        Ok(event)
    }

    /// The part of today that is only of who is in the place now, when the world was lived with somebody else in it.
    pub(crate) fn live_place(&mut self, first: EventId) {
        let news = self.told_since(first);
        self.with_governments(|governments, scene| governments.seat_day(scene, &news));
        let orders = self.with_elections(|elections, governments, scene| elections.seat_day(scene, governments, &news));
        self.follow(&orders);
        self.with_affairs(|affairs, governments, scene| affairs.seat_day(scene, governments));
        self.with_lives(|lives, elections, governments, scene| lives.seat_day(scene, governments, elections, &news));
        self.with_institutions(|institutions, hands| institutions.seat_day(hands));
        self.with_markets(|markets, _, hands| markets.seat_day(hands));
        self.live_story(first);
        counsel::judge(self);
        self.end_if_over();
    }

    /// The day of the player ends and another one begins.
    fn live_story(&mut self, first: EventId) {
        // A game of version 1.0 has a life and no story yet: it begins today, with who is already around.
        let begins = self.state.story.is_none() && self.state.elections.career.is_some() && !self.state.lives.waiting;
        if begins {
            let last = EventId(self.log.next().0.saturating_sub(1));
            self.with_story(|story, stage| *story = Story::begin(stage, last));
        } else if self.state.story.is_some() {
            let news = self.told_since(first);
            self.with_story(|story, stage| {
                if let Some(story) = story {
                    story.day(stage, &news);
                }
            });
        }
    }

    /// A life that ended today is judged once.
    fn end_if_over(&mut self) {
        let player = self.state.people.player().map(|player| player.person);
        let told = self.state.lives.past.last().map(|past| past.person);
        if self.state.lives.waiting && player.is_some() && told != player {
            self.end_life(0);
        }
    }

    /// What happened since an event that a country, the world or the player has to know.
    fn told_since(&self, first: EventId) -> Vec<(EventId, Event)> {
        let player = self.state.people.player().map(|player| player.person);
        self.log
            .since(first)
            .iter()
            .enumerate()
            .filter(|(_, event)| {
                matches!(event.place, Place::Country(_) | Place::World)
                    || self.is_about_me(event)
                    || event.people.first().is_some_and(|&person| Some(person) == player)
            })
            .map(|(at, event)| (EventId(first.0 + at as u64), event.clone()))
            .collect()
    }

    fn is_about_me(&self, event: &Event) -> bool {
        self.state.governments.me.as_ref().is_some_and(|me| me.place == event.place)
    }

    /// Somebody replaces who died, countries vote and winners take office.
    fn advance_offices(&mut self, deaths: &[(PersonId, EventId)]) {
        let State { people, offices, population, society, memory, elections, governments, .. } = &mut self.state;
        let suspended = |country: CountryId| governments.nations[country.index()].suspended;
        let geography = &*self.geography;
        let today = self.today;
        let chosen = |place: Place| elections.chosen(place, today);
        // Half a term, and nobody more charming than anybody else: what is left is how people live there.
        let approval = |place: Place| match place {
            Place::Country(id) => society.climates[id.index()].approval,
            Place::Region(id) => {
                let country = geography.regions[id.index()].country;
                society.approval_of(population, geography.municipalities_of_region(id), country, 24, 50)
            }
            Place::Municipality(id) => {
                society.approval_of(population, id.index()..id.index() + 1, geography.country_of(id), 24, 50)
            }
            Place::World | Place::Locality(_) => 450_000,
        };
        let streets =
            |country: CountryId| Some(memory.of(Some(country), Topic::Streets)).filter(|&event| event != BEGAN);
        let before = self.log.next();
        let mut today = Today {
            geography,
            people,
            log: &mut self.log,
            seed: self.seed,
            day: self.today,
            approval: &approval,
            streets: &streets,
            chosen: &chosen,
            suspended: &suspended,
        };
        offices.advance(&mut today, BEGAN, deaths);
        self.remember_from(before);
    }

    /// What offices wrote is what the next events about the government come from.
    fn remember_from(&mut self, before: EventId) {
        let found: Vec<(CountryId, EventId)> = self
            .log
            .since(before)
            .iter()
            .enumerate()
            .filter_map(|(at, event)| {
                let Place::Country(country) = event.place else { return None };
                // The votes of cities and regions do not explain what a country does.
                let small = event.effects.iter().any(|effect| effect.what == EffectKind::Tier && effect.amount > 1);
                (!small
                    && matches!(
                        event.kind,
                        EventKind::ElectionHeld | EventKind::TookOffice | EventKind::LegislatureBegan
                    ))
                .then_some((country, EventId(before.0 + at as u64)))
            })
            .collect();
        for (country, event) in found {
            self.state.memory.note(Some(country), Topic::Government, event);
        }
    }

    /// A month of money and work.
    fn live_economy(&mut self) {
        let (geography, derived) = (&*self.geography, &*self.derived);
        let around = around(geography, derived, &self.state, self.seed);
        let State { economy, memory, .. } = &mut self.state;
        let outside = Outside { around: &around, quality: &self.columns.quality };
        for news in economy.month(geography, &derived.links, self.seed, self.today, &outside) {
            news.write(&mut self.log, memory, self.today);
        }
        self.compete();
        let (geography, derived) = (&*self.geography, &*self.derived);
        let State { economy, population, .. } = &mut self.state;
        let jobs: Vec<i64> = economy.nations.iter().map(|nation| nation.employed).collect();
        // Work is where towns do well.
        let pull: Vec<u16> = economy
            .vigor
            .par_iter()
            .zip(&self.columns.development)
            .zip(&derived.ground.development)
            .map(|((&vigor, &now), &first)| {
                let moved = i32::from(now) - i32::from(first);
                (1000 + (i32::from(vigor) - 1000) / 2 + (i32::from(first) - 600) / 6 + moved / 2).clamp(400, 1800)
                    as u16
            })
            .collect();
        population.employ(geography, &jobs, &pull);
    }

    /// A month of the companies with a name.
    fn compete(&mut self) {
        let geography = &*self.geography;
        let State { economy, companies, people, memory, .. } = &mut self.state;
        let (seed, today) = (self.seed, self.today);
        // Somebody takes the place of an owner who died.
        for company in companies.list.iter_mut().filter(|company| company.ended.is_none()) {
            if company.owner.is_some_and(|owner| !people.is_alive(owner)) {
                let origin = memory.of(Some(company.country), Topic::Companies);
                let mut random = Random::new(seed, stream::COMPANIES, company.town.0 | 1 << 30, today);
                company.owner = Some(people.invent(geography, company.country, (30, 60), today, origin, &mut random));
            }
        }
        let rates: Vec<i64> = geography.country_ids().map(|id| economy.currency_of(geography, id).policy).collect();
        let origins = memory.clone();
        let news = companies.month(
            geography,
            &self.derived.links,
            &mut economy.nations,
            &rates,
            seed,
            today,
            &mut |country, random| {
                let origin = origins.of(Some(country), Topic::Production);
                let person = people.invent(geography, country, (28, 60), today, origin, random);
                (person, people.name_parts(person).1)
            },
        );
        for item in news {
            item.write(&mut self.log, memory, today);
        }
    }

    /// A month of services, crime, mood, diseases and moves.
    fn live_society(&mut self) {
        let geography = self.geography.clone();
        let countries: Vec<CountryId> = geography.country_ids().collect();
        let conditions: Vec<Conditions> = countries
            .into_par_iter()
            .map(|id| conditions(&geography, &self.state, id, self.seed, self.today))
            .collect();
        let derived = self.derived.clone();
        let near: Vec<u32> =
            (0..geography.countries.len()).flat_map(|id| derived.links.sellers_to(id).to_vec()).collect();
        let State { economy, population, society, memory, .. } = &mut self.state;
        let purses = Purses { regions: &economy.regions.spending, towns: &economy.towns.spending };
        let (news, moves) = society.month(
            &geography,
            &derived.ground,
            &near,
            population,
            &conditions,
            &purses,
            &economy.vigor,
            self.seed,
            self.today,
        );
        population.migrate(&geography, &moves);
        self.columns = Columns::of(society);
        let mut fallen = Vec::new();
        for item in news {
            let (kind, country) = (item.kind, item.country);
            let event = item.write(&mut self.log, memory, self.today);
            let Some(country) = country else { continue };
            let nation = &mut economy.nations[country.index()];
            // Who buys and who invests also watches the news.
            let scare = match kind {
                EventKind::ProtestsBegan => 25_000,
                EventKind::StrikeBegan => 30_000,
                EventKind::EpidemicBegan => 90_000,
                EventKind::GovernmentFell => 60_000,
                _ => 0,
            };
            nation.confidence = (nation.confidence - scare).max(600_000);
            if kind == EventKind::GovernmentFell {
                fallen.push((country, event));
            }
        }
        let before = self.log.next();
        for (country, event) in fallen {
            let State { people, offices, .. } = &mut self.state;
            let mut today = Today {
                geography: &geography,
                people,
                log: &mut self.log,
                seed: self.seed,
                day: self.today,
                approval: &|_| 450_000,
                streets: &|_| None,
                chosen: &|_| None,
                suspended: &|_| false,
            };
            offices.fall(&mut today, country, event);
        }
        self.remember_from(before);
    }

    /// On the first day of its fiscal year, each government decides what to spend and what to charge.
    fn decide_budgets(&mut self) {
        let geography = self.geography.clone();
        let deciding: Vec<CountryId> = geography
            .country_ids()
            .filter(|&id| geography.country(id).offices.fiscal.in_year(self.today.year()) == self.today)
            .collect();
        if deciding.is_empty() {
            return;
        }
        let around = around(&geography, &self.derived, &self.state, self.seed);
        for id in deciding {
            let State { economy, society, people, offices, memory, affairs, .. } = &mut self.state;
            let mut needs = needs(
                society,
                id,
                offices
                    .holder(&geography, Place::Country(id))
                    .map(|(person, ..)| people.traits(&geography, self.seed, person).beliefs),
            );
            // Neighbours that argue spend more on defence, and nobody goes far from what they are used to for long.
            let nation = &economy.nations[id.index()];
            let usual = affairs.postures[id.index()].forces.usual;
            let share = ratio(nation.areas[Area::Defence.index()], nation.year().max(1));
            let far = scale(usual - share, 90_000, usual.max(1_000)).clamp(-90_000, 90_000);
            needs[Area::Defence.index()] =
                needs[Area::Defence.index()] / 2 + far + (affairs.tension_of(id) - 300).max(0) * 110;
            let parliament = geography.country(id).offices.legislature.vote.is_some();
            if let Some(mut news) =
                economy.budget(&geography, id, &around[id.index()], &needs, parliament, self.seed, self.today)
            {
                // A parliament that says no remembers who was in the streets in the last two years.
                let climate = &society.climates[id.index()];
                if news.kind == EventKind::BudgetBlocked && (climate.protest > 0 || climate.calm[0] < 24) {
                    news = news.because(Because::Of(Topic::Streets));
                }
                news.write(&mut self.log, memory, self.today);
            }
        }
    }

    /// Two days later, each town decides what to repair with its part.
    fn decide_locally(&mut self) {
        let geography = self.geography.clone();
        let day = self.today.plus_days(-2);
        for id in geography.country_ids().filter(|&id| geography.country(id).offices.fiscal.in_year(day.year()) == day)
        {
            let State { society, people, offices, governments, .. } = &mut self.state;
            let seed = self.seed;
            // The town of the player divides its money as the player says.
            let mine = governments.me.as_ref().and_then(|me| match me.place {
                Place::Municipality(town) if me.governs(rules()) => {
                    Some((town.index(), society.towns[town.index()].choice))
                }
                _ => None,
            });
            society.decide_locally(&geography, id, |town| {
                let place = Place::Municipality(MunicipalityId::from_index(town));
                offices
                    .holder(&geography, place)
                    .map_or([50; Service::COUNT], |(person, ..)| cares(&people.traits(&geography, seed, person)))
            });
            if let Some((town, choice)) = mine {
                self.state.society.towns[town].choice = choice;
            }
            self.with_governments(|governments, scene| governments.local_year(scene, id));
        }
    }

    /// Central banks need somebody to lead them, for five years or until death.
    fn name_bankers(&mut self) {
        for at in 0..self.state.economy.currencies.len() {
            let State { economy, people, memory, .. } = &mut self.state;
            let currency = &mut economy.currencies[at];
            let Some(home) = currency.home.map(CountryId).filter(|home| economy.nations[home.index()].active) else {
                continue;
            };
            let first = currency.banker.is_none();
            if !first && self.today < currency.until && currency.banker.is_some_and(|person| people.is_alive(person)) {
                continue;
            }
            let mut random = Random::new(self.seed, stream::MONEY, at as u32 | 1 << 29, self.today);
            let origin = memory.of(Some(home), Topic::Government);
            let person = people.invent(&self.geography, home, (44, 66), self.today, origin, &mut random);
            let traits = people.traits(&self.geography, self.seed, person);
            currency.banker = Some(person);
            // The first ones are in the middle of their terms.
            currency.until = self.today.plus_days(if first { 200 + random.below(1600) as i32 } else { 1826 });
            // Cautious people who believe in the market are hard with prices.
            currency.hardness = (i64::from(traits.nature[3]) + i64::from(traits.beliefs[0])) / 2;
            if !first {
                News::of(EventKind::BankerNamed, home)
                    .because(Because::Of(Topic::Government))
                    .because(Because::Of(Topic::Interest))
                    .person(person)
                    .with(EffectKind::Share, currency.hardness * 10_000)
                    .write(&mut self.log, memory, self.today);
            }
        }
    }

    /// Writes the month down.
    fn write_down(&mut self) {
        let (geography, derived) = (&*self.geography, &*self.derived);
        let briefs = self.state.affairs.briefs(&self.view(), &self.state.governments);
        let State { population, economy, society, statistics, companies, affairs, .. } = &mut self.state;
        let countries: Vec<CountryId> = geography.country_ids().collect();
        let mut lines: Vec<Line> = countries
            .par_iter()
            .map(|&id| indicators::line(geography, &derived.ground, population, society, economy, id))
            .collect();
        for (at, (line, crowd)) in lines.iter_mut().zip(&companies.crowds).enumerate() {
            line[Series::Companies as usize] = crowd.count;
            indicators::abroad(line, affairs, &briefs, at);
        }
        statistics.record(self.today, &lines);
    }

    fn record_death(&mut self, person: PersonId, age: i32) -> EventId {
        let people = &self.state.people;
        let place = self.state.offices.post(&self.geography, person).unwrap_or(Place::Country(people.country(person)));
        self.log.record(Event {
            day: self.today,
            kind: EventKind::PersonDied,
            place,
            people: vec![person],
            // What brought this person to the record.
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

    pub(crate) fn shared_geography(&self) -> Arc<Geography> {
        self.geography.clone()
    }

    pub(crate) fn state_mut(&mut self) -> &mut State {
        &mut self.state
    }

    pub(crate) fn seats_mut(&mut self) -> &mut Seats {
        &mut self.state.seats
    }

    pub fn log(&self) -> &EventLog {
        &self.log
    }

    pub fn links(&self) -> &Links {
        &self.derived.links
    }

    /// How many of the people of 15 to 64 of a country want to work, in millionths.
    pub fn willing(&self, country: CountryId) -> i64 {
        self.derived.willing[country.index()]
    }

    pub fn ground(&self) -> &Ground {
        &self.derived.ground
    }

    /// The social indicators of a place today.
    pub fn social(&self, country: CountryId, towns: std::ops::Range<usize>) -> indicators::Social {
        self.social_with(country, towns, self.richer(country))
    }

    /// How much richer a country is than on the first day. It looks at all of its towns, so who asks about each of them finds it once.
    pub fn richer(&self, country: CountryId) -> i64 {
        indicators::richer(&self.geography, &self.state.economy, &self.state.population, country)
    }

    /// The same as `social`, for who already knows how much richer the country is.
    pub fn social_with(&self, country: CountryId, towns: std::ops::Range<usize>, richer: i64) -> indicators::Social {
        let State { population, society, .. } = &self.state;
        indicators::social(&self.geography, &self.derived.ground, population, society, country, towns, richer)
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

    /// Another world, the same as this one until something happens in only one of them.
    pub fn twin(&self) -> Self {
        Self {
            geography: self.geography.clone(),
            package: self.package,
            seed: self.seed,
            start: self.start,
            today: self.today,
            state: self.state.clone(),
            derived: self.derived.clone(),
            columns: Columns::of(&self.state.society),
            log: self.log.clone(),
            spent: Spent::default(),
        }
    }

    /// The same world, that lives other luck from tomorrow on, to see what may happen.
    pub fn twin_with_luck(&self, luck: u64) -> Self {
        Self { seed: self.seed.with_luck(luck, self.today), ..self.twin() }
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
        check_dates(copy.start, copy.today)?;
        let packs = &copy.state.packs;
        if packs.len() > sp_story::packs::MOST || packs.iter().any(|text| sp_story::packs::install(text).is_err()) {
            return Err(WorldError::Inconsistent("the scenes that were added to it"));
        }
        check_people(
            &geography,
            &copy.state.population,
            &copy.state.people,
            &copy.state.offices,
            copy.today,
            copy.next_event,
        )?;
        let countries = geography.countries.len();
        if !copy.state.statistics.fits(countries, copy.today) {
            return Err(WorldError::Inconsistent("its statistics"));
        }
        if !copy.state.memory.fits(countries, copy.next_event) {
            return Err(WorldError::Inconsistent("its memory"));
        }
        let known = |person: Option<PersonId>| person.is_none_or(|person| person.index() < copy.state.people.count());
        let bankers = copy.state.economy.currencies.iter().all(|currency| known(currency.banker));
        if !copy.state.economy.fits(&geography) || !bankers {
            return Err(WorldError::Inconsistent("its economy"));
        }
        if !copy.state.companies.fits(&geography, copy.state.people.count()) {
            return Err(WorldError::Inconsistent("its companies"));
        }
        if !copy.state.society.fits(&geography) {
            return Err(WorldError::Inconsistent("its society"));
        }
        if !copy.state.progress.fits(geography.countries.len(), geography.regions.len(), copy.next_event) {
            return Err(WorldError::Inconsistent("its science and its nature"));
        }
        if !copy.state.culture.fits(geography.countries.len(), copy.next_event) {
            return Err(WorldError::Inconsistent("its culture"));
        }
        let aims = copy.state.quest.iter().flat_map(|quest| &quest.aims);
        if !aims.clone().all(|aim| aim.country.is_none_or(|country| country.index() < countries)) || aims.count() > 8 {
            return Err(WorldError::Inconsistent("its goals"));
        }
        if let Some(fault) = misfit(&geography, &copy.state, copy.today, copy.next_event) {
            return Err(WorldError::Inconsistent(fault));
        }
        copy.state.progress.link(&geography);
        copy.state.offices.link();
        let next = copy.next_event;
        let mut world = Self {
            derived: Arc::new(Derived::new(&geography)),
            columns: Columns::of(&copy.state.society),
            geography,
            package,
            seed: copy.seed,
            start: copy.start,
            today: copy.today,
            state: copy.state,
            log: EventLog::starting_at(next),
            spent: Spent::default(),
        };
        let right = |world: &Self| misfit(&world.geography, &world.state, world.today, next).is_none();
        if !world.seats_fit() || !world.each_seat_is(right) {
            return Err(WorldError::Inconsistent("its seats"));
        }
        Ok(world)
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
            let (arrived, left) = state.population.moves(country);
            let now = state.population.of_towns(towns);
            if first + births + arrived != now + deaths + left {
                faults.push(format!(
                    "{}: {first} people, {births} births, {deaths} deaths, {arrived} who came and {left} who left do not give {now}",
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
        let (arrived, left) = geography
            .country_ids()
            .map(|id| state.population.moves(id))
            .fold((0, 0), |sum, (arrived, left)| (sum.0 + arrived, sum.1 + left));
        if arrived != left {
            faults.push(format!("{left} people left their countries and {arrived} arrived in others"));
        }
        faults.extend(state.economy.verify(geography));
        faults.extend(state.companies.verify(geography, &state.economy.nations));
        for person in state.offices.holders().filter(|&person| !state.people.is_alive(person)) {
            faults.push(format!("{} died and still governs", state.people.name(geography, person)));
        }
        faults
    }

    fn name(&self, country: CountryId) -> &str {
        &self.geography.country(country).name
    }
}

/// What does not make sense in the parts of a world that know who plays.
fn misfit(geography: &Geography, state: &State, today: Date, next: EventId) -> Option<&'static str> {
    let people = state.people.count();
    let companies = state.companies.list.len();
    let (countries, towns) = (geography.countries.len(), geography.municipalities.names.len());
    [
        (state.governments.fits(geography, rules(), people, next), "its governments"),
        (state.elections.fits(geography, &state.governments, people, today, next), "its elections"),
        (state.affairs.fits(geography, people, next), "its affairs with other countries"),
        (state.lives.fits(geography, people, next), "its people and what they remember"),
        (state.institutions.fits(geography, people, companies, next), "its courts and its press"),
        (state.markets.fits(countries, companies, people, towns, next), "its markets"),
        (state.supply.fits(geography.countries.len(), next), "its supply"),
        (state.war.fits(geography.countries.len(), today), "its war room"),
        (state.planet.fits(geography.countries.len(), today, next), "its planet"),
        (state.regimes.fits(geography.countries.len(), geography.regions.len(), today), "its rules"),
        (state.ages.fits(geography.countries.len(), today, next), "its memory"),
        (state.counsel.iter().all(|one| one.fits(people)), "its advice"),
        (
            state.stories.len() <= crate::seats::MOST_SEATS
                && state
                    .story
                    .iter()
                    .chain(state.stories.iter().flatten())
                    .all(|story| story.fits(people, today, next)),
            "its story",
        ),
    ]
    .into_iter()
    .find_map(|(fits, what)| (!fits).then_some(what))
}

/// Two ways to begin are not offices.
fn way_of(player: &NewPlayer) -> Option<Start> {
    match player.office.as_deref() {
        Some("business") => Some(Start::Business),
        Some("diplomat") => Some(Start::Diplomat),
        _ => None,
    }
}

fn check_dates(start: Date, today: Date) -> Result<(), WorldError> {
    let years = 1900..LAST_YEAR;
    let right = today >= start && years.contains(&start.year()) && years.contains(&today.year());
    if right { Ok(()) } else { Err(WorldError::Inconsistent("its dates")) }
}

fn check_people(
    geography: &Geography,
    population: &Population,
    people: &People,
    offices: &Offices,
    today: Date,
    next: EventId,
) -> Result<(), WorldError> {
    if !population.fits(geography) {
        return Err(WorldError::Inconsistent("its population"));
    }
    if !people.fits(geography, today, next) {
        return Err(WorldError::Inconsistent("its people"));
    }
    if !offices.fits(geography, people.count(), today, next) {
        return Err(WorldError::Inconsistent("its offices"));
    }
    Ok(())
}

/// What the economy needs to know of the people of each country.
fn around(geography: &Geography, derived: &Derived, state: &State, seed: Seed) -> Vec<Around> {
    let countries: Vec<CountryId> = geography.country_ids().collect();
    let count = |&id: &CountryId| {
        let climate = &state.society.climates[id.index()];
        Around {
            networks: state.society.networks(id),
            schooling: climate.schooled,
            approval: climate.approval,
            ..people_of(geography, derived, &state.population, id)
        }
    };
    let mut around: Vec<Around> = countries.par_iter().map(count).collect();
    for (id, around) in countries.into_iter().zip(&mut around) {
        around.market = belief(geography, &state.people, &state.offices, seed, id);
    }
    around
}

/// The same on the first day, when nothing has changed yet.
fn people_of(geography: &Geography, derived: &Derived, population: &Population, id: CountryId) -> Around {
    let mut ages = [0_i64; AGES];
    for groups in population.groups_in(geography.municipalities_of(id)).as_chunks::<GROUPS>().0 {
        for (age, counts) in groups.as_chunks::<{ GROUPS / AGES }>().0.iter().enumerate() {
            ages[age] += counts.iter().map(|&count| i64::from(count)).sum::<i64>();
        }
    }
    Around {
        force: scale(ages[1..AGES - 1].iter().sum(), derived.willing[id.index()], ONE),
        people: ages.iter().sum(),
        old: ages[AGES - 1],
        networks: ONE,
        schooling: ONE,
        approval: 450_000,
        market: 50,
    }
}

/// What who governs a country believes about the economy, from the state (0) to the market (100).
fn belief(geography: &Geography, people: &People, offices: &Offices, seed: Seed, country: CountryId) -> i64 {
    offices
        .holder(geography, Place::Country(country))
        .map_or(50, |(person, ..)| i64::from(people.traits(geography, seed, person).beliefs[0]))
}

/// The economy and the society of the first day.
fn begin(
    geography: &Geography,
    derived: &Derived,
    population: &Population,
    people: &People,
    offices: &Offices,
    seed: Seed,
    day: Date,
) -> (Economy, Society) {
    let mut first: Vec<Around> =
        geography.country_ids().map(|id| people_of(geography, derived, population, id)).collect();
    let mut employed = Vec::with_capacity(first.len());
    for (id, around) in geography.country_ids().zip(&mut first) {
        let at_work = population.at_work(geography.municipalities_of(id)) as i64;
        // Everybody at work wants to work. The two counts come from different years.
        around.force = around.force.max(at_work * 1000 / 995);
        around.market = belief(geography, people, offices, seed, id);
        employed.push(at_work);
    }
    let economy = Economy::new(geography, &derived.links, day, &first, &employed);
    let conditions: Vec<Conditions> = geography
        .country_ids()
        .map(|id| Conditions {
            growth: 14_000,
            ..live_there(geography, &economy, population, people, offices, seed, id, day)
        })
        .collect();
    let purses = Purses { regions: &economy.regions.spending, towns: &economy.towns.spending };
    let society = Society::new(geography, &derived.ground, population, &conditions, &purses, seed, day);
    (economy, society)
}

/// What the economy and the government of a country mean for its people today.
#[expect(clippy::too_many_arguments, reason = "it is where the systems meet")]
fn live_there(
    geography: &Geography,
    economy: &Economy,
    population: &Population,
    people: &People,
    offices: &Offices,
    seed: Seed,
    id: CountryId,
    day: Date,
) -> Conditions {
    let nation = &economy.nations[id.index()];
    let towns = geography.municipalities_of(id);
    let count = population.of_towns(towns.clone()) as i64;
    let first_count = geography.total(towns.clone(), Field::Population).max(1);
    if count == 0 {
        return Conditions::default();
    }
    let each = nation.year() / count;
    let first = (geography.total(towns.clone(), Field::Gdp) / first_count).max(1);
    let adults: i64 = population
        .groups_in(towns.clone())
        .chunks(GROUPS)
        .flat_map(|town| &town[GROUPS / AGES..GROUPS - GROUPS / AGES])
        .map(|&count| i64::from(count))
        .sum();
    let jobs = nation.jobs();
    let (months, charm) = offices.holder(geography, Place::Country(id)).map_or((24, 50), |(person, since, _)| {
        (i64::from(day.days() - since.days()) / 30, i64::from(people.traits(geography, seed, person).nature[4]))
    });
    let area = |area: Area| nation.areas[area.index()];
    Conditions {
        people: count,
        richer: ratio(each, first).clamp(ONE / 5, 12 * ONE),
        each,
        growth: 0,
        inflation: nation.inflation(),
        target: economy.currency_of(geography, id).target,
        idle: nation.idle(),
        idle_before: nation.past_idle[12],
        usual_idle: nation.usual_idle,
        without_work: ONE - ratio(population.at_work(towns) as i64, adults.max(1)),
        taxes: 0,
        pensions: 5_000,
        areas: [area(Area::Health), area(Area::Education), area(Area::Infrastructure), area(Area::Safety)],
        confidence: nation.confidence,
        farmers: ratio(jobs[Sector::Farming.index()], nation.employed.max(1)),
        servants: ratio(jobs[Sector::Public.index()], nation.employed.max(1)),
        months_in_office: months,
        charm,
        recession: nation.going[sp_economy::nation::RECESSION],
    }
}

/// The same, with what changed since the last year.
fn conditions(geography: &Geography, state: &State, id: CountryId, seed: Seed, day: Date) -> Conditions {
    let State { economy, population, people, offices, statistics, .. } = state;
    let nation = &economy.nations[id.index()];
    let mut now = live_there(geography, economy, population, people, offices, seed, id, day);
    if now.people == 0 || !nation.active {
        return now;
    }
    // Twelve months back, or as many as the game has.
    let back = statistics.months().len().min(12) - 1;
    let before = |series: Series| statistics.ago(series, id, back);
    let yearly = |change: i64| if back == 0 { 0 } else { change.clamp(-ONE, ONE) * 12 / (back as i64 + 1) };
    let income = |amount: i64, people: i64| scale(amount, 1_000_000, people.max(1));
    let earned = income(nation.income, now.people);
    let earned_before = income(before(Series::Income), before(Series::People)).max(1);
    now.growth = if back < 3 { 14_000 } else { yearly(ratio(earned, earned_before) - ONE).clamp(-300_000, 300_000) };
    if back >= 3 && before(Series::Revenue) > 0 {
        let share = |revenue: i64, product: i64| ratio(revenue, product.max(1));
        now.taxes = share(nation.revenue(), nation.months[0]) - share(before(Series::Revenue), before(Series::Product));
        now.taxes = now.taxes.clamp(-60_000, 60_000);
        now.pensions = yearly(ratio(nation.pension, before(Series::Pension).max(1)) - ONE).clamp(-100_000, 100_000);
    }
    now
}

/// How much worse than it could be each area is, in millionths, and what who governs cares about.
fn needs(society: &Society, id: CountryId, beliefs: Option<[u8; 4]>) -> [i64; Area::COUNT] {
    let climate = &society.climates[id.index()];
    let offer = climate.average.offer.map(i64::from);
    let mean = offer.iter().sum::<i64>() / Service::COUNT as i64;
    let behind = |service: Service| (mean - offer[service.index()]) * 120;
    let lean = |at: usize| beliefs.map_or(0, |beliefs| (i64::from(beliefs[at]) - 50) * 900);
    let violence = scale(ONE, i64::from(climate.average.violence), i64::from(climate.past_violence[24].max(1))) - ONE;
    let mut needs = [0; Area::COUNT];
    needs[Area::Health.index()] = behind(Service::Health) + if climate.epidemic > 0 { 60_000 } else { 0 };
    needs[Area::Education.index()] = behind(Service::Education);
    needs[Area::Assistance.index()] = -lean(0) + if climate.mood[7] < 350 { 30_000 } else { 0 };
    needs[Area::Infrastructure.index()] = (behind(Service::Transport) + behind(Service::Water)) / 2 + lean(0) / 2;
    needs[Area::Defence.index()] = lean(1) - lean(3);
    needs[Area::Safety.index()] = violence / 4 + lean(1) / 2;
    needs[Area::Administration.index()] = -20_000;
    needs[Area::Science.index()] = 10_000 + lean(2) / 3;
    needs
}

/// What a mayor cares about, by service, from what they believe and know.
fn cares(traits: &sp_people::Traits) -> [u8; Service::COUNT] {
    let [market, tradition, nature, _] = traits.beliefs;
    let mut cares = [50; Service::COUNT];
    cares[Service::Transport.index()] = market;
    cares[Service::Safety.index()] = tradition;
    cares[Service::Water.index()] = nature;
    cares[Service::Housing.index()] = 100 - market.min(100);
    match traits.profession {
        0 => cares[Service::Health.index()] = 90,
        4 | 14 => cares[Service::Education.index()] = 90,
        3 => cares[Service::Internet.index()] = 90,
        1 => cares[Service::Energy.index()] = 80,
        _ => {}
    }
    cares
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
