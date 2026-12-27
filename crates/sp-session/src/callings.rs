//! What the screen of a way to live shows, and what somebody who comes back needs to remember.

use serde_json::{Value, json};
use sp_story::book::Texts;
use sp_story::callings::ways;

use crate::people::card;
use crate::{Result, Session};

fn both(texts: &Texts) -> Value {
    json!({ "pt": texts.pt, "en": texts.en })
}

/// What this life has reached. In a world that the player shapes by hand nothing counts.
fn medals(world: &sp_engine::World, story: &sp_story::Story) -> Vec<&'static str> {
    let state = world.state();
    if state.free.is_some() {
        return Vec::new();
    }
    let kept = story.promises.iter().filter(|one| one.state == 1).count();
    let done = story.matters.iter().filter(|one| one.state == 1).count();
    let crossed = story.marks.iter().any(|mark| sp_story::book::lines().contains(mark.name.as_str()));
    let me = state.governments.me.as_ref().filter(|me| me.office == "head");
    let country = me.map(|me| me.country(world.geography()));
    let few = country.is_some_and(|country| state.economy.nations[country.index()].people < 100_000);
    [
        ("first", !story.lived.is_empty()),
        ("word", kept >= 5),
        ("lines", crossed),
        ("clean", !crossed && world.today().days() - story.since.days() >= 365),
        ("done", done >= 3),
        ("head", me.is_some()),
        ("prison", story.has("went-to-prison")),
        ("back", story.has("came-back")),
        ("peace", story.has("war-over")),
        ("table", state.planet.summits.iter().any(|one| Some(one.host) == country && one.state == 1)),
        ("rank", story.calling.as_ref().is_some_and(|one| one.rank() == 3)),
        ("small", few),
    ]
    .into_iter()
    .filter_map(|(name, reached)| reached.then_some(name))
    .collect()
}

impl Session {
    pub(crate) fn calling(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let Some(story) = world.state().story.as_ref() else { return Value::Null };
            let today = world.today().days();
            let now = story.calling.as_ref();
            json!({
                "hard": story.hard, "free": story.hour < 3 && story.running.is_none(),
                "now": now.map(|one| json!({
                    "way": one.way, "since": one.since.days(), "name": one.name, "danger": one.danger, "rank": one.rank(),
                    "ready": one.way().acts.iter().zip(&one.used).map(|(act, &used)| if used == 0 { 0 } else { (act.every - (today - used)).max(0) }).collect::<Vec<_>>(),
                    "locked": (180 - (today - one.since.days())).max(0),
                })),
                "ways": ways().iter().map(|way| json!({
                    "id": way.id, "name": { "pt": way.pt, "en": way.en }, "arm": both(&way.arm), "peril": both(&way.peril), "ranks": way.ranks.iter().map(both).collect::<Vec<_>>(),
                    "acts": way.acts.iter().map(|act| json!({ "name": { "pt": act.pt, "en": act.en }, "hint": both(&act.hint), "every": act.every, "up": act.name, "danger": act.danger })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })
        })
    }

    /// Where the player stopped: who is who, what is owed and what ends soon.
    pub(crate) fn back(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let Some(story) = state.story.as_ref() else { return Value::Null };
            let mut near: Vec<_> = story.circle.iter().filter(|bond| state.people.is_alive(bond.person)).collect();
            near.sort_by_key(|bond| (std::cmp::Reverse(bond.trust.abs()), bond.person));
            let mut owed: Vec<_> = story.promises.iter().filter(|one| one.state == 0).collect();
            owed.sort_by_key(|one| one.due);
            json!({
                "today": world.today().days(), "last": story.lived.last().map(|one| crate::story::lived(world, one)), "open": story.running.is_some(),
                "owed": owed.iter().take(4).map(|one| json!({ "text": { "pt": one.pt, "en": one.en }, "due": one.due.days(), "to": card(world, one.to) })).collect::<Vec<_>>(),
                "people": near.iter().take(3).map(|bond| json!({
                    "who": card(world, bond.person), "title": bond.title.as_ref().map(|(pt, en)| json!({ "pt": pt, "en": en })), "key": bond.key,
                    "warm": match bond.trust { ..-20 => 0, -20..20 => 1, _ => 2 },
                })).collect::<Vec<_>>(),
                "medals": medals(world, story),
                // Three steps that can really be taken now, from the easiest to the one that changes the year.
                "steps": {
                    "scene": story.running.is_some() || story.cards.iter().any(|card| card.state == 0),
                    "matter": story.matters.iter().any(|one| one.state == 0), "begin": !story.openings.is_empty(), "calling": story.calling.is_none(),
                },
            })
        })
    }
}
