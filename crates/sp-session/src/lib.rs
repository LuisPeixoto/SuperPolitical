//! The game that is open. It keeps the world alive in a thread of its own, saves it, and answers the questions of the screens.
//!
//! The interface asks by name and gets JSON or, for what is long, plain numbers. It never calculates anything about the world.

mod affairs;
mod callings;
mod circle;
mod culture;
mod economy;
mod elections;
mod far;
mod figures;
mod government;
mod horizon;
mod indicator;
mod institutions;
mod library;
mod lives;
mod map;
mod people;
mod places;
mod play;
mod record;
mod regimes;
mod reports;
mod scenarios;
mod search;
mod society;
mod story;
mod supply;
mod weeks;
pub mod words;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sp_core::Date;
use sp_core::codec::Fingerprint;
use sp_geo::{Geography, Provenance, Shapes, package, shapes};

pub use library::Creating;
pub use play::Play;

/// Goes up when the questions or the answers change, so an interface never talks to an engine it does not know.
pub const CONTRACT: u32 = 10;

static WORLD: &[u8] = include_bytes!("../../../data/world.pack");
static SHAPES: &[u8] = include_bytes!("../../../data/shapes.pack");

pub enum Answer {
    Json(Value),
    /// Numbers one after the other, as the processor of every supported computer keeps them (little endian).
    Numbers(Vec<u8>),
}

impl Answer {
    pub fn into_bytes(self) -> Vec<u8> {
        match self {
            Self::Json(value) => value.to_string().into_bytes(),
            Self::Numbers(bytes) => bytes,
        }
    }
}

pub type Result<T> = std::result::Result<T, String>;

pub(crate) struct Data {
    pub geography: Arc<Geography>,
    pub provenance: Provenance,
    pub fingerprint: Fingerprint,
    pub shapes: Shapes,
    pub index: search::Index,
}

/// Everything the app needs of the engine. There is one, and any thread can ask it.
pub struct Session {
    /// The folder of the games.
    home: PathBuf,
    data: OnceLock<Result<Data>>,
    play: RwLock<Option<Arc<Play>>>,
    creating: Mutex<Creating>,
    /// The data of the last past year that was asked for.
    base: Mutex<Option<scenarios::Base>>,
    trial: Mutex<Option<scenarios::Trial>>,
    /// Who is asking now, in a world of several people.
    turn: Mutex<()>,
}

/// Somebody, as the interface shows them.
pub fn card_of(world: &sp_engine::World, person: sp_core::PersonId) -> Value {
    people::card(world, person)
}

/// A date of the interface: the days since 1970, as everywhere in the answers.
#[derive(Clone, Copy, Deserialize)]
#[serde(from = "i32")]
pub(crate) struct Day(pub Date);

impl From<i32> for Day {
    fn from(days: i32) -> Self {
        Self(Date::from_days(days))
    }
}

#[derive(Deserialize)]
struct NoQuestion {}

impl Session {
    pub fn new(home: PathBuf) -> Self {
        Self {
            home,
            data: OnceLock::new(),
            play: RwLock::new(None),
            creating: Mutex::new(Creating::default()),
            base: Mutex::default(),
            trial: Mutex::default(),
            turn: Mutex::default(),
        }
    }

    pub(crate) fn home(&self) -> &std::path::Path {
        &self.home
    }

    pub(crate) fn kept_base(&self) -> &Mutex<Option<scenarios::Base>> {
        &self.base
    }

    pub(crate) fn trials(&self) -> &Mutex<Option<scenarios::Trial>> {
        &self.trial
    }

    /// The real world. It is read once, in the first question.
    pub(crate) fn data(&self) -> Result<&Data> {
        let read = || {
            let (geography, provenance, fingerprint) = package::read(WORLD).map_err(|why| why.to_string())?;
            let shapes = shapes::read(SHAPES, &geography, fingerprint).map_err(|why| why.to_string())?;
            let index = search::Index::new(&geography);
            Ok(Data { geography: Arc::new(geography), provenance, fingerprint, shapes, index })
        };
        self.data.get_or_init(read).as_ref().map_err(Clone::clone)
    }

    /// The open game.
    pub(crate) fn play(&self) -> Result<Arc<Play>> {
        self.play
            .read()
            .map_err(|_| "The game stopped by mistake. Open it again.")?
            .clone()
            .ok_or_else(|| "There is no game open.".into())
    }

    /// Answers a question of one of the people of a shared world, with their life in the place of who plays.
    pub fn ask_as(self: &Arc<Self>, seat: usize, name: &str, arguments: Value) -> Result<Answer> {
        // One at a time: the place is only one.
        let _turn = self.turn.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let play = self.play()?;
        play.change(|world| world.sit(seat))?;
        let answer = self.ask(name, arguments);
        play.change(|world| world.sit(0))?;
        answer
    }

    /// Something that a server of a shared world does with the world itself, between two questions.
    pub fn with_world<T>(&self, work: impl FnOnce(&mut sp_engine::World) -> T) -> Result<T> {
        let _turn = self.turn.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        self.play()?.change(work)
    }

    /// Somebody new arrives in a shared world, as the interface describes a character. The answer is their seat.
    pub fn welcome(&self, name: &str, character: Value) -> Result<usize> {
        let character: library::Character = read(character)?;
        let start = self.play()?.look(sp_engine::World::today)?;
        let player = self.player_of(character, start)?;
        let refused = |why: sp_government::Refusal| json!(why).as_str().unwrap_or("notNow").to_owned();
        self.with_world(|world| world.welcome(name, player))?.map_err(refused)
    }

    /// Answers a question. An unknown one or a wrong argument is a mistake of the interface and is said in words.
    pub fn ask(self: &Arc<Self>, name: &str, arguments: Value) -> Result<Answer> {
        let json = |value: Value| Ok(Answer::Json(value));
        match name {
            "contract" => read::<NoQuestion>(arguments).and_then(|_| json(json!(CONTRACT))),
            "data" => json(self.describe_data()?),
            "map" => Ok(Answer::Numbers(map::shapes(self.data()?))),
            "places" => Ok(Answer::Numbers(map::places(self.data()?))),
            "town" => self.town(read(arguments)?).and_then(json),
            "cities" => self.cities(read(arguments)?).and_then(json),
            "names" => json(map::names(self.data()?, read(arguments)?)),
            "layer" => self.layer(read(arguments)?).map(Answer::Numbers),
            "pastDays" => json(self.past_days()),
            "scenarios" => json(self.scenarios()?),
            "scenario" => self.scenario(read(arguments)?).and_then(json),
            "checkScenario" => self.check_scenario(read(arguments)?).and_then(json),
            "week" => json(self.week()?),
            "turnScenes" => self.turn_scenes(&read(arguments)?).and_then(json),
            "saveScenario" => self.save_scenario(read(arguments)?).and_then(json),
            "deleteScenario" => self.delete_scenario(read(arguments)?).and_then(json),
            "tryScenario" => self.try_scenario(read(arguments)?).and_then(json),
            "trial" => json(self.trial()),
            "stopTrial" => json(self.stop_trial()),
            "quest" => json(self.quest()?),
            "games" => json(self.games()?),
            "create" => self.create(read(arguments)?).and_then(json),
            "invent" => json(self.invent(read(arguments)?)?),
            "open" => self.open(&read::<library::One>(arguments)?.id).and_then(json),
            "close" => self.close().and_then(json),
            "save" => self.save().and_then(json),
            "delete" => self.delete(&read::<library::One>(arguments)?.id).and_then(json),
            "branch" => self.branch(read(arguments)?).and_then(json),
            "check" => self.check().and_then(json),
            "copies" => self.copies().and_then(json),
            "pulse" => json(self.pulse()),
            "clock" => self.play()?.set_clock(read(arguments)?).and_then(json),
            "place" => self.place(read(arguments)?).and_then(json),
            "towns" => self.towns(read(arguments)?).and_then(json),
            "compare" => self.compare(read(arguments)?).and_then(json),
            "person" => self.person(read(arguments)?).and_then(json),
            "events" => self.events(read(arguments)?).and_then(json),
            "event" => self.event(read(arguments)?).and_then(json),
            "series" => self.series(read(arguments)?).and_then(json),
            "summary" => self.summary(read(arguments)?).and_then(json),
            "economy" => self.economy(read(arguments)?).and_then(json),
            "budget" => self.budget(read(arguments)?).and_then(json),
            "bank" => self.bank(read(arguments)?).and_then(json),
            "trade" => self.trade(read(arguments)?).and_then(json),
            "companies" => self.companies(read(arguments)?).and_then(json),
            "society" => self.society(read(arguments)?).and_then(json),
            "services" => self.services(read(arguments)?).and_then(json),
            "safety" => self.safety(read(arguments)?).and_then(json),
            "migration" => self.migration(read(arguments)?).and_then(json),
            "indicator" => self.indicator(read(arguments)?).and_then(json),
            "rules" => json(crate::government::all_rules()),
            "government" => self.government(read(arguments)?).and_then(json),
            "bill" => self.bill(read(arguments)?).and_then(json),
            "preview" => self.preview(read(arguments)?).and_then(json),
            "works" => self.works(read(arguments)?).and_then(json),
            "office" => self.office().and_then(json),
            "locals" => self.locals(read(arguments)?).and_then(json),
            "decisions" => self.decisions().and_then(json),
            "month" => self.month_of_mine().and_then(json),
            "act" => self.act(&arguments).and_then(json),
            "report" => self.report(&read(arguments)?).and_then(json),
            "electionRules" => json(crate::elections::rules()),
            "vote" => self.vote(read(arguments)?).and_then(json),
            "electorate" => self.electorate(read(arguments)?).and_then(json),
            "career" => self.career().and_then(json),
            "campaign" => self.campaign().and_then(json),
            "movements" => self.movements(read(arguments)?).and_then(json),
            "step" => self.take_step(&arguments).and_then(json),
            "worldRules" => json(crate::affairs::rules()),
            "relations" => self.relations(read(arguments)?).and_then(json),
            "tie" => self.tie(&read(arguments)?).and_then(json),
            "negotiation" => self.negotiation(&read(arguments)?).and_then(json),
            "organizations" => self.organizations(&read(arguments)?).and_then(json),
            "forces" => self.forces(read(arguments)?).and_then(json),
            "conflicts" => self.conflicts(&read(arguments)?).and_then(json),
            "conflict" => self.conflict(&read(arguments)?).and_then(json),
            "energy" => self.energy(read(arguments)?).and_then(json),
            "changes" => self.changes().and_then(json),
            "workRules" => json(crate::lives::rules()),
            "life" => self.life().and_then(json),
            "work" => self.work().and_then(json),
            "legacy" => self.legacy().and_then(json),
            "story" => self.story().and_then(json),
            "circle" => self.circle(read(arguments)?).and_then(json),
            "bond" => self.bond(read(arguments)?).and_then(json),
            "doors" => self.doors().and_then(json),
            "matters" => self.matters().and_then(json),
            "plots" => self.plots().and_then(json),
            "account" => self.account().and_then(json),
            "supply" => self.supply(read(arguments)?).and_then(json),
            "families" => self.families().and_then(json),
            "provide" => self.provide(&arguments).and_then(json),
            "public" => self.public().and_then(json),
            "rehearse" => self.rehearse(read(arguments)?).and_then(json),
            "ages" => self.ages(read(arguments)?).and_then(json),
            "charter" => self.charter(read(arguments)?).and_then(json),
            "rule" => self.rule(&arguments).and_then(json),
            "calling" => self.calling().and_then(json),
            "back" => self.back().and_then(json),
            "warroom" => self.warroom(read(arguments)?).and_then(json),
            "command" => self.command(&arguments).and_then(json),
            "planet" => self.planet(read(arguments)?).and_then(json),
            "decideFar" => self.decide_far(&arguments).and_then(json),
            "biography" => self.biography().and_then(json),
            "street" => self.street().and_then(json),
            "tale" => self.tale(&arguments).and_then(json),
            "liveOn" => self.live_on(&arguments).and_then(json),
            "free" => self.free(read(arguments)?).and_then(json),
            "shape" => self.shape(&read(arguments)?).and_then(json),
            "undo" => self.undo().and_then(json),
            "foresee" => self.foresee(&read(arguments)?).and_then(json),
            "institutionRules" => json(crate::institutions::rules()),
            "justice" => self.justice(read(arguments)?).and_then(json),
            "media" => self.media(read(arguments)?).and_then(json),
            "network" => self.network().and_then(json),
            "postPreview" => self.post_preview(&read(arguments)?).and_then(json),
            "lobby" => self.lobby(read(arguments)?).and_then(json),
            "agencies" => self.agencies(read(arguments)?).and_then(json),
            "intelligence" => self.intelligence(read(arguments)?).and_then(json),
            "plan" => self.plan(&read(arguments)?).and_then(json),
            "measure" => self.measure(&arguments).and_then(json),
            "horizonRules" => json(crate::horizon::rules()),
            "science" => self.science(read(arguments)?).and_then(json),
            "environment" => self.environment(read(arguments)?).and_then(json),
            "outbreak" => self.outbreak(read(arguments)?).and_then(json),
            "market" => self.market(read(arguments)?).and_then(json),
            "asset" => self.asset(&read(arguments)?).and_then(json),
            "firm" => self.firm().and_then(json),
            "posting" => self.posting().and_then(json),
            "beginForecast" => self.begin_forecast(read(arguments)?).and_then(json),
            "forecast" => self.forecast(read(arguments)?).and_then(json),
            "stopForecast" => self.stop_forecast().and_then(json),
            "advisers" => self.advisers().and_then(json),
            "advise" => self.advise(&read(arguments)?).and_then(json),
            "askAdviser" => self.ask_adviser(&arguments).and_then(json),
            "culture" => self.culture(read(arguments)?).and_then(json),
            "custom" => self.custom(&arguments).and_then(json),
            "planAhead" => self.plan_ahead(&arguments).and_then(json),
            "venture" => self.venture(&arguments).and_then(json),
            "deal" => self.deal(&arguments).and_then(json),
            "past" => self.past(read(arguments)?).and_then(json),
            "search" => self.search(read(arguments)?).and_then(json),
            _ => Err(format!("The engine does not know the question “{name}”.")),
        }
    }

    fn describe_data(&self) -> Result<Value> {
        let data = self.data()?;
        let geography = &data.geography;
        let countries: Vec<Value> = geography
            .country_ids()
            .map(|id| {
                let (country, at) = (geography.country(id), id.index());
                let (regions, towns) = (geography.regions_of(id), geography.municipalities_of(id));
                json!({
                    "code": country.code, "name": country.name, "namePt": country.name_pt, "continent": country.continent,
                    "standing": country.standing as u8, "regionWord": country.region_word, "townWord": country.municipality_word,
                    "regions": [regions.start, regions.end], "towns": [towns.start, towns.end],
                    "label": [data.shapes.country_labels[at * 2], data.shapes.country_labels[at * 2 + 1]], "room": data.shapes.country_room[at],
                    "color": data.shapes.country_colors[at],
                })
            })
            .collect();
        let regions: Vec<Value> = geography
            .regions
            .iter()
            .enumerate()
            .map(|(at, region)| {
                let label = [data.shapes.region_labels[at * 2], data.shapes.region_labels[at * 2 + 1]];
                json!([
                    region.name,
                    region.country.0,
                    label[0],
                    label[1],
                    data.shapes.region_room[at],
                    data.shapes.region_codes[at]
                ])
            })
            .collect();
        let areas: Vec<Value> =
            geography.areas.iter().map(|a| json!([a.name, a.name_pt, a.note, a.longitude, a.latitude])).collect();
        let sources: Vec<Value> =
            data.provenance.sources.iter().map(|s| json!([s.name, s.licence, s.credit, s.address])).collect();
        Ok(json!({
            "version": data.provenance.version, "countries": countries, "regions": regions, "areas": areas, "sources": sources,
            "towns": geography.municipalities.names.len(), "places": geography.localities.names.len(),
            "people": geography.facts.column(sp_geo::Field::Population).iter().sum::<i64>(),
        }))
    }
}

pub(crate) fn read<T: DeserializeOwned>(arguments: Value) -> Result<T> {
    serde_json::from_value(arguments).map_err(|why| format!("The question is not right: {why}."))
}
