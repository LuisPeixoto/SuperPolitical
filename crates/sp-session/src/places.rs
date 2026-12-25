//! What the panels show about a country, a region or a municipality.

use std::ops::Range;

use serde::Deserialize;
use serde_json::{Map, Value, json};
use sp_core::{CountryId, Date, MunicipalityId, OfficeRule, Place, RegionId};
use sp_engine::{Series, World};
use sp_geo::{Confidence, Field, Geography};
use sp_people::{AGES, GROUPS, Group};

use crate::people::card;
use crate::{Day, Result, Session};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Country,
    Region,
    Town,
}

#[derive(Clone, Copy, Deserialize)]
pub struct PlaceOf {
    kind: Kind,
    id: u32,
    #[serde(default)]
    past: bool,
}

/// Checks that a place of the interface exists.
pub fn place(geography: &Geography, kind: Kind, id: u32) -> Result<(Place, Range<usize>)> {
    let at = id as usize;
    match kind {
        Kind::Country if at < geography.countries.len() => {
            Ok((Place::Country(CountryId(id)), geography.municipalities_of(CountryId(id))))
        }
        Kind::Region if at < geography.regions.len() => {
            Ok((Place::Region(RegionId(id)), geography.municipalities_of_region(RegionId(id))))
        }
        Kind::Town if at < geography.municipalities.names.len() => {
            Ok((Place::Municipality(MunicipalityId(id)), at..at + 1))
        }
        _ => Err("There is no such place.".into()),
    }
}

pub fn name(geography: &Geography, place: Place) -> Value {
    let country = |id: CountryId| json!({ "kind": "country", "id": id.0, "name": geography.country(id).name, "namePt": geography.country(id).name_pt });
    match place {
        Place::World => Value::Null,
        Place::Country(id) => country(id),
        Place::Region(id) => {
            json!({ "kind": "region", "id": id.0, "name": geography.regions[id.index()].name, "country": geography.regions[id.index()].country.0 })
        }
        Place::Municipality(id) => {
            let region = geography.municipalities.regions[id.index()];
            let country = geography.regions[region.index()].country;
            json!({ "kind": "town", "id": id.0, "name": geography.municipalities.names[id.index()], "region": region.0, "country": country.0 })
        }
        Place::Locality(id) => json!({ "kind": "place", "id": id.0, "name": geography.localities.names[id.index()] }),
    }
}

/// The names of the fields for the interface.
const KEYS: [(Field, &str); Field::COUNT] = [
    (Field::Population, "population"),
    (Field::Area, "area"),
    (Field::Gdp, "gdp"),
    (Field::Income, "income"),
    (Field::Revenue, "revenue"),
    (Field::Spending, "spending"),
    (Field::Debt, "debt"),
    (Field::LabourForce, "labourForce"),
    (Field::Unemployed, "unemployed"),
    (Field::Companies, "companies"),
    (Field::SchoolPlaces, "schoolPlaces"),
    (Field::HospitalBeds, "hospitalBeds"),
    (Field::Homicides, "homicides"),
    (Field::Development, "development"),
];

fn confidence(confidence: Confidence) -> &'static str {
    confidence.label()
}

/// A value and where it came from. In a country the municipalities can have several origins: the weakest one is shown.
fn fact(geography: &Geography, towns: Range<usize>, field: Field) -> (i64, Value) {
    let total = geography.total(towns.clone(), field);
    let mut worst = geography.facts.get(towns.start, field).method;
    for town in towns {
        let method = geography.facts.get(town, field).method;
        if geography.methods[usize::from(method.0)].confidence > geography.methods[usize::from(worst.0)].confidence {
            worst = method;
        }
    }
    let method = &geography.methods[usize::from(worst.0)];
    let origin = json!({ "confidence": confidence(method.confidence), "source": method.source, "period": method.period, "how": method.how });
    (total, origin)
}

/// Every figure of a place, with its origin. The ones for each person are worked out here, never in the interface.
fn figures(world: &World, towns: Range<usize>) -> Map<String, Value> {
    let geography = world.geography();
    let mut out = Map::new();
    let mut values = [0_i64; Field::COUNT];
    let mut origins = vec![Value::Null; Field::COUNT];
    for (field, key) in KEYS {
        let (value, origin) = fact(geography, towns.clone(), field);
        (values[field.index()], origins[field.index()]) = (value, origin.clone());
        let shown = if field.unit().starts_with("cents") { value as f64 / 100.0 } else { value as f64 };
        out.insert(key.into(), json!({ "value": shown, "origin": origin }));
    }
    let of = |field: Field| values[field.index()] as f64;
    let mut each = |key: &str, field: Field, whole: f64, scale: f64| {
        let value = if whole > 0.0 { json!(of(field) * scale / whole) } else { Value::Null };
        out.insert(key.into(), json!({ "value": value, "origin": origins[field.index()] }));
    };
    let people = of(Field::Population);
    each("gdpPerPerson", Field::Gdp, people, 0.01);
    each("incomePerPerson", Field::Income, people, 0.01);
    each("unemployment", Field::Unemployed, of(Field::LabourForce), 100.0);
    each("bedsPerTenThousand", Field::HospitalBeds, people, 10_000.0);
    each("homicidesPerHundredThousand", Field::Homicides, people, 100_000.0);
    each("debtOfRevenue", Field::Debt, of(Field::Revenue), 100.0);
    each("density", Field::Population, of(Field::Area), 100.0);
    out
}

/// Who lives there today.
fn people(world: &World, towns: Range<usize>) -> Value {
    let mut ages = [0_u64; AGES];
    let (mut schooled, mut working, mut adults, mut grown) = (0_u64, 0_u64, 0_u64, 0_u64);
    let mut incomes = [0_u64; 3];
    for groups in world.state().population.groups_in(towns).as_chunks::<GROUPS>().0 {
        for (index, &count) in groups.iter().enumerate() {
            let (group, count) = (Group::at(index), u64::from(count));
            ages[group.age] += count;
            incomes[group.income] += count;
            if group.age > 0 {
                grown += count;
                schooled += if group.schooled { count } else { 0 };
            }
            if (1..AGES - 1).contains(&group.age) {
                adults += count;
                working += if group.working { count } else { 0 };
            }
        }
    }
    let share =
        |part: u64, whole: u64| if whole == 0 { Value::Null } else { json!(part as f64 * 100.0 / whole as f64) };
    json!({
        "total": ages.iter().sum::<u64>(), "ages": ages, "incomes": incomes, "schooled": share(schooled, grown), "working": share(working, adults),
    })
}

/// When an office is disputed and how that is known.
fn calendar(rule: OfficeRule, origin: &sp_geo::RuleOrigin, today: Date) -> Value {
    json!({
        "next": rule.vote.map(|vote| vote.after(today).days()), "last": rule.vote.and_then(|vote| vote.latest(today)).map(Date::days),
        "every": rule.vote.map(|vote| vote.every), "limit": rule.limit, "confidence": confidence(origin.confidence), "source": origin.source, "note": origin.note,
    })
}

fn leader(world: &World, place: Place) -> Value {
    world.state().offices.holder(world.geography(), place).map_or(
        Value::Null,
        |(person, since, terms)| json!({ "person": card(world, person), "since": since.days(), "terms": terms }),
    )
}

fn describe(world: &World, of: PlaceOf) -> Result<Value> {
    let geography = world.geography();
    let (place, towns) = place(geography, of.kind, of.id)?;
    let country = match place {
        Place::Country(id) => id,
        Place::Region(id) => geography.regions[id.index()].country,
        Place::Municipality(id) => geography.country_of(id),
        Place::World | Place::Locality(_) => return Err("There is no such place.".into()),
    };
    let (offices, today) = (&geography.country(country).offices, world.today());
    let vote = |tier: usize| {
        let rule = [offices.head, offices.legislature, offices.region, offices.municipality][tier];
        calendar(rule, &offices.origins[tier], today)
    };
    let mut out = json!({
        "place": name(geography, place), "day": today.days(), "people": people(world, towns.clone()), "figures": figures(world, towns.clone()),
        "leader": leader(world, place), "country": name(geography, Place::Country(country)),
    });
    match place {
        Place::Country(id) => {
            let of_country = geography.country(id);
            let (births, deaths) = world.state().population.changes(id);
            out["calendar"] = json!({ "head": vote(0), "legislature": vote(1), "region": vote(2), "town": vote(3) });
            out["capital"] =
                json!(of_country.capital.map(|capital| geography.localities.names[capital.index()].clone()));
            out["standing"] = json!(of_country.standing as u8);
            out["continent"] = json!(of_country.continent);
            out["changes"] = json!({ "births": births, "deaths": deaths });
            out["divisions"] = json!({ "regions": geography.regions_of(id).len(), "towns": towns.len() });
            out["place"]["code"] = json!(of_country.code);
        }
        Place::Region(id) => {
            out["calendar"] = json!({ "region": vote(2), "town": vote(3) });
            out["above"] = json!([leader(world, Place::Country(country))]);
            out["divisions"] = json!({ "towns": towns.len() });
            let _ = id;
        }
        Place::Municipality(id) => {
            let region = geography.municipalities.regions[id.index()];
            out["calendar"] = json!({ "town": vote(3) });
            out["region"] = name(geography, Place::Region(region));
            out["above"] = json!([leader(world, Place::Region(region)), leader(world, Place::Country(country))]);
            out["code"] = json!(geography.municipalities.codes[id.index()]);
            let places = world.locality_populations(id);
            let row = |(place, people): &(sp_core::LocalityId, u64)| {
                let at = place.index();
                json!([
                    geography.localities.names[at],
                    people,
                    geography.localities.longitudes[at],
                    geography.localities.latitudes[at]
                ])
            };
            out["places"] =
                json!({ "count": places.len(), "largest": places.iter().take(40).map(row).collect::<Vec<_>>() });
        }
        Place::World | Place::Locality(_) => {}
    }
    Ok(out)
}

#[derive(Deserialize)]
pub struct TownsOf {
    /// The regions of a country, the municipalities of a region, or the countries of the world.
    kind: Option<Kind>,
    id: Option<u32>,
    #[serde(default)]
    sort: Sort,
    #[serde(default)]
    ascending: bool,
    limit: usize,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Sort {
    #[default]
    People,
    Name,
    GdpPerPerson,
    Unemployment,
    Development,
    Density,
}

#[derive(Deserialize)]
pub struct SeriesOf {
    /// Without a country, it is the whole world.
    country: Option<u32>,
}

#[derive(Deserialize)]
pub struct CompareOf {
    country: Option<u32>,
    /// The first day of the game when it is left out.
    day: Option<i32>,
}

#[derive(Deserialize)]
pub struct PastOf {
    day: Option<Day>,
}

impl Session {
    pub(crate) fn place(&self, of: PlaceOf) -> Result<Value> {
        let play = self.play()?;
        if of.past { play.look_back(|world| describe(world, of))? } else { play.look(|world| describe(world, of))? }
    }

    /// The places inside another one, in rows.
    pub(crate) fn towns(&self, of: TownsOf) -> Result<Value> {
        self.play()?.look(|world| {
            let geography = world.geography();
            let inside: Vec<(Place, Range<usize>)> = match (of.kind, of.id) {
                (None, _) => geography.country_ids().map(|id| (Place::Country(id), geography.municipalities_of(id))).collect(),
                (Some(Kind::Country), Some(id)) if (id as usize) < geography.countries.len() => geography
                    .regions_of(CountryId(id))
                    .map(|at| (Place::Region(RegionId::from_index(at)), geography.municipalities_of_region(RegionId::from_index(at))))
                    .collect(),
                (Some(Kind::Region), Some(id)) if (id as usize) < geography.regions.len() => geography
                    .municipalities_of_region(RegionId(id))
                    .map(|at| (Place::Municipality(MunicipalityId::from_index(at)), at..at + 1))
                    .collect(),
                _ => return Err("There is no such place.".into()),
            };
            let count = inside.len();
            let mut rows: Vec<(f64, String, Value)> = inside
                .into_iter()
                .map(|(place, towns)| {
                    let of_field = |field| geography.total(towns.clone(), field) as f64;
                    let people = world.state().population.of_towns(towns.clone());
                    let ratio = |part: f64, whole: f64| if whole > 0.0 { part / whole } else { -1.0 };
                    let gdp = ratio(of_field(Field::Gdp) * 0.01, of_field(Field::Population));
                    let unemployment = ratio(of_field(Field::Unemployed) * 100.0, of_field(Field::LabourForce));
                    let (development, density) = (of_field(Field::Development), ratio(people as f64 * 100.0, of_field(Field::Area)));
                    let shown = name(geography, place);
                    let title = sp_geo::geography::plain(shown["namePt"].as_str().or(shown["name"].as_str()).unwrap_or_default());
                    let key = match of.sort {
                        Sort::People => people as f64,
                        Sort::Name => 0.0,
                        Sort::GdpPerPerson => gdp,
                        Sort::Unemployment => unemployment,
                        Sort::Development => development,
                        Sort::Density => density,
                    };
                    let leader = world.state().offices.holder(geography, place).map(|(person, ..)| card(world, person));
                    let row = json!({
                        "place": shown, "leader": leader, "people": people, "gdp": of_field(Field::Gdp) * 0.01, "gdpPerPerson": gdp,
                        "unemployment": unemployment, "development": development, "density": density,
                    });
                    (key, title, row)
                })
                .collect();
            rows.sort_by(|a, b| {
                let values = if of.ascending { a.0.total_cmp(&b.0) } else { b.0.total_cmp(&a.0) };
                values.then_with(|| a.1.cmp(&b.1))
            });
            Ok(json!({ "count": count, "rows": rows.into_iter().take(of.limit.min(6000)).map(|(_, _, row)| row).collect::<Vec<_>>() }))
        })?
    }

    pub(crate) fn series(&self, of: SeriesOf) -> Result<Value> {
        self.play()?.look(|world| {
            let country = known(world, of.country)?;
            let statistics = &world.state().statistics;
            let column = |series| statistics.of(series, country);
            Ok(json!({
                "months": statistics.months().iter().map(|month| month.days()).collect::<Vec<_>>(), "people": column(Series::People),
                "children": column(Series::Children), "old": column(Series::Old), "births": column(Series::Births), "deaths": column(Series::Deaths),
            }))
        })?
    }

    /// The figures of the header: what is alive in the world, with how it changed in twelve months.
    pub(crate) fn summary(&self, of: SeriesOf) -> Result<Value> {
        self.play()?.look(|world| {
            let country = known(world, of.country)?;
            let statistics = &world.state().statistics;
            let [people, children, old, births, deaths] =
                [Series::People, Series::Children, Series::Old, Series::Births, Series::Deaths].map(|series| statistics.of(series, country));
            let last = people.len() - 1;
            let trend = |value: &dyn Fn(usize) -> f64| (last.saturating_sub(23)..=last).map(value).collect::<Vec<f64>>();
            let year = |at: usize| at.saturating_sub(12);
            let share = |part: &[u64], at: usize| if people[at] == 0 { 0.0 } else { part[at] as f64 * 100.0 / people[at] as f64 };
            // Births and deaths are counted since the first day, so a year is the difference between two months.
            let yearly = |counts: &[u64], at: usize| (counts[at] - counts[year(at)]) as f64;
            let now = match country {
                Some(id) => world.state().population.of_towns(world.geography().municipalities_of(id)),
                None => world.state().population.of_towns(0..world.geography().municipalities.names.len()),
            };
            let before = people[year(last)];
            let growth = if before == 0 || last == 0 { Value::Null } else { json!((now as f64 / before as f64 - 1.0) * 100.0) };
            let moved = |part: &[u64]| if last == 0 { Value::Null } else { json!(share(part, last) - share(part, year(last))) };
            Ok(json!({
                "people": { "value": now, "change": growth, "trend": trend(&|at| people[at] as f64) },
                "births": { "value": yearly(&births, last), "change": null, "trend": trend(&|at| yearly(&births, at)) },
                "deaths": { "value": yearly(&deaths, last), "change": null, "trend": trend(&|at| yearly(&deaths, at)) },
                "children": { "value": share(&children, last), "change": moved(&children), "trend": trend(&|at| share(&children, at)) },
                "old": { "value": share(&old, last), "change": moved(&old), "trend": trend(&|at| share(&old, at)) },
            }))
        })?
    }

    /// A country or the world on two days: a past one and today.
    pub(crate) fn compare(&self, of: CompareOf) -> Result<Value> {
        let play = self.play()?;
        let leaders = |world: &World| {
            let (geography, offices) = (world.geography(), &world.state().offices);
            geography
                .country_ids()
                .map(|id| offices.holder(geography, Place::Country(id)).map(|(person, ..)| person))
                .collect::<Vec<_>>()
        };
        let before = play.look_back(leaders)?;
        play.look(|world| {
            let country = known(world, of.country)?;
            let statistics = &world.state().statistics;
            let months = statistics.months();
            let then = of.day.map_or(0, |day| months.iter().rposition(|month| month.days() <= day).unwrap_or(0));
            let side = |at: usize| {
                let value = |series| statistics.of(series, country)[at];
                json!({
                    "day": months[at].days(), "people": value(Series::People), "children": value(Series::Children), "old": value(Series::Old),
                    "births": value(Series::Births), "deaths": value(Series::Deaths),
                })
            };
            let changed = leaders(world).iter().zip(&before).filter(|(now, then)| now != then).count();
            Ok(json!({ "then": side(then), "now": side(months.len() - 1), "newLeaders": changed }))
        })?
    }

    /// Opens a past day for the history, or goes back to today.
    pub(crate) fn past(&self, of: PastOf) -> Result<Value> {
        Ok(json!(self.play()?.go_back(of.day.map(|Day(day)| day))?.days()))
    }
}

fn known(world: &World, country: Option<u32>) -> Result<Option<CountryId>> {
    match country {
        Some(id) if id as usize >= world.geography().countries.len() => Err("There is no such country.".into()),
        country => Ok(country.map(CountryId)),
    }
}
