//! One search for everything that has a name (INT-04). Companies, parties and laws join it when they exist.

use std::cmp::Reverse;

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, MunicipalityId, PersonId, Place, RegionId};
use sp_engine::World;
use sp_geo::Geography;
use sp_geo::geography::plain;
use sp_people::Sex;

use crate::people::card;
use crate::places::name;
use crate::{Result, Session};

#[derive(Deserialize)]
pub struct SearchFor {
    text: String,
    /// How many of each kind.
    limit: usize,
    /// Only the cities of a country or of a region. Without a name, the largest ones come first.
    #[serde(default)]
    country: Option<u32>,
    #[serde(default)]
    region: Option<u32>,
}

/// The names of the places without capitals and accents, ready to compare.
pub struct Index {
    countries: Vec<[String; 2]>,
    regions: Vec<String>,
    towns: Vec<String>,
}

impl Index {
    pub fn new(geography: &Geography) -> Self {
        Self {
            countries: geography
                .countries
                .iter()
                .map(|country| [plain(&country.name), plain(&country.name_pt)])
                .collect(),
            regions: geography.regions.iter().map(|region| plain(&region.name)).collect(),
            towns: geography.municipalities.names.iter().map(|name| plain(name)).collect(),
        }
    }
}

/// How well a name answers: the whole name, its beginning, the beginning of a word, or something in the middle.
fn rank(name: &str, text: &str) -> Option<u8> {
    let at = name.find(text)?;
    if name.len() == text.len() {
        return Some(0);
    }
    if at == 0 {
        return Some(1);
    }
    let starts_word = name.match_indices(text).any(|(at, _)| name[..at].ends_with([' ', '-', '\'']));
    Some(if starts_word { 2 } else { 3 })
}

#[derive(Deserialize)]
pub struct TownOf {
    id: u32,
}

/// A municipality of the data, with the population of the first day. It answers before there is a game.
fn city(geography: &Geography, id: MunicipalityId) -> Value {
    let mut row = name(geography, Place::Municipality(id));
    row["people"] = json!(geography.facts.get(id.index(), sp_geo::Field::Population).value);
    row["regionName"] = json!(geography.regions[geography.municipalities.regions[id.index()].index()].name);
    row
}

impl Session {
    pub(crate) fn town(&self, of: TownOf) -> Result<Value> {
        let geography = &self.data()?.geography;
        let known = (of.id as usize) < geography.municipalities.names.len();
        known.then(|| city(geography, MunicipalityId(of.id))).ok_or_else(|| "There is no such place.".into())
    }

    /// Cities by name, to choose where to be born.
    pub(crate) fn cities(&self, search: SearchFor) -> Result<Value> {
        let data = self.data()?;
        let text = plain(&search.text.chars().take(80).collect::<String>());
        let people = |at: usize| data.geography.facts.get(at, sp_geo::Field::Population).value;
        let towns = match (search.region.map(|id| id as usize), search.country.map(|id| id as usize)) {
            (Some(region), _) if region < data.geography.regions.len() => {
                data.geography.municipalities_of_region(RegionId::from_index(region))
            }
            (None, Some(country)) if country < data.geography.countries.len() => {
                data.geography.municipalities_of(CountryId::from_index(country))
            }
            (None, None) => 0..data.index.towns.len(),
            _ => return Err("This place does not exist.".into()),
        };
        let everywhere = search.region.is_none() && search.country.is_none();
        let mut hits: Vec<(u8, Reverse<i64>, usize)> = Vec::new();
        if !(text.is_empty() && everywhere) {
            hits.extend(towns.filter_map(|at| {
                let close = if text.is_empty() { 0 } else { rank(&data.index.towns[at], &text)? };
                Some((close, Reverse(people(at)), at))
            }));
        }
        hits.sort_unstable();
        let rows = hits
            .iter()
            .take(search.limit.min(50))
            .map(|&(_, _, at)| city(&data.geography, MunicipalityId::from_index(at)));
        Ok(found(rows.collect(), hits.len()))
    }

    pub(crate) fn search(&self, search: SearchFor) -> Result<Value> {
        let index = &self.data()?.index;
        let text = plain(&search.text.chars().take(80).collect::<String>());
        let limit = search.limit.min(100);
        if text.is_empty() {
            return Ok(
                json!({ "countries": found(vec![], 0), "regions": found(vec![], 0), "towns": found(vec![], 0), "people": found(vec![], 0) }),
            );
        }
        self.play()?.look(|world| {
            let (geography, population) = (world.geography(), &world.state().population);
            let countries = index.countries.iter().enumerate().filter_map(|(at, names)| {
                let best = names.iter().filter_map(|name| rank(name, &text)).min()?;
                let id = CountryId::from_index(at);
                Some((best, Reverse(population.of_towns(geography.municipalities_of(id))), Place::Country(id)))
            });
            let regions = index.regions.iter().enumerate().filter_map(|(at, name)| {
                let id = RegionId::from_index(at);
                Some((rank(name, &text)?, Reverse(population.of_towns(geography.municipalities_of_region(id))), Place::Region(id)))
            });
            let towns = index.towns.iter().enumerate().filter_map(|(at, name)| {
                let id = MunicipalityId::from_index(at);
                Some((rank(name, &text)?, Reverse(population.of(id)), Place::Municipality(id)))
            });
            json!({
                "countries": places(world, countries, limit), "regions": places(world, regions, limit), "towns": places(world, towns, limit),
                "people": people(world, &text, limit),
            })
        })
    }
}

fn found(rows: Vec<Value>, count: usize) -> Value {
    json!({ "count": count, "rows": rows })
}

fn places(world: &World, matches: impl Iterator<Item = (u8, Reverse<u64>, Place)>, limit: usize) -> Value {
    let geography = world.geography();
    let mut all: Vec<_> = matches.collect();
    all.sort_by_key(|&(rank, people, _)| (rank, people));
    let row = |&(_, Reverse(people), place): &(u8, Reverse<u64>, Place)| {
        let mut row = name(geography, place);
        row["people"] = json!(people);
        if let Place::Municipality(id) = place {
            row["regionName"] = json!(geography.regions[geography.municipalities.regions[id.index()].index()].name);
        }
        row
    };
    found(all.iter().take(limit).map(row).collect(), all.len())
}

/// Every word must begin the name or the family name. The names are few and the people are many, so the names are compared once.
fn people(world: &World, text: &str, limit: usize) -> Value {
    let (geography, people) = (world.geography(), &world.state().people);
    let words: Vec<&str> = text.split_whitespace().take(8).collect();
    let all = (1_u16 << words.len()) - 1;
    let matched = |name: &String| {
        let name = plain(name);
        let one = |word: &str| name.split(' ').any(|part| part.starts_with(word));
        words.iter().enumerate().filter(|(_, word)| one(word)).fold(0_u16, |bits, (at, _)| bits | 1 << at)
    };
    let table = |names: &[String]| names.iter().map(matched).collect::<Vec<u16>>();
    let cultures: Vec<[Vec<u16>; 3]> =
        geography.cultures.iter().map(|c| [table(&c.female), table(&c.male), table(&c.family)]).collect();
    let player = people.player().map(|player| player.person);
    let mut hits: Vec<(bool, bool, u8, Reverse<u64>, PersonId)> = Vec::new();
    let mut count = 0;
    for person in (0..people.count()).map(PersonId::from_index) {
        let mine = Some(person) == player;
        let bits = if mine {
            matched(&people.name(geography, person))
        } else {
            let culture = &cultures[usize::from(geography.country(people.country(person)).culture)];
            let (given, family) = people.name_parts(person);
            let names = &culture[usize::from(people.sex(person) != Sex::Female)];
            names[usize::from(given)] | culture[2][usize::from(family)]
        };
        if bits != all {
            continue;
        }
        count += 1;
        let place = world.state().offices.post(geography, person);
        let (level, size) = match place {
            Some(Place::Country(id)) => (0, world.state().population.of_towns(geography.municipalities_of(id))),
            Some(Place::Region(id)) => (1, world.state().population.of_towns(geography.municipalities_of_region(id))),
            Some(Place::Municipality(id)) => (2, world.state().population.of(id)),
            _ => (3, 0),
        };
        hits.push((!mine, !people.is_alive(person), level, Reverse(size), person));
    }
    let kept = limit.min(hits.len());
    if kept > 0 && kept < hits.len() {
        hits.select_nth_unstable(kept - 1);
    }
    hits.truncate(kept);
    hits.sort_unstable();
    let row = |&(.., person): &(bool, bool, u8, Reverse<u64>, PersonId)| {
        let mut row = card(world, person);
        row["office"] = json!(world.state().offices.post(geography, person).map(|place| name(geography, place)));
        row["country"] = name(geography, Place::Country(people.country(person)));
        row
    };
    found(hits.iter().map(row).collect(), count)
}

#[cfg(test)]
mod tests {
    use super::rank;

    #[test]
    fn the_whole_name_comes_before_the_beginning_and_the_middle() {
        assert_eq!(rank("campos", "campos"), Some(0));
        assert_eq!(rank("campos dos goytacazes", "campos"), Some(1));
        assert_eq!(rank("sao jose dos campos", "campos"), Some(2));
        assert_eq!(rank("acampos", "campos"), Some(3));
        assert_eq!(rank("niteroi", "campos"), None);
    }
}
