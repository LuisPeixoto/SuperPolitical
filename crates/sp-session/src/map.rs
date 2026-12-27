//! What the map draws: outlines, places and the value of each territory. All of it goes as plain numbers.

use rayon::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, MunicipalityId, RegionId};
use sp_economy::Sector;
use sp_engine::World;
use sp_geo::{Field, Geography};
use sp_society::Service;

use crate::affairs::{self, WorldLayer};
use crate::figures::{self, Outputs, percent};
use crate::{Data, Result, Session};

fn put<T: Copy, const N: usize>(out: &mut Vec<u8>, values: impl IntoIterator<Item = T>, bytes: fn(T) -> [u8; N]) {
    out.extend(values.into_iter().flat_map(bytes));
}

/// Four counts, and then: points and region of each outline, points, kind and two sides of each line, all the outlines, all the lines.
pub fn shapes(data: &Data) -> Vec<u8> {
    let shapes = &data.shapes;
    let counts = [shapes.outline_points.len(), shapes.outlines.len(), shapes.line_points.len(), shapes.lines.len()];
    let mut out =
        Vec::with_capacity(16 + (shapes.outlines.len() + shapes.lines.len()) * 4 + counts[0] * 8 + counts[2] * 8);
    put(&mut out, counts.map(|count| count as u32), u32::to_le_bytes);
    put(&mut out, shapes.outline_points.iter().copied(), u32::to_le_bytes);
    put(&mut out, shapes.outline_regions.iter().copied(), u32::to_le_bytes);
    put(&mut out, shapes.line_points.iter().copied(), u32::to_le_bytes);
    put(&mut out, shapes.line_kinds.iter().map(|&kind| u32::from(kind)), u32::to_le_bytes);
    put(&mut out, shapes.line_sides.iter().copied(), u32::to_le_bytes);
    put(&mut out, shapes.outlines.iter().copied(), i32::to_le_bytes);
    put(&mut out, shapes.lines.iter().copied(), i32::to_le_bytes);
    out
}

/// The count of places and then four columns: longitude, latitude, population on the first day and municipality.
pub fn places(data: &Data) -> Vec<u8> {
    let places = &data.geography.localities;
    let mut out = Vec::with_capacity(4 + places.names.len() * 16);
    put(&mut out, [places.names.len() as u32], u32::to_le_bytes);
    put(&mut out, places.longitudes.iter().copied(), i32::to_le_bytes);
    put(&mut out, places.latitudes.iter().copied(), i32::to_le_bytes);
    put(&mut out, places.populations.iter().copied(), u32::to_le_bytes);
    put(&mut out, places.municipalities.iter().map(|town| town.0), u32::to_le_bytes);
    out
}

/// The window of the map, in hundred-thousandths of a degree.
#[derive(Deserialize)]
pub struct Window {
    west: i32,
    south: i32,
    east: i32,
    north: i32,
    limit: usize,
}

/// The largest places in sight, to write their names.
pub fn names(data: &Data, window: Window) -> Value {
    let places = &data.geography.localities;
    let across = |x: i32| {
        if window.west <= window.east {
            (window.west..=window.east).contains(&x)
        } else {
            x >= window.west || x <= window.east
        }
    };
    let mut seen: Vec<usize> = (0..places.names.len())
        .filter(|&at| (window.south..=window.north).contains(&places.latitudes[at]) && across(places.longitudes[at]))
        .collect();
    let limit = window.limit.min(400);
    let order = |&at: &usize| (std::cmp::Reverse(places.populations[at]), at);
    if seen.len() > limit && limit > 0 {
        seen.select_nth_unstable_by_key(limit - 1, order);
        seen.truncate(limit);
    }
    seen.sort_unstable_by_key(order);
    let capitals: Vec<Option<sp_core::LocalityId>> =
        data.geography.countries.iter().map(|country| country.capital).collect();
    let row = |at: usize| {
        let capital = capitals.iter().flatten().any(|id| id.index() == at);
        json!([
            places.names[at],
            places.longitudes[at],
            places.latitudes[at],
            places.populations[at],
            places.municipalities[at].0,
            capital
        ])
    };
    json!(seen.into_iter().map(row).collect::<Vec<_>>())
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    /// Production of a person in a year, in dollars.
    Economy,
    /// People in each square kilometre.
    Demographics,
    /// Months until the next vote for the government.
    Elections,
    /// The development index, from 0 to 1000.
    Social,
    /// Transport, water, energy and internet, from 0 to 100.
    Infrastructure,
    /// In percent, like the next ones.
    Poverty,
    Inequality,
    Idle,
    Mood,
    Housing,
    Health,
    Education,
    /// Homicides a year for 100,000 people.
    Violence,
    /// People who came less people who left in the last year, for each thousand.
    Moves,
    /// How the last vote for the country went.
    Votes,
    /// How strong the forces are against the strongest, from 0 to 100.
    Military,
    /// Trust in a country, or of everybody when none is chosen, from 0 to 100.
    Diplomatic,
    /// How much each one lives from trade with a country, or with everybody, in percent of its production.
    Trade,
    /// The risk of not having enough power, from 0 to 100.
    Energy,
    /// Grams of carbon for each kilowatt hour.
    Environment,
    /// Crime and conflicts together, from 0 to 100.
    Safety,
    /// How well goods move: roads, energy and internet, and nothing where there is a fight, from 0 to 100.
    Logistics,
    /// What the land is for: one of the numbers of `area`.
    Areas,
}

/// What a place lives from (MAP-07). A base makes its city a military one; the rest comes from what is made there against the rest of the country.
pub mod area {
    pub const RURAL: u8 = 1;
    pub const CITY: u8 = 2;
    pub const INDUSTRIAL: u8 = 3;
    /// Trade, money and technology.
    pub const ECONOMIC: u8 = 4;
    pub const MILITARY: u8 = 5;
}

fn area_of(made: &[i64; Sector::COUNT], country: &[i64; Sector::COUNT], people: i64, hectares: i64) -> u8 {
    let share = |from: &[i64; Sector::COUNT], sectors: &[Sector]| {
        let all = from.iter().sum::<i64>().max(1);
        sectors.iter().map(|sector| from[sector.index()]).sum::<i64>() * 1000 / all
    };
    let against = |sectors: &[Sector]| (share(made, sectors), share(country, sectors).max(1));
    let (farms, usual_farms) = against(&[Sector::Farming]);
    let (works, usual_works) = against(&[Sector::Mining, Sector::Industry, Sector::Energy]);
    let (trades, usual_trades) = against(&[Sector::Commerce, Sector::Finance, Sector::Technology]);
    let crowd = people * 100 / hectares.max(1);
    if crowd < 25 || (farms > 180 && farms * 2 > usual_farms * 3) {
        area::RURAL
    } else if works > 220 && works * 100 > usual_works * 112 {
        area::INDUSTRIAL
    } else if trades > 260 && trades * 100 > usual_trades * 108 && crowd > 150 {
        area::ECONOMIC
    } else if crowd > 120 {
        area::CITY
    } else {
        area::RURAL
    }
}

#[derive(Deserialize)]
pub struct LayerOf {
    layer: Layer,
    level: Level,
    /// Uses the day that is being looked at in the history.
    #[serde(default)]
    past: bool,
    /// The country that others are seen from.
    about: Option<u32>,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Level {
    Country,
    Region,
    Town,
}

/// A place without this value, such as one where nobody lives.
const NOTHING: f32 = -1.0;

impl Session {
    /// One number for each country, region or municipality, in the order of their identifiers.
    pub(crate) fn layer(&self, of: LayerOf) -> Result<Vec<u8>> {
        let play = self.play()?;
        let answer = |world: &World| {
            let geography = world.geography();
            // Only production needs what each town makes, and it is worked out country by country.
            let ids: Vec<CountryId> = geography.country_ids().collect();
            let abroad = match of.layer {
                Layer::Military => Some(WorldLayer::Military),
                Layer::Diplomatic => Some(WorldLayer::Diplomatic),
                Layer::Trade => Some(WorldLayer::Trade),
                Layer::Energy => Some(WorldLayer::Energy),
                Layer::Environment => Some(WorldLayer::Environment),
                _ => None,
            };
            let about = of.about.map(CountryId).filter(|id| id.index() < geography.countries.len());
            let briefs = if abroad.is_some() {
                world.state().affairs.briefs(&world.view(), &world.state().governments)
            } else {
                Vec::new()
            };
            let parts: Vec<Vec<f32>> = ids
                .into_par_iter()
                .map(|id| {
                    let outputs = if matches!(of.layer, Layer::Economy | Layer::Areas) {
                        figures::outputs(world, id)
                    } else {
                        Vec::new()
                    };
                    let all = Whole::new(world, id, outputs);
                    // What belongs to a whole country is the same in all of its places.
                    let whole = abroad.map(|what| {
                        affairs::layer(world, &briefs, what, id, about).map_or(NOTHING, |value| value as f32)
                    });
                    let value = |towns: std::ops::Range<usize>, tier| match whole {
                        Some(_) if world.state().population.of_towns(towns.clone()) == 0 => NOTHING,
                        Some(whole) => whole,
                        None => value(world, of.layer, id, towns, tier, &all),
                    };
                    match of.level {
                        Level::Country => vec![value(geography.municipalities_of(id), Tier::Country(id))],
                        Level::Region => geography
                            .regions_of(id)
                            .map(RegionId::from_index)
                            .map(|region| value(geography.municipalities_of_region(region), Tier::Region(region)))
                            .collect(),
                        Level::Town => {
                            geography.municipalities_of(id).map(|at| value(at..at + 1, Tier::Town(at))).collect()
                        }
                    }
                })
                .collect();
            let mut out = Vec::new();
            put(&mut out, parts.into_iter().flatten(), f32::to_le_bytes);
            out
        };
        if of.past { play.look_back(answer) } else { play.look(answer) }
    }
}

/// What a municipality lives from, how large it is and which forces have a base there.
pub fn land(world: &World, country: CountryId, town: usize) -> Value {
    let whole = Whole::new(world, country, figures::outputs(world, country));
    let kind = value(world, Layer::Areas, country, town..town + 1, Tier::Town(town), &whole);
    let bases = &world.state().affairs.postures[country.index()].forces.bases;
    let branches: Vec<u8> = bases.iter().filter(|&&(at, _)| at as usize == town).map(|&(_, branch)| branch).collect();
    json!({ "kind": kind.max(0.0) as u8, "area": world.geography().total(town..town + 1, Field::Area) as f64 / 100.0, "bases": branches })
}

#[derive(Clone, Copy)]
pub enum Tier {
    Country(CountryId),
    Region(RegionId),
    Town(usize),
}

/// What is of a whole country and every place of it needs, worked out once.
struct Whole {
    outputs: Outputs,
    made: [i64; Sector::COUNT],
    richer: i64,
}

impl Whole {
    fn new(world: &World, country: CountryId, outputs: Outputs) -> Self {
        let made = sum(&outputs);
        Self { outputs, made, richer: world.richer(country) }
    }
}

fn sum(rows: &[[i64; Sector::COUNT]]) -> [i64; Sector::COUNT] {
    rows.iter().fold([0; Sector::COUNT], |all, row| std::array::from_fn(|at| all[at] + row[at]))
}

fn value(
    world: &World,
    layer: Layer,
    country: CountryId,
    towns: std::ops::Range<usize>,
    tier: Tier,
    whole: &Whole,
) -> f32 {
    let outputs = &whole.outputs;
    let geography = world.geography();
    let people = world.state().population.of_towns(towns.clone());
    if people == 0 {
        return NOTHING;
    }
    let social = || world.social_with(country, towns.clone(), whole.richer);
    let service = |service: Service| (social().offers[service.index()] as f64 / 10.0) as f32;
    match layer {
        Layer::Economy => {
            let first = geography.municipalities_of(country).start;
            let made: i64 = outputs[towns.start - first..towns.end - first].iter().flatten().sum();
            (made as f64 * 0.01 / people as f64) as f32
        }
        Layer::Demographics => match geography.total(towns, Field::Area) {
            0 => NOTHING,
            hectares => (people as f64 * 100.0 / hectares as f64) as f32,
        },
        Layer::Social => social().development as f32,
        Layer::Infrastructure => {
            let offers = social().offers;
            let of = |service: Service| offers[service.index()] as f64;
            ((of(Service::Transport) + of(Service::Water) + of(Service::Energy) + of(Service::Internet)) / 40.0) as f32
        }
        Layer::Elections => months_to_vote(world, geography, tier).map_or(NOTHING, |months| months as f32),
        Layer::Poverty => percent(social().poverty) as f32,
        Layer::Inequality => percent(social().inequality) as f32,
        Layer::Idle => {
            let social = social();
            let force = sp_core::part(social.adults, world.willing(country)).max(social.at_work).max(1);
            percent(sp_core::ratio(force - social.at_work, force)) as f32
        }
        Layer::Mood => (social().content as f64 / 10.0) as f32,
        Layer::Violence => (social().violence as f64 / 100.0) as f32,
        Layer::Housing => service(Service::Housing),
        Layer::Health => service(Service::Health),
        Layer::Education => service(Service::Education),
        Layer::Military | Layer::Diplomatic | Layer::Trade | Layer::Energy | Layer::Environment => NOTHING,
        Layer::Areas => {
            let first = geography.municipalities_of(country).start;
            let base = |town: usize| {
                world.state().affairs.postures[country.index()].forces.bases.iter().any(|&(at, _)| at as usize == town)
            };
            match tier {
                Tier::Town(at) if base(at) => f32::from(area::MILITARY),
                _ => {
                    let here = sum(&outputs[towns.start - first..towns.end - first]);
                    f32::from(area_of(&here, &whole.made, people as i64, geography.total(towns, Field::Area)))
                }
            }
        }
        Layer::Safety => {
            // Thirty homicides for a hundred thousand people are already half of the scale.
            let crime = (social().violence as f64 / 100.0 / 30.0 * 50.0).min(100.0);
            crime.max(fights(world, geography, tier)) as f32
        }
        Layer::Logistics => {
            let offers = social().offers;
            let of = |service: Service| offers[service.index()] as f64;
            let moves = (of(Service::Transport) * 2.0 + of(Service::Energy) + of(Service::Internet)) / 40.0;
            (moves * (1.0 - fights(world, geography, tier) / 140.0)).max(0.0) as f32
        }
        Layer::Votes => crate::elections::votes_at(world, country, tier).map_or(NOTHING, |share| share as f32),
        Layer::Moves => {
            let passages = &world.state().society.passages;
            let sum = |regions: std::ops::Range<usize>| {
                regions
                    .map(|region| {
                        let [out, into, last_out, last_into] = passages[region];
                        i64::from(into) + i64::from(last_into) - i64::from(out) - i64::from(last_out)
                    })
                    .sum::<i64>()
            };
            let net = match tier {
                Tier::Country(id) => sum(geography.regions_of(id)),
                Tier::Region(id) => sum(id.index()..id.index() + 1),
                Tier::Town(at) => {
                    sum(geography.municipalities.regions[at].index()..geography.municipalities.regions[at].index() + 1)
                }
            };
            // Below nothing is a value here, so it goes from zero up: a hundred is as many who came as who left.
            (100.0 + net as f64 * 1000.0 / people as f64).clamp(0.0, 200.0) as f32
        }
    }
}

/// The hardest fight in a place.
fn fights(world: &World, geography: &Geography, tier: Tier) -> f64 {
    match tier {
        Tier::Country(id) => {
            geography.regions_of(id).map(|region| affairs::fights_in(world, region)).fold(0.0, f64::max) * 0.6
        }
        Tier::Region(id) => affairs::fights_in(world, id.index()),
        Tier::Town(at) => affairs::fights_in(world, geography.municipalities.regions[at].index()),
    }
}

fn months_to_vote(world: &World, geography: &Geography, tier: Tier) -> Option<i32> {
    let rule = match tier {
        Tier::Country(id) => geography.country(id).offices.head,
        Tier::Region(id) => geography.country(geography.regions[id.index()].country).offices.region,
        Tier::Town(at) => geography.country(geography.country_of(MunicipalityId::from_index(at))).offices.municipality,
    };
    let (year, month, _) = world.today().parts();
    let (then, that_month, _) = rule.vote?.after(world.today()).parts();
    Some((then - year) * 12 + i32::from(that_month) - i32::from(month))
}
