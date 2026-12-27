//! Who somebody is, for the cards and the dossier.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, Date, EventId, EventKind, PersonId, Place, Random, Seed};
use sp_engine::World;
use sp_people::{Sex, traits};

use crate::library::{looks_json, post_json, traits_json};
use crate::{Result, Session};

/// The little that goes beside a face.
pub fn card(world: &World, person: PersonId) -> Value {
    let (geography, people) = (world.geography(), &world.state().people);
    let traits = people.traits(geography, world.seed(), person);
    let player = people.player().is_some_and(|player| player.person == person);
    json!({
        "id": person.0, "name": people.name(geography, person), "female": people.sex(person) == Sex::Female, "age": people.age(person, world.today()),
        "alive": people.is_alive(person), "looks": looks_json(&traits), "you": player,
    })
}

/// Somebody who walks by. Nobody of the world: only a face, a name and an age, always the same for the same number.
pub fn passerby(world: &World, country: CountryId, number: u32) -> Value {
    let geography = world.geography();
    let culture = &geography.cultures[usize::from(geography.country(country).culture)];
    let mut random = Random::new(Seed::new(u64::from(number)), 904, country.0, Date::from_days(0));
    let female = random.chance(1, 2);
    let traits = traits::of(Seed::new(904), PersonId(number), if female { Sex::Female } else { Sex::Male }, culture);
    let names = if female { &culture.female } else { &culture.male };
    json!({ "id": number, "name": random.pick(names), "female": female, "age": 19 + random.below(56), "looks": looks_json(&traits) })
}

#[derive(Deserialize)]
pub struct PersonOf {
    /// Without a number, it is the player.
    id: Option<u32>,
}

/// How many years after birth each degree ends.
const STUDIES: [i32; 4] = [14, 18, 22, 26];

impl Session {
    pub(crate) fn person(&self, of: PersonOf) -> Result<Value> {
        let play = self.play()?;
        let person = play.look(|world| {
            let people = &world.state().people;
            let id = of.id.map(PersonId).or_else(|| people.player().map(|player| player.person));
            id.filter(|id| id.index() < people.count()).ok_or_else(|| String::from("There is no such person."))
        })??;
        let life = play.latest(60, |_, event| event.people.contains(&person), |game| game.events_of(person, 60))?;
        // Who held the same office before and after, from the record of the place.
        let post = play.look(|world| post_json(world, person))?;
        let last = post
            .map(|(place, ..)| place)
            .or_else(|| life.iter().find(|(_, e)| e.kind == EventKind::TookOffice).map(|(_, e)| e.place));
        let around = match last {
            Some(place) => {
                let took =
                    |_: EventId, event: &sp_core::Event| event.place == place && event.kind == EventKind::TookOffice;
                let mut found = play.latest(40, took, |game| game.events_at(place, 40))?;
                found.retain(|(id, event)| took(*id, event));
                found
            }
            None => Vec::new(),
        };
        let mine = around.iter().filter(|(_, e)| e.people.contains(&person)).map(|(id, _)| *id);
        let (first, latest) = (mine.clone().min(), mine.max());
        let holder = |event: Option<&(EventId, sp_core::Event)>| {
            event.and_then(|(_, event)| event.people.first().copied()).filter(|&other| other != person)
        };
        let after = holder(around.iter().rev().find(|(id, _)| latest.is_some_and(|mine| *id > mine)));
        // The first holder of a game took office before the first day and is only in the effects of who came next.
        let before = first.and_then(|mine| around.iter().find(|(id, _)| *id == mine)).and_then(|(_, event)| {
            let left = event.effects.iter().find(|effect| effect.what == sp_core::EffectKind::Vacancy)?;
            u32::try_from(left.amount).ok().map(PersonId)
        });
        play.look(|world| {
            let (geography, people) = (world.geography(), &world.state().people);
            let traits = people.traits(geography, world.seed(), person);
            let country = people.country(person);
            let mut out = card(world, person);
            out["birth"] = json!(people.birth(person).days());
            out["death"] = json!(people.death(person).map(Date::days));
            out["country"] = crate::places::name(geography, Place::Country(country));
            out["traits"] = traits_json(&traits);
            out["studied"] = json!(people.birth(person).plus_years(STUDIES[usize::from(traits.degree)]).days());
            let office = |place: Place, since: Date, terms: u8| json!({ "place": crate::places::name(geography, place), "since": since.days(), "terms": terms });
            out["office"] = json!(post.map(|(place, since, terms)| office(place, since, terms)));
            if let Some(player) = people.player().filter(|player| player.person == person) {
                out["home"] = crate::places::name(geography, Place::Municipality(player.home));
                out["mortal"] = json!(player.mortal);
            }
            let relation = |other: PersonId, kind: &str| json!({ "person": card(world, other), "kind": kind });
            let mut relations: Vec<Value> = Vec::new();
            relations.extend(before.map(|other| relation(other, "before")));
            relations.extend(after.map(|other| relation(other, "after")));
            // Who governs the place this one is inside of, and the largest ones inside it.
            let holder = |place: Place| world.state().offices.holder(geography, place).map(|(person, ..)| person).filter(|&other| other != person);
            let (above, below): (Vec<Place>, Vec<Place>) = match last {
                Some(Place::Municipality(id)) => (vec![Place::Region(geography.municipalities.regions[id.index()]), Place::Country(country)], vec![]),
                Some(Place::Region(id)) => (vec![Place::Country(country)], largest(world, geography.municipalities_of_region(id), Place::Municipality)),
                Some(Place::Country(id)) => {
                    let mut regions: Vec<usize> = geography.regions_of(id).collect();
                    let size = |at: &usize| world.state().population.of_towns(geography.municipalities_of_region(sp_core::RegionId::from_index(*at)));
                    regions.sort_by_key(|at| std::cmp::Reverse(size(at)));
                    (vec![], regions.into_iter().take(5).map(|at| Place::Region(sp_core::RegionId::from_index(at))).collect())
                }
                _ => (vec![], vec![]),
            };
            for (places, kind) in [(above, "above"), (below, "below")] {
                for place in places {
                    if let Some(other) = holder(place) {
                        let mut found = relation(other, kind);
                        found["place"] = crate::places::name(geography, place);
                        relations.push(found);
                    }
                }
            }
            out["relations"] = json!(relations);
            out["family"] = crate::lives::family(world, person);
            out["known"] = crate::lives::known(world, person);
            out["life"] = json!(life.iter().map(|(id, event)| crate::record::describe(world, *id, event)).collect::<Vec<_>>());
            out
        })
    }
}

fn largest(world: &World, towns: std::ops::Range<usize>, place: fn(sp_core::MunicipalityId) -> Place) -> Vec<Place> {
    let mut all: Vec<sp_core::MunicipalityId> = towns.map(sp_core::MunicipalityId::from_index).collect();
    all.sort_by_key(|&town| std::cmp::Reverse(world.state().population.of(town)));
    all.into_iter().take(5).map(place).collect()
}
