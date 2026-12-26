//! Puts every place inside a municipality and every municipality inside a region (DAD-02, DAD-03).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use sp_core::apportion;
use sp_geo::geography::{NewLocality, NewMunicipality, NewRegion, plain};

use crate::rules::Level;
use crate::sources::{BrazilRow, PlaceRow};

/// A place the source knows without saying how many live there.
const UNKNOWN_PLACE: u64 = 100;
/// A division with no place in the source, which only lists the ones with more than 500 people.
const UNKNOWN_DIVISION: u64 = 1_000;
/// The people the source does not list are shared out by the size of each place, and nothing counts as larger than this.
const SMALL_PLACE: u64 = 20_000;
/// Smaller towns do not get a municipality of their own when municipalities are built around towns.
const TOWN: u32 = 5_000;
/// A city this big that the source does not place in any municipality covers several of them.
const WIDE_CITY: u32 = 500_000;
/// A division counts as the local government when it covers at least this share of the places, in percent.
const COVERAGE: usize = 90;

/// Region code and municipality code.
type Key = (String, String);

pub struct Divided {
    pub regions: Vec<NewRegion>,
    /// The population of each municipality, in order.
    pub populations: Vec<u64>,
    pub level: Level,
}

/// Names of the divisions of one country, by code inside it: `21` and `21.3301009`.
pub struct Divisions {
    pub regions: BTreeMap<String, String>,
    pub towns: BTreeMap<String, String>,
}

pub enum People {
    /// Only the country is known; the municipalities share it.
    Total(u64),
    /// Each municipality is known, by its code.
    Each(HashMap<String, u64>),
}

pub fn divide(
    country: &str,
    mut places: Vec<PlaceRow>,
    divisions: &Divisions,
    level: Option<Level>,
    people: &People,
) -> Divided {
    for place in &mut places {
        if !divisions.regions.contains_key(&place.levels[0]) {
            place.levels = Default::default();
        }
    }
    let level = level.unwrap_or_else(|| deepest(&places));
    let keys = assign(&places, level);
    let counts = weigh(&places, level);

    let mut towns: BTreeMap<Key, Vec<(PlaceRow, Count)>> = BTreeMap::new();
    for ((place, count), key) in places.into_iter().zip(counts).zip(keys) {
        towns.entry(key).or_default().push((place, count));
    }
    if let Level::Division(2..) = level {
        let known: BTreeSet<String> = towns
            .values()
            .flatten()
            .map(|(place, _)| place)
            .filter(|p| !p.levels[1].is_empty())
            .map(|p| format!("{}.{}", p.levels[0], p.levels[1]))
            .collect();
        for code in divisions.towns.keys().filter(|code| !known.contains(*code)) {
            if let Some((region, town)) =
                code.split_once('.').filter(|(region, _)| divisions.regions.contains_key(*region))
            {
                towns.entry((region.into(), town.into())).or_default();
            }
        }
    }
    let used: BTreeSet<String> = towns.keys().map(|(region, _)| region.clone()).collect();
    for region in divisions.regions.keys().filter(|code| !used.contains(*code)) {
        towns.insert((region.clone(), String::new()), Vec::new());
    }
    if towns.is_empty() {
        towns.insert(Key::default(), Vec::new());
    }

    let populations = match people {
        People::Total(total) => {
            let whole: Vec<Count> = towns
                .values()
                .map(|places| match places.is_empty() {
                    true => Count { listed: 0, room: UNKNOWN_DIVISION },
                    false => Count {
                        listed: places.iter().map(|(_, count)| count.listed).sum(),
                        room: places.iter().map(|(_, count)| count.room).sum(),
                    },
                })
                .collect();
            settle(*total, &whole)
        }
        People::Each(known) => towns.keys().map(|(_, code)| known.get(code).copied().unwrap_or(0)).collect(),
    };

    let mut regions: BTreeMap<String, NewRegion> = BTreeMap::new();
    for (((region, code), places), &total) in towns.into_iter().zip(&populations) {
        let region_name = divisions.regions.get(&region).map_or(country, String::as_str);
        let listed = divisions.towns.get(&format!("{region}.{code}"));
        let seat = || {
            places
                .iter()
                .map(|(place, _)| place)
                .max_by_key(|p| (p.kind != "PPLX", p.kind.starts_with("PPLA") || p.kind == "PPLC", p.population))
                .map(|p| p.name.clone())
        };
        let name = match level {
            Level::Division(1) => None,
            _ => listed.cloned().or_else(seat),
        };
        let shares = settle(total, &places.iter().map(|(_, count)| *count).collect::<Vec<_>>());
        let mut localities: Vec<NewLocality> = places
            .iter()
            .zip(shares)
            .map(|((place, _), share)| NewLocality {
                name: place.name.clone(),
                latitude: place.latitude,
                longitude: place.longitude,
                population: share as u32,
                height: place.height,
                part: place.kind == "PPLX",
                capital: place.kind == "PPLC",
            })
            .collect();
        localities.sort_by(|a, b| {
            (b.population, &a.name, a.latitude, a.longitude).cmp(&(a.population, &b.name, b.latitude, b.longitude))
        });
        let entry =
            regions.entry(region).or_insert_with(|| NewRegion { name: region_name.into(), municipalities: Vec::new() });
        entry.municipalities.push(NewMunicipality {
            name: name.unwrap_or_else(|| region_name.into()),
            code,
            localities,
        });
    }
    Divided { regions: regions.into_values().collect(), populations, level }
}

/// The people of a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Count {
    listed: u64,
    /// How much of the people the source does not list may live here. Nothing in big cities and their districts, whose population is known.
    room: u64,
}

/// Makes the people listed match the total. When there are more people than the list has, they live in small places. When there are fewer,
/// everyone shrinks by the same share.
fn settle(total: u64, counts: &[Count]) -> Vec<u64> {
    let listed: Vec<u64> = counts.iter().map(|count| count.listed).collect();
    let room: Vec<u64> = counts.iter().map(|count| count.room).collect();
    match total.checked_sub(listed.iter().sum()) {
        Some(rest) if room.iter().any(|&room| room > 0) => {
            apportion(rest, &room).iter().zip(&listed).map(|(more, listed)| more + listed).collect()
        }
        _ => apportion(total, &listed),
    }
}

/// The most detailed division that covers almost every place, or none.
fn deepest(places: &[PlaceRow]) -> Level {
    let covers = |level: usize| {
        places.iter().filter(|p| p.levels[..level].iter().all(|code| !code.is_empty())).count() * 100
            >= places.len() * COVERAGE
    };
    match (2..=4).rev().find(|&level| covers(level)) {
        Some(level) if !places.is_empty() => Level::Division(level),
        _ => Level::Towns,
    }
}

/// The municipality of each place. The ones the source does not place go with the nearest one it does.
fn assign(places: &[PlaceRow], level: Level) -> Vec<Key> {
    let own = |place: &PlaceRow| -> Option<Key> {
        let Level::Division(level) = level else { return None };
        let codes = &place.levels[..level];
        codes.iter().all(|code| !code.is_empty()).then(|| (codes[0].clone(), codes[1..].join(".")))
    };
    let mut keys: Vec<Option<Key>> = places.iter().map(own).collect();
    let mut regions: Vec<String> = places.iter().map(|place| place.levels[0].clone()).collect();
    let known: Vec<usize> = (0..places.len()).filter(|&i| !regions[i].is_empty()).collect();
    for (i, region) in regions.iter_mut().enumerate().filter(|(_, region)| region.is_empty()) {
        *region = nearest(places, i, known.iter().copied()).map(|n| places[n].levels[0].clone()).unwrap_or_default();
    }

    let mut by_region: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, region) in regions.iter().enumerate() {
        by_region.entry(region).or_default().push(i);
    }
    for (region, members) in by_region {
        let mut anchors: Vec<usize> = members.iter().copied().filter(|&i| keys[i].is_some()).collect();
        if anchors.is_empty() {
            anchors = seats(places, &members);
            for (number, &seat) in anchors.iter().enumerate() {
                keys[seat] = Some((region.into(), format!("t{number:05}")));
            }
        }
        let loose: Vec<usize> = members.iter().copied().filter(|&i| keys[i].is_none()).collect();
        for i in loose {
            keys[i] = nearest(places, i, anchors.iter().copied()).and_then(|n| keys[n].clone());
        }
    }
    keys.into_iter().map(Option::unwrap_or_default).collect()
}

/// The towns that get a municipality around them: seats of government and everything that is not small. Always at least one.
fn seats(places: &[PlaceRow], members: &[usize]) -> Vec<usize> {
    let is_seat = |p: &PlaceRow| {
        matches!(p.kind.as_str(), "PPLC" | "PPLA" | "PPLA2" | "PPLA3") || (p.population >= TOWN && p.kind != "PPLX")
    };
    let found: Vec<usize> = members.iter().copied().filter(|&i| is_seat(&places[i])).collect();
    if found.is_empty() {
        members.iter().copied().max_by_key(|&i| places[i].population).into_iter().collect()
    } else {
        found
    }
}

fn nearest(places: &[PlaceRow], from: usize, among: impl Iterator<Item = usize>) -> Option<usize> {
    among.filter(|&i| i != from).min_by_key(|&i| distance(&places[from], &places[i]))
}

/// The square of the distance, good enough to compare neighbours. Whole numbers only: the cosine is Bhaskara's.
fn distance(a: &PlaceRow, b: &PlaceRow) -> i64 {
    const TURN: i64 = 36_000_000;
    let north = i64::from(a.latitude - b.latitude);
    let east = (i64::from(a.longitude) - i64::from(b.longitude)).abs();
    let degrees = i64::from((a.latitude + b.latitude) / 2) / 1000;
    let square = degrees * degrees;
    let east = east.min(TURN - east) * (324_000_000 - 4 * square) / (324_000_000 + square);
    north * north + east * east
}

/// How many people to count in each place. The source gives the whole population of a city and lists its districts too, sometimes twice
/// (districts and quarters), so they are taken out of the city. They share at most 90% of it and the city keeps the rest.
fn weigh(places: &[PlaceRow], level: Level) -> Vec<Count> {
    let depth = if let Level::Division(depth) = level { depth.max(2) } else { 2 };
    let mut weights: Vec<u64> =
        places.iter().map(|p| if p.population == 0 { UNKNOWN_PLACE } else { u64::from(p.population) }).collect();
    let mut room: Vec<u64> = weights.iter().map(|&people| people.min(SMALL_PLACE)).collect();
    let mut by_region: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, place) in places.iter().enumerate() {
        by_region.entry(&place.levels[0]).or_default().push(i);
    }
    for mut members in by_region.into_values() {
        members.sort_by_key(|&i| (std::cmp::Reverse(places[i].population), i));
        let mut inside_another = BTreeSet::new();
        for (position, &city) in members.iter().enumerate() {
            if places[city].kind == "PPLX" || inside_another.contains(&city) {
                continue;
            }
            // Only what is smaller can be a piece of it.
            let free = members[position + 1..].iter().copied().filter(|i| !inside_another.contains(i));
            let inside = districts(places, city, free, depth);
            let listed: Vec<u64> = inside.iter().map(|&i| weights[i]).collect();
            let total = listed.iter().sum::<u64>().min(weights[city] * 9 / 10);
            for (&i, share) in inside.iter().zip(apportion(total, &listed)) {
                weights[i] = share;
            }
            weights[city] -= total;
            if places[city].population >= WIDE_CITY {
                inside.iter().chain([&city]).for_each(|&i| room[i] = 0);
            }
            inside_another.extend(inside);
        }
    }
    weights.into_iter().zip(room).map(|(listed, room)| Count { listed, room }).collect()
}

/// The places that are pieces of a city. A big city without a municipality in the source covers several of them, as New York and Tokyo do:
/// everything near its centre is a piece. The others have pieces only in their own municipality: the neighbourhoods and, when what is near
/// the centre almost adds up to the whole city, as in London, that too.
fn districts(places: &[PlaceRow], city: usize, among: impl Iterator<Item = usize>, depth: usize) -> Vec<usize> {
    let centre = &places[city];
    // The radius of a circle where 4,000 people live in each square kilometre. A kilometre is about 900 units.
    let near = |i: usize| distance(centre, &places[i]) / 810_000 * 12_566 < i64::from(centre.population);
    if centre.levels[1].is_empty() {
        return if centre.population >= WIDE_CITY { among.filter(|&i| near(i)).collect() } else { Vec::new() };
    }
    let own: Vec<usize> = among.filter(|&i| places[i].levels[1..depth] == centre.levels[1..depth]).collect();
    let around: u64 = own.iter().filter(|&&i| near(i)).map(|&i| u64::from(places[i].population)).sum();
    let whole = around * 10 >= u64::from(centre.population) * 6;
    own.into_iter().filter(|&i| places[i].kind == "PPLX" || (whole && near(i))).collect()
}

/// Rewrites the codes of the places of Brazil as the ones of IBGE: state and municipality.
pub fn use_ibge_codes(places: &mut [PlaceRow], towns: &[BrazilRow]) -> Divisions {
    let state = |code: &str| code[..2].to_string();
    let codes: BTreeSet<&str> = towns.iter().map(|town| town.code.as_str()).collect();
    let by_name: HashMap<(String, String), &str> =
        towns.iter().map(|town| ((state(&town.code), plain(&town.name)), town.code.as_str())).collect();
    let mut votes: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for place in places.iter().filter(|place| codes.contains(place.levels[1].as_str())) {
        *votes.entry(place.levels[0].clone()).or_default().entry(state(&place.levels[1])).or_default() += 1;
    }
    let states: BTreeMap<String, String> = votes
        .into_iter()
        .filter_map(|(theirs, ours)| Some((theirs, ours.into_iter().max_by_key(|(_, count)| *count)?.0)))
        .collect();
    for place in places {
        let state_code = states.get(&place.levels[0]).cloned().unwrap_or_default();
        let named = || by_name.get(&(state_code.clone(), plain(&place.name))).copied();
        let town = codes.get(place.levels[1].as_str()).copied().or_else(named).unwrap_or_default().to_string();
        let state_code = if town.is_empty() { state_code } else { state(&town) };
        place.levels = [state_code, town, String::new(), String::new()];
    }
    Divisions {
        regions: towns.iter().map(|town| (state(&town.code), town.state.clone())).collect(),
        towns: towns.iter().map(|town| (format!("{}.{}", state(&town.code), town.code), town.name.clone())).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str, kind: &str, levels: [&str; 4], population: u32, at: (i32, i32)) -> PlaceRow {
        let levels = levels.map(String::from);
        PlaceRow {
            name: name.into(),
            latitude: at.0,
            longitude: at.1,
            kind: kind.into(),
            country: "XX".into(),
            levels,
            population,
            height: 0,
        }
    }

    fn names(regions: &[(&str, &str)], towns: &[(&str, &str)]) -> Divisions {
        let map = |pairs: &[(&str, &str)]| pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        Divisions { regions: map(regions), towns: map(towns) }
    }

    #[test]
    fn every_place_gets_a_municipality_and_nothing_is_lost() {
        let places = vec![
            place("A", "PPLA2", ["1", "10", "", ""], 900, (0, 0)),
            place("B", "PPLA2", ["1", "11", "", ""], 600, (0, 500_000)),
            place("Near B", "PPL", ["1", "", "", ""], 500, (0, 490_000)),
            place("Nowhere", "PPL", ["", "", "", ""], 500, (0, 10_000)),
        ];
        let divisions = names(&[("1", "North"), ("2", "Empty")], &[("1.10", "Alpha"), ("1.12", "No places")]);
        let world = divide("Land", places, &divisions, Some(Level::Division(2)), &People::Total(1_000_003));
        assert_eq!(world.populations.iter().sum::<u64>(), 1_000_003);
        let towns: Vec<(&str, usize)> =
            world.regions[0].municipalities.iter().map(|m| (m.name.as_str(), m.localities.len())).collect();
        assert_eq!(towns, [("Alpha", 2), ("B", 2), ("No places", 0)]);
        assert_eq!(
            (world.regions[1].name.as_str(), world.regions[1].municipalities[0].name.as_str()),
            ("Empty", "Empty")
        );
    }

    #[test]
    fn without_a_division_municipalities_grow_around_towns() {
        let places = vec![
            place("Town", "PPL", ["1", "", "", ""], 9_000, (0, 0)),
            place("City", "PPLA", ["1", "", "", ""], 90_000, (0, 900_000)),
            place("Village", "PPL", ["1", "", "", ""], 700, (0, 100_000)),
        ];
        let world = divide("Land", places, &names(&[("1", "North")], &[]), None, &People::Total(100));
        assert_eq!(world.level, Level::Towns);
        let towns: Vec<(&str, usize)> =
            world.regions[0].municipalities.iter().map(|m| (m.name.as_str(), m.localities.len())).collect();
        assert_eq!(towns, [("Town", 2), ("City", 1)]);
    }

    #[test]
    fn a_country_without_places_still_has_one_municipality() {
        let world = divide("Rock", vec![], &names(&[], &[]), None, &People::Total(0));
        assert_eq!(
            (world.regions.len(), world.regions[0].municipalities[0].name.as_str(), world.populations[0]),
            (1, "Rock", 0)
        );
    }

    #[test]
    fn people_the_source_does_not_list_live_in_small_places() {
        let count = |listed, room| Count { listed, room };
        assert_eq!(
            settle(2_000_000, &[count(1_000_000, 0), count(5_000, 5_000), count(0, 1_000)]),
            [1_000_000, 834_167, 165_833]
        );
        assert_eq!(settle(100, &[count(150, 0), count(50, 50)]), [75, 25]);
        assert_eq!(settle(100, &[count(30, 0), count(10, 0)]), [75, 25]);
    }

    #[test]
    fn a_city_does_not_count_its_districts_twice() {
        let weigh_two = |places: &[PlaceRow]| -> Vec<u64> {
            weigh(places, Level::Division(2)).iter().map(|count| count.listed).collect()
        };
        let of = |kind, town, population, east| place("x", kind, ["1", town, "", ""], population, (0, east));
        assert_eq!(
            weigh_two(&[
                of("PPLA", "1", 1000, 0),
                of("PPLX", "1", 300, 0),
                of("PPLX", "1", 100, 0),
                of("PPL", "1", 50, 90_000)
            ]),
            [600, 300, 100, 50]
        );
        assert_eq!(
            weigh_two(&[of("PPLA", "1", 1000, 0), of("PPLX", "1", 900, 0), of("PPLX", "1", 900, 0)]),
            [100, 450, 450]
        );
        // The source leaves the municipality of New York empty and lists Brooklyn as a city of another one, but not Buffalo.
        assert_eq!(
            weigh_two(&[
                of("PPL", "", 1_000_000, 0),
                of("PPLA2", "2", 700_000, 5_000),
                of("PPL", "3", 200_000, 500_000)
            ]),
            [300_000, 700_000, 200_000]
        );
        // London and its boroughs, against Los Angeles and the other cities of its county.
        assert_eq!(weigh_two(&[of("PPLC", "1", 1_000_000, 0), of("PPLA3", "1", 700_000, 5_000)]), [300_000, 700_000]);
        assert_eq!(weigh_two(&[of("PPLA2", "1", 1_000_000, 0), of("PPL", "1", 400_000, 5_000)]), [1_000_000, 400_000]);
    }

    #[test]
    fn a_degree_is_shorter_near_the_poles_and_the_date_line_is_no_wall() {
        let at = |latitude, longitude| place("x", "PPL", ["", "", "", ""], 0, (latitude, longitude));
        assert!(distance(&at(6_000_000, 0), &at(6_000_000, 100_000)) < distance(&at(0, 0), &at(0, 60_000)));
        assert!(distance(&at(0, 17_990_000), &at(0, -17_990_000)) < distance(&at(0, 0), &at(0, 30_000)));
    }
}
