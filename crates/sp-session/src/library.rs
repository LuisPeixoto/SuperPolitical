//! The games of this computer: list, create, open, copy and delete.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{Date, MunicipalityId, PersonId, Place, Random, Seed};
use sp_engine::World;
use sp_engine::scenario::Scenario;
use sp_people::{NewPlayer, Sex, Traits, traits};
use sp_save::{Game, Rules};

use crate::{Day, Play, Result, Session};

const EXTENSION: &str = "world";

#[derive(Deserialize)]
pub struct One {
    pub id: String,
}

/// How far a new world is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Creating {
    #[default]
    Nothing,
    Reading,
    Filling,
    Checking,
    Saving,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Create {
    seed: String,
    start: Day,
    /// Without a character, it is the world alone.
    player: Option<Character>,
    /// Nobody can go back and play again from a past day.
    #[serde(default)]
    forward: bool,
    /// The player changes what they want, and the world goes on from there.
    #[serde(default)]
    free: bool,
    /// The day of the past it begins on, and not `start`.
    #[serde(default)]
    base: Option<String>,
    /// The name of the file of a scenario, which says when and from what it begins.
    #[serde(default)]
    scenario: Option<String>,
}

/// A character as the interface sends it and gets it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Character {
    given: String,
    family: String,
    female: bool,
    birth: Day,
    town: u32,
    traits: CharacterTraits,
    mortal: bool,
    /// The office they begin with, by its name in the rules.
    #[serde(default)]
    office: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CharacterTraits {
    looks: Vec<u8>,
    beliefs: [u8; traits::BELIEFS],
    nature: [u8; traits::NATURES],
    skills: [u8; traits::SKILLS],
    profession: u8,
    degree: u8,
    goals: Vec<u8>,
}

#[derive(Deserialize)]
pub struct Invent {
    country: u32,
    /// Another number, another person.
    number: u32,
    female: Option<bool>,
}

#[derive(Deserialize)]
pub struct Branch {
    id: String,
    /// Without a day, it is a copy of the game as it is.
    day: Option<Day>,
}

pub fn traits_json(traits: &Traits) -> Value {
    json!({
        "looks": looks_json(traits), "beliefs": traits.beliefs, "nature": traits.nature, "skills": traits.skills,
        "profession": traits.profession, "degree": traits.degree, "goals": traits.goals,
    })
}

pub fn looks_json(traits: &Traits) -> Value {
    let l = &traits.looks;
    json!([
        l.skin,
        l.hair,
        l.cut,
        l.face,
        l.eyes,
        l.eye_color,
        u8::from(l.glasses),
        l.beard,
        u8::from(l.earrings),
        l.clothes
    ])
}

impl CharacterTraits {
    fn build(self) -> Result<Traits> {
        let [skin, hair, cut, face, eyes, eye_color, glasses, beard, earrings, clothes] = self.looks[..] else {
            return Err("This face cannot be drawn.".into());
        };
        let (glasses, earrings) = (glasses == 1, earrings == 1);
        let looks = traits::Looks { skin, hair, cut, face, eyes, eye_color, glasses, beard, earrings, clothes };
        let Self { beliefs, nature, skills, profession, degree, goals, .. } = self;
        Ok(Traits { looks, beliefs, nature, skills, profession, degree, goals })
    }
}

/// The description of a game, for the list of games: who, where and in which office, on the day of the save.
pub fn describe(world: &World, fixed: &Value) -> String {
    let (geography, state) = (world.geography(), world.state());
    let mut about = fixed.clone();
    if let Some(player) = state.people.player() {
        about["name"] = json!(state.people.name(geography, player.person));
        about["looks"] = looks_json(&player.traits);
        about["female"] = json!(state.people.sex(player.person) == Sex::Female);
        about["birth"] = json!(state.people.birth(player.person).days());
        about["alive"] = json!(state.people.is_alive(player.person));
        about["town"] = json!(geography.municipalities.names[player.home.index()]);
        about["profession"] = json!(player.traits.profession);
        about["office"] =
            json!(state.offices.post(geography, player.person).map(|place| crate::places::name(geography, place)));
    }
    // What waits for the player when they come back, said by who is waiting.
    if let Some((text, who)) = crate::story::hook(world) {
        (about["hook"], about["who"]) = (text, who);
    }
    about["people"] = json!(state.population.of_towns(0..geography.municipalities.names.len()));
    about.to_string()
}

impl Session {
    pub(crate) fn games(&self) -> Result<Value> {
        let data = self.data()?;
        let open = self.play.read().ok().and_then(|play| play.clone());
        let mut found: Vec<(u64, Value)> = Vec::new();
        let files = match std::fs::read_dir(&self.home) {
            Ok(files) => files,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(json!([])),
            Err(error) => return Err(format!("The folder of the games could not be read: {error}.")),
        };
        for file in files.flatten() {
            let path = file.path();
            let id = path.file_stem().and_then(|name| name.to_str()).unwrap_or_default().to_string();
            if path.extension().is_none_or(|extension| extension != EXTENSION) || !is_id(&id) {
                continue;
            }
            let details = file.metadata().ok();
            let size = details.as_ref().map_or(0, std::fs::Metadata::len);
            let when = details
                .and_then(|d| d.modified().ok())
                .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |at| at.as_secs());
            let mut game = json!({ "id": id, "size": size, "when": when });
            let mut fill = |seed: Seed, start: Date, day: Date, forward: bool, about: Value| {
                game["seed"] = json!(seed.to_string());
                game["start"] = json!(start.days());
                game["day"] = json!(day.days());
                game["forward"] = json!(forward);
                game["about"] = about;
            };
            if let Some(play) = open.as_ref().filter(|play| play.id == id) {
                let about =
                    play.look(|world| (world.seed(), world.start(), world.today(), describe(world, &play.about)))?;
                fill(about.0, about.1, about.2, play.forward, serde_json::from_str(&about.3).unwrap_or_default());
                game["open"] = json!(true);
            } else {
                match Game::glance(&path) {
                    Ok(glance) => {
                        let about = serde_json::from_str(&glance.about).unwrap_or_default();
                        fill(glance.seed, glance.start, glance.day, glance.forward, about);
                        game["from"] = json!(glance.from.days());
                        game["old"] = json!(glance.old);
                        let base = game["about"]["base"].as_str().unwrap_or("today").to_owned();
                        // Making the data of a past year only to list a game would take long: it is checked when the game opens.
                        if base == "today" && glance.package != data.fingerprint.0 && !glance.old {
                            game["problem"] = json!("This game was started with another version of the world data.");
                        }
                    }
                    Err(why) => game["problem"] = json!(why.to_string()),
                }
            }
            found.push((when, game));
        }
        found.sort_by_key(|(when, game)| (std::cmp::Reverse(*when), game["id"].to_string()));
        Ok(json!(found.into_iter().map(|(_, game)| game).collect::<Vec<_>>()))
    }

    /// Creates a world, checks that every total closes, saves it and leaves it open.
    pub(crate) fn create(&self, new: Create) -> Result<Value> {
        self.close()?;
        let result = self.create_steps(new);
        self.step(Creating::Nothing);
        result
    }

    fn step(&self, step: Creating) {
        *self.creating.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = step;
    }

    fn create_steps(&self, new: Create) -> Result<Value> {
        self.step(Creating::Reading);
        let scenario = match &new.scenario {
            Some(id) => Some(Scenario::read(&self.scenario_text(id)?)?),
            None => None,
        };
        let base = scenario.as_ref().map(|one| one.base.clone()).or(new.base).unwrap_or_else(|| "today".into());
        let data = self.base(&base)?;
        let past = sp_geo::past::past_year(&base);
        let Day(mut start) = new.start;
        if let Some(day) = past.and_then(|year| year.start.parse().ok()) {
            start = day;
        }
        if let Some(day) = scenario.as_ref().and_then(Scenario::start) {
            start = day;
        }
        if !(1945..=2100).contains(&start.year()) {
            return Err("A world begins between 1945 and 2100.".into());
        }
        let text = scenario.as_ref().map_or(new.seed.trim(), |one| one.seed.trim());
        if text.is_empty() || text.chars().count() > 60 {
            return Err("Write a seed with up to 60 letters.".into());
        }
        let seed: Seed = text.parse().unwrap_or_else(|never| match never {});
        let player = match new.player {
            None => None,
            Some(character) => Some(self.player_of(character, start)?),
        };
        self.step(Creating::Filling);
        let about = json!({ "mode": if new.free { "sandbox" } else if player.is_some() { "career" } else { "observer" }, "seedText": text, "base": base, "scenario": scenario.as_ref().map(|one| one.name.clone()) });
        let mut world = World::new(data.geography.clone(), data.fingerprint, seed, start, player);
        if let Some(year) = past {
            world.begin_in_the_past(year);
        }
        if let Some(problem) = scenario.as_ref().and_then(|one| world.begin_scenario(one).into_iter().next()) {
            return Err(format!("The scenario has something that cannot be: {}.", problem.what));
        }
        if world.state().story.is_some() {
            for text in self.chosen_scenes() {
                // A scenario that brings the same scenes is not a reason to stop.
                let _ = world.add_scenes(&text);
            }
        }
        if new.free {
            world.set_free();
        }
        self.step(Creating::Checking);
        if let Some(fault) = world.verify().first() {
            return Err(format!("The new world is not right: {fault}."));
        }
        self.step(Creating::Saving);
        std::fs::create_dir_all(&self.home)
            .map_err(|why| format!("The folder of the games could not be created: {why}."))?;
        let (id, path) = self.free_name()?;
        let rules = Rules { countries: (base != "today").then_some(base.as_str()), forward: new.forward };
        let description = describe(&world, &about);
        let game = Game::create(&path, &mut world, data.geography.clone(), data.fingerprint, rules, &description)
            .map_err(|why| {
                // Half a game is of no use to anyone.
                let _ = std::fs::remove_file(&path);
                why.to_string()
            })?;
        self.begin(Play::start(id, path, about, new.forward, game, world)?)
    }

    /// A character of the interface as somebody of the world, or why they cannot be.
    pub(crate) fn player_of(&self, character: Character, start: Date) -> Result<NewPlayer> {
        let player = NewPlayer {
            given: character.given,
            family: character.family,
            sex: if character.female { Sex::Female } else { Sex::Male },
            birth: character.birth.0,
            home: MunicipalityId(character.town),
            traits: character.traits.build()?,
            mortal: character.mortal,
            office: character.office,
        };
        match player.fault(&self.data()?.geography, start) {
            Some(fault) => Err(fault.into()),
            None => Ok(player),
        }
    }

    fn begin(&self, play: Play) -> Result<Value> {
        let pulse = play.pulse();
        *self.play.write().map_err(|_| "The game stopped by mistake. Open it again.")? = Some(Arc::new(play));
        Ok(pulse)
    }

    /// A person of a country nobody has met, to start a character from.
    pub(crate) fn invent(&self, new: Invent) -> Result<Value> {
        let geography = &self.data()?.geography;
        let country = geography.countries.get(new.country as usize).ok_or("There is no such country.")?;
        let culture = &geography.cultures[usize::from(country.culture)];
        let mut random = Random::new(Seed::new(u64::from(new.country)), u32::MAX, new.number, Date::from_days(0));
        let female = new.female.unwrap_or_else(|| random.chance(1, 2));
        let sex = if female { Sex::Female } else { Sex::Male };
        let traits = traits::of(Seed::new(u64::from(new.country) + 1), PersonId(new.number), sex, culture);
        let names = if female { &culture.female } else { &culture.male };
        Ok(json!({
            "given": random.pick(names), "family": random.pick(&culture.family), "female": female, "age": 24 + random.below(30),
            "traits": traits_json(&traits),
        }))
    }

    pub(crate) fn open(&self, id: &str) -> Result<Value> {
        self.close()?;
        let path = self.path(id)?;
        let glance = Game::glance(&path).map_err(|why| why.to_string())?;
        let saved: Value = serde_json::from_str(&glance.about).unwrap_or_default();
        let data = self.base_of(&saved)?;
        let (game, world) =
            Game::open(&path, |_| (data.geography.clone(), data.fingerprint)).map_err(|why| why.to_string())?;
        let about = json!({ "mode": saved["mode"], "seedText": saved["seedText"], "base": data.id, "scenario": saved["scenario"] });
        self.begin(Play::start(id.to_string(), path, about, glance.forward, game, world)?)
    }

    pub(crate) fn close(&self) -> Result<Value> {
        if let Ok(play) = self.play() {
            play.rest()?;
        }
        // The file is free when the last question about it is answered.
        drop(self.play.write().map_err(|_| "The game stopped by mistake. Open it again.")?.take());
        Ok(Value::Null)
    }

    pub(crate) fn save(&self) -> Result<Value> {
        let play = self.play()?;
        play.save()?;
        Ok(play.pulse())
    }

    /// Deletes a game for good. The interface asks first.
    pub(crate) fn delete(&self, id: &str) -> Result<Value> {
        let path = self.path(id)?;
        if self.play.read().is_ok_and(|play| play.as_ref().is_some_and(|play| play.id == id)) {
            self.close()?;
        }
        // Only what is a game is deleted, whatever its name is.
        Game::delete(&path).map_err(|why| why.to_string())?;
        Ok(Value::Null)
    }

    /// Another game out of this one, as it is or as it was on a day.
    pub(crate) fn branch(&self, new: Branch) -> Result<Value> {
        let (id, path) = self.free_name()?;
        let open = self.play.read().ok().and_then(|play| play.clone()).filter(|play| play.id == new.id);
        let copy = |game: &Game, today: Date, forward: bool, about: &str| -> Result<()> {
            let day = new.day.map_or(today, |Day(day)| day);
            if forward && day != today {
                return Err("This game was created without a way back.".into());
            }
            game.branch(&path, day, about).map_err(|why| why.to_string())
        };
        match open {
            Some(play) => {
                play.save()?;
                let (today, about) = play.look(|world| (world.today(), describe(world, &play.about)))?;
                copy(&play.disk(), today, play.forward, &about)?;
            }
            None => {
                let from = self.path(&new.id)?;
                let glance = Game::glance(&from).map_err(|why| why.to_string())?;
                let data = self.base_of(&serde_json::from_str(&glance.about).unwrap_or_default())?;
                let (game, _) =
                    Game::open(&from, |_| (data.geography.clone(), data.fingerprint)).map_err(|why| why.to_string())?;
                copy(&game, glance.day, glance.forward, &glance.about)?;
            }
        }
        Ok(json!(id))
    }

    /// Looks for faults in the open game.
    pub(crate) fn check(&self) -> Result<Value> {
        let play = self.play()?;
        play.save()?;
        let mut faults = play.look(World::verify)?;
        faults.extend(play.disk().verify().map_err(|why| why.to_string())?);
        Ok(json!({ "faults": faults, "events": play.record().count_events().map_err(|why| why.to_string())? }))
    }

    pub(crate) fn copies(&self) -> Result<Value> {
        let days = self.play()?.record().copies().map_err(|why| why.to_string())?;
        Ok(json!(days.into_iter().map(Date::days).collect::<Vec<_>>()))
    }

    pub(crate) fn pulse(&self) -> Value {
        let creating = *self.creating.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if creating != Creating::Nothing {
            return json!({ "creating": creating as u8 });
        }
        self.play.read().ok().and_then(|play| play.clone()).map_or(Value::Null, |play| play.pulse())
    }

    /// The data a game was made from, by what it says about itself. A wrong word there only gives a package that is not the one of the game.
    fn base_of(&self, about: &Value) -> Result<crate::scenarios::Base> {
        self.base(about["base"].as_str().unwrap_or("today"))
    }

    fn path(&self, id: &str) -> Result<PathBuf> {
        // The name comes from the interface: it can only be one we gave, never a path.
        let path = self.home.join(format!("{id}.{EXTENSION}"));
        if is_id(id) && path.is_file() { Ok(path) } else { Err("This game is not here any more.".into()) }
    }

    fn free_name(&self) -> Result<(String, PathBuf)> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis());
        (0..1000)
            .map(|extra| format!("game-{}", now + extra))
            .map(|id| (id.clone(), self.home.join(format!("{id}.{EXTENSION}"))))
            .find(|(_, path)| !Path::exists(path))
            .ok_or_else(|| "There is no name left for another game.".into())
    }
}

fn is_id(text: &str) -> bool {
    !text.is_empty() && text.len() <= 64 && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// The place somebody governs, for the interface.
pub fn post_json(world: &World, person: PersonId) -> Option<(Place, Date, u8)> {
    let place = world.state().offices.post(world.geography(), person)?;
    world.state().offices.holder(world.geography(), place).map(|(_, since, terms)| (place, since, terms))
}
