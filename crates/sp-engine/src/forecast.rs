//! Copies of the game that test an idea (REL-06). Each copy lives other luck from today on, and what they have in common is what is likely.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use rayon::prelude::*;
use sp_core::{CountryId, ONE, PersonId, Place, ratio};
use sp_geopolitics::conflicts::kind;
use sp_government::Refusal;

use crate::World;
use crate::sandbox::Tool;
use crate::statistics::Series;

/// What is followed month by month.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Track {
    Idle,
    Inflation,
    Debt,
    Approval,
    /// Production of a month against the last one before the idea.
    Product,
    Dollar,
    Poverty,
}

pub const TRACKS: usize = 7;
/// The most copies and the most years, so that nobody waits for an hour.
pub const MOST_COPIES: u32 = 64;
pub const MOST_YEARS: u32 = 6;

#[derive(Clone, Debug, Default)]
pub struct Idea {
    pub changes: Vec<Tool>,
    pub years: u32,
    pub copies: u32,
}

/// Low, middle and high of a month, in millionths.
pub type Fan = [i64; 3];

#[derive(Clone, Debug)]
pub struct Forecast {
    pub country: CountryId,
    pub years: u32,
    pub copies: u32,
    /// Of each track, one fan for each month.
    pub fans: Vec<Vec<Fan>>,
    /// The same without the idea, only the middle of the last month, and how much the idea moves it: low, middle and high.
    pub moved: Option<[Fan; TRACKS]>,
    /// How many copies end with the same person governing, with the party of the head, with a war of the country, without enough energy, and with
    /// a recession on the way.
    pub counts: [u32; 5],
}

/// One copy, month by month.
struct Lived {
    months: Vec<[i64; TRACKS]>,
    marks: [bool; 5],
}

fn look(world: &World, country: CountryId, first: i64) -> [i64; TRACKS] {
    let statistics = &world.state().statistics;
    let now = |series| statistics.ago(series, country, 0);
    let nation = &world.state().economy.nations[country.index()];
    [
        nation.idle(),
        now(Series::Inflation),
        nation.debt_share(),
        world.state().society.climates[country.index()].approval,
        ratio(nation.year(), first.max(1)),
        nation.worth,
        now(Series::Poverty),
    ]
}

fn live(
    mut world: World,
    country: CountryId,
    changes: &[Tool],
    years: u32,
    lived_days: &AtomicU32,
    stop: &AtomicBool,
) -> Result<Option<Lived>, Refusal> {
    let head = |world: &World| -> Option<PersonId> {
        world.state().offices.holder(world.geography(), Place::Country(country)).map(|(person, ..)| person)
    };
    let party = |world: &World| {
        let government = &world.state().governments.nations[country.index()];
        government.head.and_then(|at| government.parliament.parties.get(usize::from(at))).map(|party| party.kind)
    };
    let (who, whose) = (head(&world), party(&world));
    let first = world.state().economy.nations[country.index()].year();
    world.set_free();
    for tool in changes {
        world.shape(tool)?;
    }
    let mut lived = Lived { months: Vec::new(), marks: [false; 5] };
    for _ in 0..years * 365 {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        world.advance();
        lived_days.fetch_add(1, Ordering::Relaxed);
        // On the second day, what was written down is the month that ended.
        if world.today().parts().2 == 2 {
            lived.months.push(look(&world, country, first));
            let affairs = &world.state().affairs;
            lived.marks[2] |= affairs.conflicts.iter().any(|one| {
                one.is_open()
                    && matches!(one.kind, kind::WAR | kind::BORDER_CLASH | kind::RESOURCE_WAR)
                    && one.sides.iter().flatten().count() == 2
                    && one.sides.contains(&Some(country))
            });
            lived.marks[3] |= affairs.postures[country.index()].energy.short > 0;
            lived.marks[4] |= world.state().economy.nations[country.index()].going[0];
            world.forget_events();
        }
    }
    lived.marks[0] = who.is_some() && head(&world) == who;
    lived.marks[1] = whose.is_some() && party(&world) == whose;
    Ok(Some(lived))
}

/// The value at a part of a list in order, in percent.
fn at_part(sorted: &[i64], part: usize) -> i64 {
    sorted[(sorted.len() - 1) * part / 100]
}

fn fan(mut values: Vec<i64>) -> Fan {
    values.sort_unstable();
    // Few copies see less than what may happen, so the margin is a little wider than what they saw.
    let (low, high) = (at_part(&values, 5), at_part(&values, 95));
    let more = (high - low) / 12;
    [low - more, at_part(&values, 50), high + more]
}

/// The days that all the copies of an idea live together.
pub fn days_of(idea: &Idea) -> u32 {
    let twice = if idea.changes.is_empty() { 1 } else { 2 };
    idea.years.clamp(1, MOST_YEARS) * 365 * idea.copies.clamp(3, MOST_COPIES) * twice
}

/// Runs the copies. `done` counts the days they lived, and `stop` ends all of them. None is what was stopped.
pub fn run(
    world: &World,
    country: CountryId,
    idea: &Idea,
    done: &AtomicU32,
    stop: &AtomicBool,
) -> Result<Option<Forecast>, Refusal> {
    let years = idea.years.clamp(1, MOST_YEARS);
    let copies = idea.copies.clamp(3, MOST_COPIES);
    let one = |luck: u32| -> Result<Option<(Lived, Option<Lived>)>, Refusal> {
        let with = live(world.twin_with_luck(luck.into()), country, &idea.changes, years, done, stop)?;
        // The same luck without the idea says what comes from the idea.
        let without = if idea.changes.is_empty() {
            None
        } else {
            live(world.twin_with_luck(luck.into()), country, &[], years, done, stop)?
        };
        Ok(with.map(|with| (with, without)))
    };
    let lived: Vec<Option<(Lived, Option<Lived>)>> =
        (1..copies + 1).into_par_iter().with_max_len(1).map(one).collect::<Result<_, _>>()?;
    let lived: Vec<(Lived, Option<Lived>)> = lived.into_iter().flatten().collect();
    if stop.load(Ordering::Relaxed) || lived.is_empty() {
        return Ok(None);
    }
    let months = lived.iter().map(|(one, _)| one.months.len()).min().unwrap_or(0);
    let fans = (0..TRACKS)
        .map(|track| {
            (0..months).map(|month| fan(lived.iter().map(|(one, _)| one.months[month][track]).collect())).collect()
        })
        .collect();
    let moved = (!idea.changes.is_empty() && months > 0).then(|| {
        std::array::from_fn(|track| {
            fan(lived
                .iter()
                .filter_map(|(with, without)| {
                    let without = without.as_ref()?;
                    Some(with.months[months - 1][track] - without.months.get(months - 1)?[track])
                })
                .collect())
        })
    });
    let counts = std::array::from_fn(|mark| lived.iter().filter(|(one, _)| one.marks[mark]).count() as u32);
    Ok(Some(Forecast { country, years, copies: lived.len() as u32, fans, moved, counts }))
}

/// How sure a forecast is, from 0 to 100: many copies that agree.
pub fn confidence(forecast: &Forecast) -> i64 {
    let last = |track: Track| forecast.fans[track as usize].last().copied().unwrap_or_default();
    let wide = |fan: Fan, usual: i64| (fan[2] - fan[0]) * 100 / usual;
    let doubt = (wide(last(Track::Idle), 90_000)
        + wide(last(Track::Inflation), 110_000)
        + wide(last(Track::Approval), 420_000))
        / 3;
    (92 - doubt * 7 / 10 + i64::from(forecast.copies.min(24)) / 3).clamp(5, 95)
}

/// A share of a whole, for who writes about counts.
pub fn share(count: u32, copies: u32) -> i64 {
    ratio(i64::from(count), i64::from(copies.max(1))).min(ONE)
}
