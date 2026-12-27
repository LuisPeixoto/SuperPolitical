//! What the screens of a day show: what can be lived, the scene that is open, who is there and how it ended.

use serde_json::{Value, json};
use sp_core::{Date, MunicipalityId, PersonId};
use sp_engine::World;
use sp_people::Sex;
use sp_story::book::{Line, Named, Scene, Texts, book, tell};
use sp_story::{Card, Lived, Story, Tale};

use crate::people::card;
use crate::{Result, Session};

type Cast = [(String, PersonId)];

/// Finds the names of a text among who is in a scene.
struct Teller<'w> {
    named: Vec<(String, Named)>,
    world: &'w World,
}

impl<'w> Teller<'w> {
    fn new(world: &'w World, cast: &Cast) -> Self {
        let people = &world.state().people;
        let named = |name: &str, person: PersonId| {
            let full = people.name(world.geography(), person);
            let (given, family) = full.split_once(' ').unwrap_or((&full, ""));
            let female = people.sex(person) == Sex::Female;
            (name.to_owned(), Named { given: given.to_owned(), family: family.to_owned(), female })
        };
        let mut all: Vec<(String, Named)> = cast.iter().map(|(name, person)| named(name, *person)).collect();
        if let Some(player) = people.player() {
            all.push(named("me", player.person));
        }
        Self { named: all, world }
    }

    fn one(&self, text: &str) -> String {
        let find = |name: &str| self.named.iter().find(|(own, _)| own == name).map(|(_, named)| named);
        let geography = self.world.geography();
        let state = self.world.state();
        let home = state.elections.career.as_ref().map_or(MunicipalityId(0), |career| career.home);
        let places = |name: &str| match name {
            "city" => Some(geography.municipalities.names[home.index()].clone()),
            "region" => Some(geography.regions[geography.municipalities.regions[home.index()].index()].name.clone()),
            "country" => Some(geography.country(geography.country_of(home)).name.clone()),
            _ => None,
        };
        tell(text, &find, &places)
    }

    fn both(&self, pt: &str, en: &str) -> Value {
        json!({ "pt": self.one(pt), "en": self.one(en) })
    }

    fn texts(&self, texts: &Texts) -> Value {
        self.both(&texts.pt, &texts.en)
    }
}

fn cast_json(world: &World, story: &Story, cast: &Cast) -> Vec<Value> {
    cast.iter()
        .map(|(name, person)| {
            let bond = story.bond_of(*person);
            json!({
                "as": name, "person": card(world, *person), "key": bond.map(|bond| &bond.key), "known": bond.map(|bond| bond.known),
                "title": bond.and_then(|bond| bond.title.as_ref()).map(|(pt, en)| json!({ "pt": pt, "en": en })),
            })
        })
        .collect()
}

impl Session {
    /// The day of the player. Without a life to live there is none.
    pub(crate) fn story(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let Some(story) = world.state().story.as_ref() else { return Value::Null };
            let today = world.today();
            json!({
                "day": today.days(), "hour": story.hour, "tired": story.inner.tired, "peace": story.inner.peace, "tension": story.tension,
                "strength": world.state().governments.me.as_ref().map(|me| me.capital / 1_000),
                "cards": story.cards.iter().map(|one| card_json(world, story, one)).collect::<Vec<_>>(),
                "now": now(world, story),
                "last": last_answer(world, story, today),
                "lived": story.lived.iter().rev().take_while(|one| one.day == today).map(|one| lived(world, one)).collect::<Vec<_>>(),
                "told": story.told.iter().rev().filter(|one| today.days() - one.day.days() <= 1).filter_map(|one| {
                    let missed = book().scene(&one.scene)?.missed.as_ref()?;
                    Some(json!({ "day": one.day.days(), "text": Teller::new(world, &one.cast).both(&missed.pt, &missed.en) }))
                }).collect::<Vec<_>>(),
                "tomorrow": tomorrow(world, story, today),
                "promises": story.promises.iter().filter(|one| one.state == 0).map(|one| json!({
                    "to": card(world, one.to), "due": one.due.days(), "made": one.made.days(), "text": Teller::new(world, &[]).both(&one.pt, &one.en),
                })).collect::<Vec<_>>(),
            })
        })
    }

    pub(crate) fn tale(&self, arguments: &Value) -> Result<Value> {
        let tale: Tale = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let done = self.play()?.change(|world| world.live_scene(&tale))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }
}

fn card_json(world: &World, story: &Story, one: &Card) -> Value {
    let Some(scene) = book().scene(&one.scene) else { return Value::Null };
    let teller = Teller::new(world, &one.cast);
    json!({
        "scene": scene.id, "slot": one.slot, "set": scene.set, "state": one.state, "pull": scene.pull,
        "title": teller.texts(&scene.title), "teaser": teller.texts(&scene.teaser), "cast": cast_json(world, story, &one.cast),
    })
}

/// What can be seen and answered now. An answer that cannot be given is not shown: nobody misses what they do not know.
fn now(world: &World, story: &Story) -> Value {
    let Some((scene, beat, card)) = story.now() else { return Value::Null };
    let teller = Teller::new(world, &card.cast);
    let choices: Vec<Value> = beat
        .choices
        .iter()
        .enumerate()
        .filter(|(_, choice)| world.scene_allows(&choice.when, &card.cast))
        .map(|(at, choice)| {
            json!({ "at": at, "text": teller.both(&choice.pt, &choice.en), "hint": choice.hint.as_ref().map(|hint| teller.texts(hint)) })
        })
        .collect();
    // What the player writes with their own hand stays on the paper, line by line.
    let written: Vec<Value> = if scene.id.starts_with("write-") {
        let path = story.running.as_ref().map(|run| run.path.as_slice()).unwrap_or_default();
        path.iter().filter_map(|(beat, at)| answer(scene, beat, *at)).map(|(pt, en)| teller.both(pt, en)).collect()
    } else {
        Vec::new()
    };
    json!({
        "written": written,
        "scene": scene.id, "set": scene.set, "slot": card.slot, "pull": scene.pull, "title": teller.texts(&scene.title),
        "cast": cast_json(world, story, &card.cast), "lines": lines(world, &teller, &beat.lines, &card.cast), "choices": choices,
    })
}

fn lines(world: &World, teller: &Teller<'_>, lines: &[Line], cast: &Cast) -> Vec<Value> {
    lines
        .iter()
        // Somebody who could not come says nothing.
        .filter(|line| line.who.as_ref().is_none_or(|who| cast.iter().any(|(name, _)| name == who)))
        .filter(|line| world.scene_allows(&line.when, cast))
        .map(|line| json!({ "who": line.who, "mood": line.mood, "text": teller.both(&line.pt, &line.en) }))
        .collect()
}

/// The last thing the player said today and what was answered, for the moment after it.
fn last_answer(world: &World, story: &Story, today: Date) -> Value {
    let open = story.running.as_ref().and_then(|run| {
        let card = story.cards.get(usize::from(run.card))?;
        Some((card.scene.as_str(), run.path.last()?, card.cast.as_slice()))
    });
    let over = || {
        let one = story.lived.last().filter(|one| one.day == today && story.running.is_none())?;
        Some((one.scene.as_str(), one.path.last()?, one.cast.as_slice()))
    };
    let Some((id, (beat, at), cast)) = open.or_else(over) else { return Value::Null };
    let choice =
        book().scene(id).and_then(|scene| scene.beats.get(beat)).and_then(|beat| beat.choices.get(usize::from(*at)));
    let Some(choice) = choice else { return Value::Null };
    let teller = Teller::new(world, cast);
    json!({ "scene": id, "said": teller.both(&choice.pt, &choice.en), "reply": lines(world, &teller, &choice.reply, cast) })
}

/// A scene that was lived, in its title and in the answer that weighed the most: the last one.
pub fn lived(world: &World, one: &Lived) -> Value {
    let Some(scene) = book().scene(&one.scene) else { return Value::Null };
    let teller = Teller::new(world, &one.cast);
    let said = one.path.last().and_then(|(beat, at)| answer(scene, beat, *at));
    json!({
        "scene": one.scene, "day": one.day.days(), "event": one.event.0, "set": scene.set, "title": teller.texts(&scene.title),
        "said": said.map(|(pt, en)| teller.both(pt, en)), "people": one.cast.iter().map(|(_, who)| card(world, *who)).collect::<Vec<_>>(),
    })
}

fn answer<'s>(scene: &'s Scene, beat: &str, at: u8) -> Option<(&'s str, &'s str)> {
    scene.beats.get(beat)?.choices.get(usize::from(at)).map(|choice| (choice.pt.as_str(), choice.en.as_str()))
}

/// What is on its way for tomorrow, when somebody could already feel it.
fn tomorrow(world: &World, story: &Story, today: Date) -> Value {
    // What comes tomorrow says so. What comes in some days is only felt when it was written how.
    let next = story.due.iter().filter(|due| due.on.days() <= today.days() + 12).filter_map(|due| {
        let scene =
            book().scene(&due.scene).filter(|scene| due.on.days() <= today.days() + 1 || scene.hook.is_some())?;
        let alive = due.cast.iter().all(|(_, who)| world.state().people.is_alive(*who));
        alive.then_some((scene, due))
    });
    let Some((scene, due)) = next.max_by_key(|(scene, _)| scene.pull) else { return Value::Null };
    // Who is called by a scene that did not say with whom is found among the people of the player.
    let mut cast = due.cast.clone();
    for role in &scene.cast {
        if !cast.iter().any(|(name, _)| *name == role.name)
            && let Some(bond) = story.bond(&role.key)
        {
            cast.push((role.name.clone(), bond.person));
        }
    }
    let texts = scene.hook.as_ref().unwrap_or(&scene.teaser);
    json!({ "slot": scene.slot as u8, "set": scene.set, "text": Teller::new(world, &cast).texts(texts), "cast": cast_json(world, story, &cast) })
}

/// What the first window says to who comes back: the next thing that is not answered, and who is in it.
pub fn hook(world: &World) -> Option<(Value, Value)> {
    let story = world.state().story.as_ref()?;
    let coming = tomorrow(world, story, world.today());
    let open = story
        .cards
        .iter()
        .filter(|card| card.state == 0)
        .max_by_key(|card| book().scene(&card.scene).map(|scene| scene.pull));
    let (text, cast) = if let Some(open) = open {
        let scene = book().scene(&open.scene)?;
        (Teller::new(world, &open.cast).texts(&scene.teaser), cast_json(world, story, &open.cast))
    } else if !coming.is_null() {
        (coming["text"].clone(), coming["cast"].as_array().cloned().unwrap_or_default())
    } else {
        return None;
    };
    Some((text, cast.first().cloned().unwrap_or_default()))
}
