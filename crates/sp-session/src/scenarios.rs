//! Scenarios of the player and of others: read, checked, tried for thirty years and kept in a folder of their own. A file of a stranger is only data.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::codec::Fingerprint;
use sp_core::{Date, EventKind, Place, Seed};
use sp_engine::World;
use sp_engine::scenario::{Aim, LARGEST, Problem, Scenario};
use sp_geo::Geography;
use sp_geo::past::{past_year, past_years};

use crate::places::name;
use crate::{Result, Session};

const EXTENSION: &str = "spscene";
/// Years of a trial.
const TRIAL: u32 = 30;

/// A trial that is running, or what it found.
#[derive(Clone)]
pub struct Trial {
    days: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
    answer: Arc<Mutex<Option<Value>>>,
}

/// What a game starts from: the data of a day, with a print that no other day has.
#[derive(Clone)]
pub struct Base {
    pub id: String,
    pub geography: Arc<Geography>,
    pub fingerprint: Fingerprint,
}

#[derive(Deserialize)]
pub struct TextOf {
    text: String,
    /// The name of the file, when it already has one.
    #[serde(default)]
    id: Option<String>,
    /// The country whose parties and head the answer has.
    #[serde(default)]
    country: Option<u32>,
}

#[derive(Deserialize)]
pub struct FileOf {
    id: String,
}

#[derive(Deserialize)]
pub struct TurnOf {
    id: String,
    on: bool,
}

fn is_id(text: &str) -> bool {
    !text.is_empty() && text.len() <= 64 && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// A name of a file out of the name of a scenario, with nothing that a system would not accept.
fn id_of(name: &str) -> String {
    let plain: String = sp_geo::geography::plain(name)
        .chars()
        .map(|letter| if letter.is_ascii_alphanumeric() { letter } else { '-' })
        .collect();
    let short: String = plain.split('-').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-");
    let short: String = short.chars().take(48).collect();
    if short.is_empty() { "scenario".into() } else { short }
}

fn aim_json(world: &World, aim: &Aim) -> Value {
    json!({ "kind": aim.kind, "country": aim.country.map(|id| name(world.geography(), Place::Country(id))), "bloc": aim.bloc, "value": aim.value, "below": aim.below,
        "years": aim.years, "main": aim.main, "months": aim.months, "done": aim.done.map(Date::days), "now": world.measure_of(aim), "holds": world.holds(aim) })
}

pub fn quest(world: &World) -> Value {
    world.state().quest.as_ref().map_or(Value::Null, |quest| {
        json!({ "name": quest.name, "story": quest.story, "aims": quest.aims.iter().map(|aim| aim_json(world, aim)).collect::<Vec<_>>() })
    })
}

impl Session {
    fn scenes(&self) -> PathBuf {
        self.home().join("scenarios")
    }

    /// The data of a day: today, or one of the past years. The last one that was asked for is kept, because it is large.
    pub(crate) fn base(&self, id: &str) -> Result<Base> {
        let data = self.data()?;
        if id == "today" {
            return Ok(Base { id: id.into(), geography: data.geography.clone(), fingerprint: data.fingerprint });
        }
        let year = past_year(id).ok_or("There is no such day to begin on.")?;
        let mut kept = self.kept_base().lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(base) = kept.as_ref().filter(|base| base.id == id) {
            return Ok(base.clone());
        }
        // Two packages with the same places and other people are not the same package.
        let print = [&data.fingerprint.0[..], year.id.as_bytes(), include_bytes!("../../../data/history/history.json")];
        let base = Base {
            id: id.into(),
            geography: Arc::new(data.geography.as_of(year)),
            fingerprint: Fingerprint::of(&print.concat()),
        };
        *kept = Some(base.clone());
        Ok(base)
    }

    pub(crate) fn past_days(&self) -> Value {
        let day = |text: &str| text.parse::<Date>().map(Date::days).unwrap_or_default();
        json!(past_years().iter().map(|year| json!({ "id": year.id, "start": day(&year.start), "pt": year.pt, "en": year.en, "notePt": year.note_pt, "noteEn": year.note_en })).collect::<Vec<_>>())
    }

    pub(crate) fn scenarios(&self) -> Result<Value> {
        let files = match std::fs::read_dir(self.scenes()) {
            Ok(files) => files,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(json!({ "folder": self.scenes(), "all": [] }));
            }
            Err(error) => return Err(format!("The folder of the scenarios could not be read: {error}.")),
        };
        let on = self.scenes_on();
        let mut all: Vec<Value> = files
            .flatten()
            .filter_map(|file| {
                let path = file.path();
                let id = path.file_stem()?.to_str()?.to_owned();
                let ours = path.extension().is_some_and(|extension| extension == EXTENSION) && is_id(&id);
                if !ours || file.metadata().ok()?.len() > LARGEST as u64 {
                    return None;
                }
                let read = std::fs::read_to_string(&path).map_err(|why| why.to_string());
                Some(match read.and_then(|text| Scenario::read(&text)) {
                    Ok(one) => json!({ "id": id, "name": one.name, "story": one.story, "author": one.author, "start": one.start().map(Date::days), "base": one.base, "goals": one.goals.len(), "changes": one.changes.len(), "scenes": one.scenes.len(), "on": on.contains(&id) }),
                    Err(why) => json!({ "id": id, "name": id, "problem": why }),
                })
            })
            .collect();
        all.sort_by_key(|one| one["name"].to_string());
        Ok(json!({ "folder": self.scenes(), "all": all }))
    }

    pub(crate) fn scenario_text(&self, id: &str) -> Result<String> {
        if id == crate::weeks::WEEK {
            return Ok(crate::weeks::text_now());
        }
        if !is_id(id) {
            return Err("This scenario is not here any more.".into());
        }
        let path = self.scenes().join(format!("{id}.{EXTENSION}"));
        let small = std::fs::metadata(&path).is_ok_and(|file| file.is_file() && file.len() <= LARGEST as u64);
        if !small {
            return Err("This scenario is not here any more.".into());
        }
        std::fs::read_to_string(path).map_err(|why| format!("The scenario could not be read: {why}."))
    }

    pub(crate) fn scenario(&self, of: FileOf) -> Result<Value> {
        let text = self.scenario_text(&of.id)?;
        let one = Scenario::read(&text)?;
        serde_json::to_value(&one).map_err(|why| why.to_string())
    }

    /// Says what is wrong with a scenario before anybody lives in it, down to the accounts of the first day.
    pub(crate) fn check_scenario(&self, of: TextOf) -> Result<Value> {
        let one = Scenario::read(&of.text)?;
        let (world, problems) = self.prepare(&one)?;
        let Some(world) = world else {
            return Ok(json!({ "problems": problems, "faults": [], "scenes": one.scene_faults() }));
        };
        let geography = world.geography();
        let empty = geography
            .country_ids()
            .filter(|&id| world.state().economy.nations[id.index()].active)
            .filter(|&id| world.state().offices.holder(geography, Place::Country(id)).is_none())
            .count();
        let towns = (0..geography.municipalities.names.len()).map(sp_core::MunicipalityId::from_index);
        let without = towns
            .filter(|&town| world.state().population.of(town) > 0)
            .filter(|&town| world.state().offices.holder(geography, Place::Municipality(town)).is_none())
            .count();
        let leaderless = world
            .state()
            .governments
            .nations
            .iter()
            .flat_map(|nation| &nation.parliament.parties)
            .filter(|party| party.leader.is_none())
            .count();
        let blocs: Vec<Value> = world
            .state()
            .affairs
            .blocs
            .iter()
            .map(|bloc| {
                let codes = bloc.members.iter().map(|&id| geography.country(id).code.as_str());
                json!({ "number": bloc.number, "members": codes.collect::<Vec<_>>() })
            })
            .collect();
        let about = of.country.map(sp_core::CountryId).filter(|id| id.index() < geography.countries.len());
        let parties = about.map(|id| {
            let parties = &world.state().governments.nations[id.index()].parliament.parties;
            let line = |one: &sp_government::Party| json!({ "kind": one.kind, "liked": one.liked as f64 / 10_000.0 });
            parties.iter().map(line).collect::<Vec<_>>()
        });
        let head = about
            .and_then(|id| world.state().offices.holder(geography, Place::Country(id)))
            .map(|(person, ..)| crate::people::card(&world, person));
        Ok(
            json!({ "problems": problems, "faults": world.verify(), "empty": empty, "mayors": without, "parties": parties, "blocs": blocs, "head": head, "leaderless": leaderless, "quest": quest(&world), "scenes": one.scene_faults() }),
        )
    }

    /// The world of a scenario on its first day, or why there is none.
    fn prepare(&self, one: &Scenario) -> Result<(Option<World>, Vec<Problem>)> {
        let early = one.problems(&self.data()?.geography);
        let Some(start) = one.start().filter(|_| one.base == "today" || one.past().is_some()) else {
            return Ok((None, early));
        };
        let base = self.base(&one.base)?;
        let seed: Seed = one.seed.parse().unwrap_or_else(|never| match never {});
        let mut world = World::new(base.geography, base.fingerprint, seed, start, None);
        if let Some(year) = one.past() {
            world.begin_in_the_past(year);
        }
        let problems = world.begin_scenario(one);
        Ok((Some(world), problems))
    }

    /// Names of the scenarios whose scenes enter every new life.
    fn scenes_on(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.home().join("scenes-on.json")).unwrap_or_default();
        let ids: Vec<String> = serde_json::from_str(&text).unwrap_or_default();
        ids.into_iter().filter(|id| is_id(id)).take(sp_story::packs::MOST - 1).collect()
    }

    pub(crate) fn turn_scenes(&self, of: &TurnOf) -> Result<Value> {
        let one = Scenario::read(&self.scenario_text(&of.id)?)?;
        if let Some(fault) = one.scene_faults().first() {
            return Err(fault.clone());
        }
        let mut on = self.scenes_on();
        on.retain(|id| *id != of.id);
        if of.on {
            on.push(of.id.clone());
        }
        let failed = |why: std::io::Error| format!("The choice could not be saved: {why}.");
        std::fs::create_dir_all(self.home()).map_err(failed)?;
        std::fs::write(self.home().join("scenes-on.json"), json!(on).to_string()).map_err(failed)?;
        Ok(Value::Null)
    }

    /// The scenes that enter a new life. One that cannot be read any more is left out, and the game begins without it.
    pub(crate) fn chosen_scenes(&self) -> Vec<String> {
        let read = |id: &String| Scenario::read(&self.scenario_text(id).ok()?).ok()?.pack();
        self.scenes_on().iter().filter_map(read).collect()
    }

    pub(crate) fn save_scenario(&self, of: TextOf) -> Result<Value> {
        let one = Scenario::read(&of.text)?;
        let folder = self.scenes();
        let failed = |why: std::io::Error| format!("The scenario could not be saved: {why}.");
        std::fs::create_dir_all(&folder).map_err(failed)?;
        let id = match of.id {
            Some(id) if is_id(&id) && folder.join(format!("{id}.{EXTENSION}")).is_file() => id,
            _ => {
                let first = id_of(&one.name);
                (0..1000)
                    .map(|at| if at == 0 { first.clone() } else { format!("{first}-{at}") })
                    .find(|id| !folder.join(format!("{id}.{EXTENSION}")).exists())
                    .ok_or("There is no name left for another scenario.")?
            }
        };
        let text = serde_json::to_string_pretty(&one).map_err(|why| why.to_string())?;
        let path = folder.join(format!("{id}.{EXTENSION}"));
        let part = folder.join(format!("{id}.part"));
        std::fs::write(&part, format!("{text}\n")).and_then(|()| std::fs::rename(&part, &path)).map_err(failed)?;
        Ok(json!({ "id": id, "path": path }))
    }

    pub(crate) fn delete_scenario(&self, of: FileOf) -> Result<Value> {
        // Only what can be read as a scenario is deleted, whatever its name is.
        Scenario::read(&self.scenario_text(&of.id)?)?;
        std::fs::remove_file(self.scenes().join(format!("{}.{EXTENSION}", of.id)))
            .map_err(|why| format!("The scenario could not be deleted: {why}."))?;
        Ok(Value::Null)
    }

    /// Lives thirty years of a scenario without anybody in it, and says what came of it.
    pub(crate) fn try_scenario(&self, of: TextOf) -> Result<Value> {
        let one = Scenario::read(&of.text)?;
        let (world, problems) = self.prepare(&one)?;
        let Some(mut world) = world.filter(|_| problems.is_empty()) else { return Ok(json!({ "problems": problems })) };
        let trial = Trial { days: Arc::default(), stop: Arc::default(), answer: Arc::default() };
        self.set_trial(Some(trial.clone()));
        std::thread::Builder::new()
            .name("trial".into())
            .stack_size(16 << 20)
            .spawn(move || {
                let mut counts = [0_u32; 6];
                for _ in 0..TRIAL * 365 {
                    if trial.stop.load(Ordering::Relaxed) {
                        return;
                    }
                    world.advance();
                    for (_, event) in world.log().iter() {
                        let at = match event.kind {
                            EventKind::RecessionBegan => 0,
                            EventKind::GovernmentFell => 1,
                            EventKind::ConflictBegan => 2,
                            EventKind::CoupHappened => 3,
                            EventKind::BlocJoined | EventKind::BlocLeft => 4,
                            EventKind::DebtDefaulted => 5,
                            _ => continue,
                        };
                        counts[at] += 1;
                    }
                    world.forget_events();
                    trial.days.fetch_add(1, Ordering::Relaxed);
                }
                let answer = json!({ "faults": world.verify(), "counts": counts, "quest": quest(&world), "day": world.today().days() });
                *trial.answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
            })
            .map_err(|why| format!("The trial could not begin: {why}."))?;
        Ok(json!({ "problems": [] }))
    }

    pub(crate) fn trial(&self) -> Value {
        let Some(trial) = self.kept_trial() else { return json!({ "running": false, "answer": null }) };
        let answer = trial.answer.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let done = f64::from(trial.days.load(Ordering::Relaxed)) * 100.0 / f64::from(TRIAL * 365);
        json!({ "running": answer.is_none(), "done": done, "answer": answer })
    }

    pub(crate) fn stop_trial(&self) -> Value {
        self.set_trial(None);
        json!({ "running": false, "answer": null })
    }

    fn kept_trial(&self) -> Option<Trial> {
        self.trials().lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn set_trial(&self, trial: Option<Trial>) {
        let mut now = self.trials().lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(old) = now.take() {
            old.stop.store(true, Ordering::Relaxed);
        }
        *now = trial;
    }

    pub(crate) fn quest(&self) -> Result<Value> {
        self.play()?.look(quest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_of_a_file_is_only_letters() {
        assert_eq!(id_of("América do Sul unida"), "america-do-sul-unida");
        assert_eq!(id_of("../../etc/passwd"), "etc-passwd");
        assert_eq!((id_of("世界"), id_of("  ")), ("scenario".into(), "scenario".into()));
        assert!(is_id(&id_of(&"x y".repeat(60))) && !is_id("../x") && !is_id(""));
    }
}
