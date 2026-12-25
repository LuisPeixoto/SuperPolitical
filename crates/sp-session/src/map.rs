//! What the map draws: outlines, places and the value of each territory. All of it goes as plain numbers.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, MunicipalityId, RegionId};
use sp_engine::World;
use sp_geo::{Field, Geography};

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
    /// Hospital beds for every ten thousand people.
    Infrastructure,
}

#[derive(Deserialize)]
pub struct LayerOf {
    layer: Layer,
    level: Level,
    /// Uses the day that is being looked at in the history.
    #[serde(default)]
    past: bool,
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
            let mut out = Vec::new();
            let mut each = |towns: std::ops::Range<usize>, tier: Tier| {
                put(&mut out, [value(world, of.layer, towns, tier)], f32::to_le_bytes)
            };
            match of.level {
                Level::Country => {
                    geography.country_ids().for_each(|id| each(geography.municipalities_of(id), Tier::Country(id)))
                }
                Level::Region => (0..geography.regions.len())
                    .map(RegionId::from_index)
                    .for_each(|id| each(geography.municipalities_of_region(id), Tier::Region(id))),
                Level::Town => {
                    (0..geography.municipalities.names.len()).for_each(|at| each(at..at + 1, Tier::Town(at)))
                }
            }
            out
        };
        if of.past { play.look_back(answer) } else { play.look(answer) }
    }
}

#[derive(Clone, Copy)]
enum Tier {
    Country(CountryId),
    Region(RegionId),
    Town(usize),
}

fn value(world: &World, layer: Layer, towns: std::ops::Range<usize>, tier: Tier) -> f32 {
    let geography = world.geography();
    let people = world.state().population.of_towns(towns.clone());
    let of = |field| geography.total(towns.clone(), field);
    let for_each =
        |total: i64, scale: f64| if people == 0 { NOTHING } else { (total as f64 * scale / people as f64) as f32 };
    match layer {
        Layer::Economy => for_each(of(Field::Gdp), 0.01),
        Layer::Demographics => match of(Field::Area) {
            0 => NOTHING,
            hectares => (people as f64 * 100.0 / hectares as f64) as f32,
        },
        Layer::Social if people == 0 => NOTHING,
        Layer::Social => of(Field::Development) as f32,
        Layer::Infrastructure => for_each(of(Field::HospitalBeds), 10_000.0),
        Layer::Elections => {
            months_to_vote(world, geography, tier).filter(|_| people > 0).map_or(NOTHING, |months| months as f32)
        }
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
