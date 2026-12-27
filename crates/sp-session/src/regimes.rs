//! What the screens of the rules of a country show, and the book of a life.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, ONE, Place};
use sp_regimes::{ARTICLES, FORMS, Order, PILLARS, way};
use sp_story::book::book;

use crate::people::card;
use crate::{Result, Session};

#[derive(Deserialize)]
pub struct OfCountry {
    country: u32,
}

impl Session {
    /// The constitution of a country, who holds it up, and how each way to change it would end today.
    pub(crate) fn charter(&self, of: OfCountry) -> Result<Value> {
        let country = CountryId(of.country as _);
        self.play()?.look(|world| {
            let state = world.state();
            let Some(charter) = state.regimes.charters.get(country.index()) else { return Value::Null };
            let approval = state.society.climates[country.index()].approval * 100 / ONE;
            let me = state.governments.me.as_ref().filter(|me| me.country(world.geography()) == country);
            let head = me.is_some_and(|me| me.place == Place::Country(country) && me.governs(sp_government::rules::rules()));
            json!({
                "form": FORMS[usize::from(charter.form())], "votes": charter.votes(), "since": charter.since.days(),
                "articles": ARTICLES.iter().zip(&charter.articles).map(|((name, texts), now)| json!({ "id": name, "texts": texts, "now": now })).collect::<Vec<_>>(),
                // Who holds up a government lets it be felt, and never says a number.
                "pillars": PILLARS.iter().zip(&charter.pillars).map(|(name, by)| json!({ "id": name, "holds": match by { ..25 => 0, 25..45 => 1, 45..60 => 2, 60..80 => 3, _ => 4 } })).collect::<Vec<_>>(),
                "ways": (0..way::COUNT).map(|one| json!({ "way": one, "hope": charter.hope(one, 1, approval) })).collect::<Vec<_>>(),
                "change": charter.change.as_ref().map(|one| json!({
                    "way": one.way, "articles": one.articles, "since": one.since.days(), "due": one.due.days(), "known": one.known / 34,
                    "hope": charter.hope(one.way, one.articles.len(), approval) - if one.way >= way::REVOLUTION { i64::from(one.known) / 3 } else { 0 },
                })),
                "crown": charter.crown.map(|crown| {
                    let years = (world.today().days() - crown.since.days()) / 365;
                    json!({ "heir": i32::from(crown.heir) + years, "love": crown.love, "since": crown.since.days() })
                }),
                "silenced": charter.silenced, "resistance": charter.resistance, "heir": charter.heir,
                "leaving": charter.leaving.iter().map(|one| json!({
                    "region": crate::places::name(world.geography(), Place::Region(sp_core::RegionId(one.region))), "wish": one.wish, "state": one.state,
                })).collect::<Vec<_>>(),
                "mine": me.is_some(), "head": head,
            })
        })
    }

    pub(crate) fn rule(&self, arguments: &Value) -> Result<Value> {
        let order: Order = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let done = self.play()?.change(|world| world.rule(&order))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }

    /// The life of the player as a book: chapters of what was lived, and only of what was lived.
    pub(crate) fn biography(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let (Some(story), Some(player)) = (state.story.as_ref(), state.people.player()) else { return Value::Null };
            let today = world.today();
            let pull = |id: &str| book().scene(id).map_or(0, |scene| scene.pull);
            // A year with something that mattered is a chapter. The others are the white pages between them.
            let mut chapters: Vec<(i32, Vec<&sp_story::Lived>)> = Vec::new();
            for one in &story.lived {
                let year = one.day.parts().0;
                match chapters.last_mut() {
                    Some((last, scenes)) if *last == year => scenes.push(one),
                    _ => chapters.push((year, vec![one])),
                }
            }
            let chapters: Vec<Value> = chapters
                .into_iter()
                .map(|(year, scenes)| {
                    let mut told = scenes.clone();
                    told.sort_by_key(|one| (std::cmp::Reverse(pull(&one.scene)), one.day));
                    // The same thing twice in a year is told once.
                    let mut seen = std::collections::BTreeSet::new();
                    told.retain(|one| seen.insert(one.scene.as_str()));
                    told.truncate(4);
                    told.sort_by_key(|one| one.day);
                    json!({ "year": year, "many": scenes.len(), "scenes": told.iter().map(|one| crate::story::lived(world, one)).collect::<Vec<_>>() })
                })
                .collect();
            let kept = |state: u8| story.promises.iter().filter(|one| one.state == state).count();
            let done = |state: u8| story.matters.iter().filter(|one| one.state == state).count();
            let crossed: Vec<&str> =
                story.marks.iter().map(|mark| mark.name.as_str()).filter(|name| sp_story::book::lines().contains(name)).collect();
            let mut near: Vec<&sp_story::Bond> = story.circle.iter().filter(|bond| state.people.is_alive(bond.person)).collect();
            near.sort_by_key(|bond| std::cmp::Reverse(bond.trust));
            json!({
                "who": card(world, player.person), "since": story.since.days(), "today": today.days(), "chapters": chapters,
                "promises": [kept(1), kept(2)], "done": done(1), "lost": done(4), "crossed": crossed,
                "friend": near.first().map(|bond| card(world, bond.person)), "enemy": near.last().filter(|bond| bond.trust < 0).map(|bond| card(world, bond.person)),
                "scandals": story.scandals.iter().filter(|one| one.end > 0).map(|one| one.end).collect::<Vec<_>>(),
                "ending": ending(world, story),
                "office": state.governments.me.as_ref().map(|me| json!({ "office": me.office, "place": crate::places::name(world.geography(), me.place) })),
            })
        })
    }
}

/// How this life would be told if it ended today. The first that is true is the one that people remember.
fn ending(world: &sp_engine::World, story: &sp_story::Story) -> &'static str {
    let me = world.state().governments.me.as_ref();
    let head = me.is_some_and(|me| me.office == "head");
    let country = world.state().elections.career.as_ref().map(|career| world.geography().country_of(career.home));
    let form =
        country.and_then(|country| world.state().regimes.charters.get(country.index())).map(sp_regimes::Charter::form);
    let kept = story.promises.iter().filter(|one| one.state == 1).count();
    let broke = story.promises.iter().filter(|one| one.state == 2).count();
    let lines = story.marks.iter().filter(|mark| sp_story::book::lines().contains(mark.name.as_str())).count();
    match () {
        () if head && form == Some(sp_regimes::form::JUNTA) => "tyrant",
        () if head && matches!(form, Some(sp_regimes::form::ABSOLUTE | sp_regimes::form::CROWN)) => "crown",
        () if story.has("went-to-prison") && !story.has("came-back") => "prison",
        () if story.has("stayed-abroad") => "exile",
        () if story.has("broken-by-scandal") => "fallen",
        () if lines >= 5 => "feared",
        () if head && kept > broke => "statesman",
        () if head => "ruler",
        () if story.matters.iter().filter(|one| one.state == 1).count() >= 6 => "builder",
        () if kept >= 5 && kept > broke * 2 => "word",
        () if me.is_some() => "climbing",
        () if story.inner.peace > 70 => "peace",
        () => "forgotten",
    }
}
