//! What the panels show about a country, a region or a municipality.

use std::ops::Range;

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, Date, MunicipalityId, OfficeRule, Place, RegionId};
use sp_engine::{Series, World};
use sp_geo::Geography;
use sp_people::{AGES, GROUPS, Group};

use crate::economy::Months;
use crate::figures;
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
        "every": rule.vote.map(|vote| vote.every), "limit": rule.limit, "confidence": origin.confidence.label(), "source": origin.source, "note": origin.note,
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
        "place": name(geography, place), "day": today.days(), "people": people(world, towns.clone()), "figures": figures::figures(world, country, towns.clone()), "makes": figures::makes(world, country, towns.clone()), "social": figures::social(&world.social(country, towns.clone())),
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
            out["land"] = crate::map::land(world, country, id.index());
            let places = world.locality_populations(id);
            let row = |(place, people): &(sp_core::LocalityId, u64)| {
                let at = place.index();
                json!([
                    geography.localities.names[at],
                    people,
                    geography.localities.longitudes[at],
                    geography.localities.latitudes[at],
                    geography.localities.parts[at],
                    geography.localities.heights[at]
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
            let mut made: Option<(CountryId, figures::Outputs)> = None;
            let mut rows: Vec<(f64, String, Value)> = inside
                .into_iter()
                .map(|(place, towns)| {
                    let country = match place {
                        Place::Country(id) => id,
                        _ => figures::country_of(geography, towns.start),
                    };
                    if made.as_ref().is_none_or(|(known, _)| *known != country) {
                        made = Some((country, figures::outputs(world, country)));
                    }
                    let outputs = made.as_ref().map(|(_, outputs)| outputs).ok_or("The world has no such place.")?;
                    let now = figures::now(world, country, towns, outputs);
                    let people = now.social.people;
                    let ratio = |part: f64, whole: f64| if whole > 0.0 { part / whole } else { -1.0 };
                    let gdp = ratio(now.product as f64 * 0.01, people as f64);
                    let unemployment = ratio(now.idle as f64 * 100.0, now.force as f64);
                    let (development, density) = (now.social.development as f64, ratio(people as f64 * 100.0, now.area as f64));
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
                        "place": shown, "leader": leader, "people": people, "gdp": now.product as f64 * 0.01, "gdpPerPerson": gdp,
                        "unemployment": unemployment, "development": development, "density": density,
                    });
                    Ok((key, title, row))
                })
                .collect::<Result<_>>()?;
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

    /// The figures of the header (INT-03): of a country, its economy; of the world, its people.
    pub(crate) fn summary(&self, of: SeriesOf) -> Result<Value> {
        self.play()?.look(|world| {
            let country = known(world, of.country)?;
            let statistics = &world.state().statistics;
            let [people, children, old, births, deaths] =
                [Series::People, Series::Children, Series::Old, Series::Births, Series::Deaths]
                    .map(|series| statistics.of(series, country));
            let last = people.len() - 1;
            let trend = |value: &dyn Fn(usize) -> f64| (last.saturating_sub(23)..=last).map(value).collect::<Vec<f64>>();
            let year = |at: usize| at.saturating_sub(12);
            let share =
                |part: &[i64], at: usize| if people[at] == 0 { 0.0 } else { part[at] as f64 * 100.0 / people[at] as f64 };
            // Births and deaths are counted since the first day, so a year is the difference between two months.
            let yearly = |counts: &[i64], at: usize| (counts[at] - counts[year(at)]) as f64;
            let now = match country {
                Some(id) => world.state().population.of_towns(world.geography().municipalities_of(id)),
                None => world.state().population.of_towns(0..world.geography().municipalities.names.len()),
            };
            let before = people[year(last)];
            let growth =
                if before == 0 || last == 0 { Value::Null } else { json!((now as f64 / before as f64 - 1.0) * 100.0) };
            let moved = |part: &[i64]| if last == 0 { Value::Null } else { json!(share(part, last) - share(part, year(last))) };
            let mut out = json!({
                "people": { "value": now, "change": growth, "trend": trend(&|at| people[at] as f64) },
                "births": { "value": yearly(&births, last), "change": null, "trend": trend(&|at| yearly(&births, at)) },
                "deaths": { "value": yearly(&deaths, last), "change": null, "trend": trend(&|at| yearly(&deaths, at)) },
                "children": { "value": share(&children, last), "change": moved(&children), "trend": trend(&|at| share(&children, at)) },
                "old": { "value": share(&old, last), "change": moved(&old), "trend": trend(&|at| share(&old, at)) },
            });
            if let Some(country) = country.filter(|id| world.state().economy.nations[id.index()].active) {
                let months = Months::new(world, country);
                let share = |series| move |ago: usize| figures::percent(statistics.ago(series, country, ago));
                out["money"] = crate::economy::money_of(world, country);
                out["product"] = months.told_in_percent(|ago| months.year(Series::Product, ago));
                out["inflation"] = months.told(share(Series::Inflation));
                out["idle"] = months.told(|ago| months.idle(ago));
                out["policy"] = months.told(share(Series::Policy));
                out["dollar"] = months.told_in_percent(|ago| months.dollar(ago));
                out["debt"] = months.told(|ago| months.debt(ago));
                out["approval"] = months.told(share(Series::Approval));
            } else if country.is_none() {
                let product = statistics.of(Series::Product, None);
                out["product"] = json!({
                    "value": product[last] as f64 * 0.12, "change": (last > 0).then(|| (product[last] as f64 / product[year(last)].max(1) as f64 - 1.0) * 100.0),
                    "trend": trend(&|at| product[at] as f64 * 0.12),
                });
            }
            Ok(out)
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
                    "births": value(Series::Births), "deaths": value(Series::Deaths), "product": value(Series::Product) as f64 * 0.12,
                    "economy": country.filter(|id| world.state().economy.nations[id.index()].active).map(|country| {
                        let months = Months::new(world, country);
                        let ago = months.count() - 1 - at;
                        json!({
                            "inflation": figures::percent(months.ago(Series::Inflation, ago)), "idle": months.idle(ago), "debt": months.debt(ago),
                            "poverty": figures::percent(months.ago(Series::Poverty, ago)), "life": months.ago(Series::LifeExpectancy, ago) as f64 / 1000.0,
                        })
                    }),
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
