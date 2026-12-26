//! Reports: how a country goes against others, where it stands in the world, what moves with what and how governments compare (REL-01, REL-03,
//! REL-07).

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, EventKind, Place};
use sp_engine::World;

use crate::economy::{Months, alive};
use crate::indicator::Name;
use crate::people::card;
use crate::places::name;
use crate::{Result, Session};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Kind {
    Economic,
    Fiscal,
    Political,
    Electoral,
    Demographic,
    Social,
    Military,
    Diplomatic,
    Business,
    Environmental,
    Infrastructure,
}

#[derive(Deserialize)]
pub struct ReportOf {
    kind: Kind,
    country: u32,
    /// Countries to compare with.
    #[serde(default)]
    others: Vec<u32>,
    /// How far back, in months. Zero is everything.
    #[serde(default)]
    months: usize,
}

impl Kind {
    /// What it is about, the first one drawn large.
    fn names(self) -> &'static [Name] {
        use Name::{
            Approval, Babies, Balance, Carbon, Clean, Companies, Confidence, Debt, Defence, Deficit, Development, Each,
            Grid, Growth, Health, Homicides, Hunger, Idle, Income, Inequality, Inflation, Internet, Life, Literacy,
            Margin, People, Policy, Poverty, Product, Profits, Readiness, Roads, Sanitation, Schooling, Strength,
            Tension, Water, WorldTrust,
        };
        match self {
            Self::Economic => &[Product, Each, Growth, Inflation, Idle, Confidence],
            Self::Fiscal => &[Debt, Deficit, Policy, Balance, Growth, Inflation],
            Self::Political => &[Approval, Confidence, Homicides, Inequality, Idle, Growth],
            Self::Electoral => &[Approval, Income, Idle, Inflation, Poverty, Homicides],
            Self::Demographic => &[People, Life, Babies, Development, Income, Health],
            Self::Social => &[Poverty, Inequality, Hunger, Schooling, Literacy, Sanitation],
            Self::Military => &[Strength, Defence, Readiness, Tension, WorldTrust, Homicides],
            Self::Diplomatic => &[WorldTrust, Tension, Balance, Strength, Confidence, Growth],
            Self::Business => &[Companies, Profits, Confidence, Growth, Policy, Idle],
            Self::Environmental => &[Carbon, Clean, Margin, Water, Life, Sanitation],
            Self::Infrastructure => &[Roads, Grid, Water, Internet, Margin, Sanitation],
        }
    }

    /// Two numbers that may have something to do with each other.
    fn pair(self) -> (Name, Name) {
        match self {
            Self::Economic => (Name::Growth, Name::Idle),
            Self::Fiscal => (Name::Debt, Name::Policy),
            Self::Political => (Name::Idle, Name::Approval),
            Self::Electoral => (Name::Inflation, Name::Approval),
            Self::Demographic => (Name::Each, Name::Life),
            Self::Social => (Name::Inequality, Name::Homicides),
            Self::Military => (Name::Defence, Name::Readiness),
            Self::Diplomatic => (Name::WorldTrust, Name::Balance),
            Self::Business => (Name::Policy, Name::Confidence),
            Self::Environmental => (Name::Each, Name::Carbon),
            Self::Infrastructure => (Name::Roads, Name::Each),
        }
    }
}

/// Amounts of different sizes are compared from a hundred on the first day.
const fn from_a_hundred(name: Name) -> bool {
    matches!(name, Name::Product | Name::People | Name::Each | Name::Income | Name::Companies)
}

/// A number that can be compared between countries: money of each one becomes dollars.
fn compared(name: Name, months: &Months<'_>, ago: usize) -> f64 {
    let value = name.of(months, ago);
    if matches!(name, Name::Product | Name::Each | Name::Income) {
        value / months.here(100).max(f64::EPSILON)
    } else {
        value
    }
}

/// How two lists go together, from -1 to 1.
fn together(points: &[(f64, f64)]) -> f64 {
    let count = points.len().max(1) as f64;
    let mean = |of: fn(&(f64, f64)) -> f64| points.iter().map(of).sum::<f64>() / count;
    let (x, y) = (mean(|p| p.0), mean(|p| p.1));
    let (mut both, mut a, mut b) = (0.0, 0.0, 0.0);
    for (px, py) in points {
        both += (px - x) * (py - y);
        a += (px - x) * (px - x);
        b += (py - y) * (py - y);
    }
    if a <= 0.0 || b <= 0.0 { 0.0 } else { both / (a * b).sqrt() }
}

/// The same with places instead of values, so that one enormous country does not decide.
fn ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut ranks = vec![0.0; values.len()];
    for (rank, at) in order.into_iter().enumerate() {
        ranks[at] = rank as f64;
    }
    ranks
}

fn lived(world: &World) -> Vec<CountryId> {
    let state = world.state();
    world
        .geography()
        .country_ids()
        .filter(|id| {
            state.economy.nations[id.index()].active
                && state.population.of_towns(world.geography().municipalities_of(*id)) > 100_000
        })
        .collect()
}

impl Session {
    pub(crate) fn report(&self, of: &ReportOf) -> Result<Value> {
        let play = self.play()?;
        let country = play.look(|world| alive(world, of.country))??;
        // Who governed, from the record of the country.
        let took = play.latest(
            40,
            |_, event| event.kind == EventKind::TookOffice && event.place == Place::Country(country),
            |game| {
                Ok(game
                    .events_at(Place::Country(country), 4_000)?
                    .into_iter()
                    .filter(|(_, event)| event.kind == EventKind::TookOffice)
                    .collect())
            },
        )?;
        play.look(|world| {
            let geography = world.geography();
            let names = of.kind.names();
            let lead = names[0];
            let count = Months::new(world, country).count();
            let span = if of.months == 0 { count } else { (of.months + 1).min(count) };
            let step = (span / 120).max(1);
            let line = |id: CountryId, name: Name| -> Vec<f64> {
                let months = Months::new(world, id);
                let values: Vec<f64> = (0..span).rev().step_by(step).map(|ago| name.of(&months, ago)).collect();
                let first = values.first().copied().unwrap_or(1.0);
                if from_a_hundred(name) && first > 0.0 { values.into_iter().map(|value| value / first * 100.0).collect() } else { values }
            };
            let others: Vec<CountryId> = of.others.iter().take(3).filter_map(|&id| alive(world, id).ok()).filter(|&id| id != country).collect();
            let lines: Vec<Value> = std::iter::once(country)
                .chain(others)
                .map(|id| json!({ "place": name(geography, Place::Country(id)), "values": line(id, lead) }))
                .collect();
            let all = lived(world);
            let year = 12.min(count - 1);
            let position = |name: Name, ago: usize| {
                let own = compared(name, &Months::new(world, country), ago);
                // The first place is always the best one.
                1 + all.iter().filter(|&&id| id != country).filter(|&&id| {
                    let other = compared(name, &Months::new(world, id), ago);
                    if name.hurts() { other < own } else { other > own }
                }).count()
            };
            let ranking: Vec<Value> = names
                .iter()
                .map(|&name| {
                    let now = position(name, 0);
                    json!({ "name": name, "value": name.of(&Months::new(world, country), 0), "position": now, "moved": position(name, year) as i64 - now as i64 })
                })
                .collect();
            let (x, y) = of.kind.pair();
            let points: Vec<(CountryId, f64, f64)> =
                all.iter().map(|&id| (id, compared(x, &Months::new(world, id), 0), compared(y, &Months::new(world, id), 0))).collect();
            let places: Vec<(f64, f64)> = ranks(&points.iter().map(|point| point.1).collect::<Vec<_>>())
                .into_iter()
                .zip(ranks(&points.iter().map(|point| point.2).collect::<Vec<_>>()))
                .collect();
            let trends: Vec<Value> = names
                .iter()
                .map(|&name| {
                    let months = Months::new(world, country);
                    let last = 24.min(count - 1);
                    let values: Vec<f64> = (0..=last).rev().map(|ago| name.of(&months, ago)).collect();
                    let (low, high) = values.iter().fold((f64::MAX, f64::MIN), |(low, high), &value| (low.min(value), high.max(value)));
                    let recent = name.of(&months, 0) - name.of(&months, 6.min(last));
                    // A move is a trend when it is a good part of what the number usually moves.
                    let way = if high - low <= f64::EPSILON || recent.abs() < (high - low) * 0.18 { 0 } else if recent > 0.0 { 1 } else { -1 };
                    json!({ "name": name, "line": values, "way": way, "hurts": name.hurts() })
                })
                .collect();
            // How each government left three numbers, in the months the game has.
            let months = world.state().statistics.months();
            let shown = [names[0], names[1], names[2]];
            let mut governments = Vec::new();
            let mut until = count - 1;
            for (_, event) in &took {
                let from = months.iter().position(|month| *month >= event.day).unwrap_or(count - 1);
                if until > from + 5 && governments.len() < 5 {
                    let own = Months::new(world, country);
                    let at = |name: Name, month: usize| name.of(&own, count - 1 - month);
                    let change = |name: Name| {
                        let (before, after) = (at(name, from), at(name, until));
                        if from_a_hundred(name) { (after / before.max(f64::EPSILON) - 1.0) * 100.0 } else { after - before }
                    };
                    governments.push(json!({ "person": event.people.first().map(|&person| card(world, person)), "from": event.day.days(), "to": months[until].days(),
                        "changes": shown.iter().map(|&name| change(name)).collect::<Vec<_>>() }));
                }
                until = from.min(until);
            }
            Ok(json!({
                "place": name(geography, Place::Country(country)), "from": months[count - span].days(), "to": world.today().days(), "lead": lead, "hundred": from_a_hundred(lead),
                "lines": lines, "ranking": ranking, "among": all.len(),
                "pair": { "x": x, "y": y, "together": together(&places), "points": points.iter().map(|(id, x, y)| json!([id.0, x, y])).collect::<Vec<_>>() },
                "governments": governments, "shown": shown, "trends": trends,
            }))
        })?
    }
}
