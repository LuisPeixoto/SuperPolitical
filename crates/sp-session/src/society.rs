//! What the screens of the society show: people and their mood, health and education, crime and moves.

use serde_json::{Value, json};
use sp_core::{CountryId, MunicipalityId, ONE, Place, RegionId, part, ratio, scale};
use sp_engine::{Series, World};
use sp_geo::Measure;
use sp_society::{Service, society::CAUSES};

use crate::economy::{Months, OfCountry, alive};
use crate::figures::{self, percent};
use crate::places::name;
use crate::{Result, Session};

/// The regions of a country with people, the largest first.
fn regions(world: &World, country: CountryId) -> Vec<(RegionId, i64)> {
    let geography = world.geography();
    let mut all: Vec<(RegionId, i64)> = geography
        .regions_of(country)
        .map(RegionId::from_index)
        .map(|id| (id, world.state().population.of_towns(geography.municipalities_of_region(id)) as i64))
        .filter(|&(_, people)| people > 0)
        .collect();
    all.sort_by_key(|&(id, people)| (std::cmp::Reverse(people), id));
    all
}

/// How many of the people of a year have been born or have died, or have moved, for each thousand.
fn yearly(months: &Months<'_>, series: Series, ago: usize) -> f64 {
    let last = months.count() - 1;
    let back = last.min(ago + 12);
    let span = (back - ago).max(1) as f64;
    let count = months.ago(series, ago) - months.ago(series, back);
    count as f64 * 12.0 / span * 1000.0 / months.ago(Series::People, ago).max(1) as f64
}

/// How far the groups are from each other says how divided the country is, from 0 to 100.
pub fn divided(world: &World, country: CountryId) -> f64 {
    let climate = &world.state().society.climates[country.index()];
    let satisfied = climate.mood.iter().zip(&climate.sizes).filter(|(_, size)| **size > 0).map(|(&mood, _)| mood);
    (satisfied.clone().max().unwrap_or(0) - satisfied.min().unwrap_or(0)) as f64 / 10.0
}

impl Session {
    /// The 15 indicators of a country (SOC-13), its ages and what each group thinks (SOC-04).
    pub(crate) fn society(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let geography = world.geography();
            let months = Months::new(world, country);
            let climate = &world.state().society.climates[country.index()];
            let whole = world.social(country, geography.municipalities_of(country));
            let share = |series| move |ago: usize| percent(world.state().statistics.ago(series, country, ago));
            let net = |ago: usize| yearly(&months, Series::Arrived, ago) - yearly(&months, Series::Left, ago);
            let rows: Vec<Value> = regions(world, country)
                .into_iter()
                .map(|(id, _)| {
                    let place = world.social(country, geography.municipalities_of_region(id));
                    json!({ "place": name(geography, Place::Region(id)), "people": place.people, "social": figures::social(&place) })
                })
                .collect();
            Ok(json!({
                "place": name(geography, Place::Country(country)), "ages": whole.ages, "incomes": whole.incomes,
                "indicators": {
                    "people": months.told_in_percent(|ago| months.ago(Series::People, ago) as f64),
                    "births": months.told(|ago| yearly(&months, Series::Births, ago)), "deaths": months.told(|ago| yearly(&months, Series::Deaths, ago)),
                    "life": months.told(|ago| months.ago(Series::LifeExpectancy, ago) as f64 / 1000.0), "migration": months.told(net),
                    "idle": months.told(|ago| months.idle(ago)), "poverty": months.told(share(Series::Poverty)), "inequality": months.told(share(Series::Inequality)),
                    "literacy": months.told(share(Series::Literacy)), "schooling": months.told(share(Series::Schooling)), "hunger": months.told(share(Series::Hunger)),
                    "sanitation": months.told(share(Series::Sanitation)), "health": months.told(share(Series::HealthAccess)),
                    "development": months.told(|ago| months.ago(Series::Development, ago) as f64), "mobility": months.told(|ago| months.ago(Series::Mobility, ago) as f64 / 10.0),
                    "babies": months.told(|ago| months.ago(Series::InfantMortality, ago) as f64 / 1000.0),
                },
                "groups": climate.mood.iter().zip(&climate.mood_before).zip(&climate.sizes).enumerate().map(|(at, ((&mood, &before), &size))| {
                    json!({ "group": at, "mood": mood as f64 / 10.0, "change": (mood - before) as f64 / 10.0, "people": size })
                }).collect::<Vec<_>>(),
                "approval": percent(climate.approval), "trust": climate.trust as f64 / 10.0, "divided": divided(world, country),
                "protest": climate.protest, "worst": climate.worst, "regions": rows,
            }))
        })?
    }

    /// Hospitals and schools of a country (SOC-06, SOC-08).
    pub(crate) fn services(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let (geography, state) = (world.geography(), world.state());
            let climate = &state.society.climates[country.index()];
            let known = geography.country(country);
            let measure = |measure: Measure| known.measure(measure);
            let towns = geography.municipalities_of(country);
            let now = figures::now(world, country, towns.clone(), &figures::outputs(world, country));
            let place = &now.social;
            let (health, school) = (place.offers[Service::Health.index()], place.offers[Service::Education.index()]);
            let start = |service: Service| {
                let people = geography.facts.column(sp_geo::Field::Population);
                towns.clone().map(|town| i64::from(world.ground().offers[town][service.index()]) * people[town]).sum::<i64>()
                    / towns.clone().map(|town| people[town]).sum::<i64>().max(1)
            };
            let better = |now: i64, service: Service| ratio(now, start(service).max(1));
            // Doctors follow the health network, which follows the money. Sick people wait where there are few of them.
            let doctors = part(scale(place.people, measure(Measure::Doctors), 10_000_000), better(health, Service::Health));
            let sick = if climate.epidemic > 0 { i64::from(climate.severity) / 4 } else { 0 };
            let busy = (930 - health / 5 + sick).clamp(450, 1350);
            let waiting = (scale(1000 - health, 260, 1000) + (busy - 850).max(0) / 3).max(4);
            let children = place.ages[0];
            let pupils = part(children * 2 / 3 + place.ages[1] / 2, place.literacy.min(985_000));
            let per_teacher = (measure(Measure::PupilsPerTeacher) * 1000 / better(school, Service::Education).max(500_000) * 1000).max(80_000);
            let outside = scale(children * 2 / 3 + place.ages[1] / 2, ONE - place.literacy.min(985_000), ONE);
            // Out of a hundred who begin, how many reach the end of each stage.
            let leaving = (1000 - school) * 6 / 10;
            let stages = [1000, 1000 - leaving / 6, 1000 - leaving / 2, (1000 - leaving) * 9 / 10, (1000 - leaving) * school / 1000 * 45 / 100];
            let months = Months::new(world, country);
            let rows: Vec<Value> = regions(world, country)
                .into_iter()
                .map(|(id, _)| {
                    let place = world.social(country, geography.municipalities_of_region(id));
                    json!({ "place": name(geography, Place::Region(id)), "people": place.people, "health": place.offers[0] as f64 / 10.0, "school": place.offers[1] as f64 / 10.0 })
                })
                .collect();
            Ok(json!({
                "place": name(geography, Place::Country(country)),
                "beds": now.beds, "busy": (busy.min(1000)) as f64 / 10.0, "missingBeds": scale(now.beds, (busy - 1000).max(0), 1000), "waiting": waiting,
                "doctors": doctors, "vaccinated": percent(climate.vaccinated), "health": health as f64 / 10.0,
                "epidemic": (climate.epidemic > 0).then(|| json!({ "months": climate.epidemic, "severity": f64::from(climate.severity) / 10.0 })),
                "sinceEpidemic": climate.calm[2], "life": months.told(|ago| months.ago(Series::LifeExpectancy, ago) as f64 / 1000.0),
                "babies": months.told(|ago| months.ago(Series::InfantMortality, ago) as f64 / 1000.0),
                "literacy": months.told(|ago| percent(months.ago(Series::Literacy, ago))), "schooling": months.told(|ago| percent(months.ago(Series::Schooling, ago))),
                "school": school as f64 / 10.0, "places": now.school_places, "pupils": pupils, "teachers": scale(pupils, 10_000, per_teacher),
                "outside": outside, "stages": stages.map(|stage| stage as f64 / 10.0), "regions": rows,
            }))
        })?
    }

    /// Violence in a country and where it comes from (SOC-09).
    pub(crate) fn safety(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let (geography, state) = (world.geography(), world.state());
            let climate = &state.society.climates[country.index()];
            let months = Months::new(world, country);
            let whole = world.social(country, geography.municipalities_of(country));
            let safety = whole.offers[Service::Safety.index()];
            let rows: Vec<Value> = regions(world, country)
                .into_iter()
                .map(|(id, people)| {
                    let place = world.social(country, geography.municipalities_of_region(id));
                    json!({
                        "place": name(geography, Place::Region(id)), "people": people, "homicides": place.violence as f64 / 100.0,
                        "gangs": f64::from(state.society.gangs[id.index()]) / 10.0, "safety": place.offers[Service::Safety.index()] as f64 / 10.0,
                    })
                })
                .collect();
            // Other crimes were not published. They are worked out from the same causes, and the screen says it.
            let online = part(climate.average.offer[Service::Internet.index()].into(), 1_900_000);
            Ok(json!({
                "place": name(geography, Place::Country(country)),
                "homicides": months.told_in_percent(|ago| months.ago(Series::Violence, ago) as f64 / 100.0),
                "killed": scale(whole.violence, whole.people, 10_000_000), "safety": safety as f64 / 10.0,
                "others": {
                    "robbery": (whole.violence / 100 * 14 + (1000 - safety) / 3), "home": 90 + (1000 - whole.offers[1]) / 4,
                    "online": online / 4, "solved": (safety * 8 / 10).clamp(50, 900) as f64 / 10.0,
                },
                "causes": climate.causes.iter().zip(CAUSES).enumerate().map(|(at, (&now, usual))| {
                    json!({ "cause": at, "weight": percent(now), "usual": usual as f64 / 10.0 })
                }).collect::<Vec<_>>(),
                "regions": rows, "spent": figures::dollars(state.economy.nations[country.index()].spent_by_area()[5]),
            }))
        })?
    }

    /// Who arrives, who leaves and why (SOC-03).
    pub(crate) fn migration(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let (geography, state) = (world.geography(), world.state());
            let society = &state.society;
            let climate = &society.climates[country.index()];
            let count = geography.countries.len();
            let at = country.index();
            // The last whole year, or what there is of the first one.
            let old = climate.crossed[2] + climate.crossed[3] > 0;
            let table = if old { &society.last_corridors } else { &society.corridors };
            let top = |amount: &dyn Fn(usize) -> u32| {
                let mut all: Vec<(u32, usize)> = (0..count).map(|other| (amount(other), other)).filter(|(people, _)| *people > 0).collect();
                all.sort_by_key(|&(people, other)| (std::cmp::Reverse(people), other));
                all.into_iter()
                    .take(12)
                    .map(|(people, other)| json!({ "place": name(geography, Place::Country(CountryId(other as u32))), "people": people }))
                    .collect::<Vec<_>>()
            };
            let (arrived, left) = if old { (climate.crossed[2], climate.crossed[3]) } else { (climate.crossed[0], climate.crossed[1]) };
            let rows: Vec<Value> = regions(world, country)
                .into_iter()
                .map(|(id, people)| {
                    let [out, into, last_out, last_into] = society.passages[id.index()];
                    let (out, into) = if old { (last_out, last_into) } else { (out, into) };
                    json!({
                        "place": name(geography, Place::Region(id)), "people": people, "left": out, "arrived": into,
                        "net": (i64::from(into) - i64::from(out)) as f64 * 1000.0 / people.max(1) as f64,
                    })
                })
                .collect();
            let first = geography.facts.column(sp_geo::Field::Population);
            let years = f64::from(world.today().days() - world.start().days()).max(1.0) / 365.25;
            let mut towns: Vec<(f64, usize, u64)> = geography
                .municipalities_of(country)
                .filter(|&town| first[town] >= 20_000)
                .map(|town| {
                    let now = state.population.of(MunicipalityId::from_index(town));
                    (((now as f64 / first[town] as f64).ln() / years) * 100.0, town, now)
                })
                .collect();
            towns.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let row = |&(growth, town, people): &(f64, usize, u64)| {
                json!({ "place": name(geography, Place::Municipality(MunicipalityId::from_index(town))), "growth": growth, "people": people })
            };
            let months = Months::new(world, country);
            Ok(json!({
                "policy": crate::affairs::doors(world, country),
                "place": name(geography, Place::Country(country)), "arrived": arrived, "left": left, "wholeYear": old,
                "from": top(&|other| table[other * count + at]), "to": top(&|other| table[at * count + other]),
                "reasons": climate.reasons.map(percent), "regions": rows, "growing": towns.iter().take(8).map(row).collect::<Vec<_>>(),
                "shrinking": towns.iter().rev().take(5).map(row).collect::<Vec<_>>(),
                "net": months.told(|ago| yearly(&months, Series::Arrived, ago) - yearly(&months, Series::Left, ago)),
            }))
        })?
    }
}
