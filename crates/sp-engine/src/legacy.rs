//! What history says of a life in politics (PER-10): numbers of the country at the beginning and at the end, votes, laws, and one thing to be
//! remembered for.

use sp_core::{EventId, ratio};
use sp_lives::Past;

use crate::World;
use crate::statistics::Series;

/// What somebody is remembered for. The interface has the words.
pub mod title {
    pub const QUIET: u8 = 0;
    pub const FED: u8 = 1;
    pub const POVERTY: u8 = 2;
    pub const RICHER: u8 = 3;
    pub const LAWS: u8 = 4;
    pub const VOTES: u8 = 5;
    pub const FELL: u8 = 6;
    pub const FOUNDER: u8 = 7;
    pub const TRADE: u8 = 8;
    pub const CITY: u8 = 9;
    pub const HARD_TIMES: u8 = 10;
    pub const COUNT: u8 = 11;
}

/// Judges the life of the player until today.
pub fn judge(world: &World, how: u8) -> Option<Past> {
    let state = world.state();
    let player = state.people.player()?;
    let person = player.person;
    let country = world.geography().country_of(player.home);
    let from = state.lives.since.unwrap_or(world.start());
    let career = state.elections.career.as_ref();
    let held = career.map(|career| career.held.as_slice()).unwrap_or_default();
    let months = state.statistics.months();
    // The numbers are the ones of the time they governed, or of the whole life when they never did.
    let governed = held.iter().filter(|one| one.won && one.seat <= 3).map(|one| one.from).min().unwrap_or(from);
    let ago = months.iter().rev().take_while(|month| **month > governed).count().min(months.len().saturating_sub(1));
    let two = |series: Series| [state.statistics.ago(series, country, ago), state.statistics.ago(series, country, 0)];
    let (poverty, hunger) = (two(Series::Poverty), two(Series::Hunger));
    let (product, people) = (two(Series::Product), two(Series::People));
    let each = [0, 1].map(|at| product[at] * 12 / people[at].max(1));
    let votes = [
        held.iter().filter(|one| one.won && one.votes > 0).count() as u32,
        held.iter().filter(|one| !one.won).count() as u32,
    ];
    let brought = state.governments.decisions.iter().filter(|one| one.act.contains("\"propose\"")).count() as u32;
    let hold = state.governments.nations[country.index()].laws.iter().filter(|law| law.since >= governed).count() as u32;
    let laws = [brought, hold.min(brought)];
    let years: i32 = held
        .iter()
        .filter(|one| one.won)
        .map(|one| one.to.unwrap_or(world.today()).days() - one.from.days())
        .sum::<i32>()
        / 365;

    let offices: i64 = held
        .iter()
        .filter(|one| one.won)
        .map(|one| match one.seat {
            0 => 24,
            2 => 15,
            5 => 10,
            3 => 8,
            100 => 6,
            _ => 4,
        })
        .sum::<i64>()
        .min(38);
    let headed = held.iter().any(|one| one.won && one.seat == 0);
    // Only who governed the country answers for its numbers.
    let better = |pair: [i64; 2]| ratio(pair[0] - pair[1], pair[0].max(1)) / 10_000;
    let (less_poor, less_hungry) = (better(poverty), better(hunger));
    let richer = ratio(each[1] - each[0], each[0].max(1)) / 10_000;
    let country_points =
        if headed { (less_poor / 3 + less_hungry / 4 + richer / 4).clamp(-24, 26) } else { 0 };
    let trade = state.lives.work.as_ref().map_or(0, |work| work.name / 60);
    let family = state.lives.kin(person).map_or(0, |kin| kin.close / 18);
    let fell = career.map_or(0, |career| career.falls.iter().filter(|fall| fall.kind == 2).count()) as i64;
    let founder = career.is_some_and(|career| career.founded.is_some());
    let score = 14 + offices + i64::from(votes[0]) * 3 - i64::from(votes[1])
        + i64::from(laws[1]).min(12)
        + country_points
        + trade
        + family
        + if founder { 6 } else { 0 }
        - fell * 5;
    let titles = [
        (title::FED, if headed { less_hungry * 2 } else { 0 }),
        (title::POVERTY, if headed { less_poor * 2 - 2 } else { 0 }),
        (title::RICHER, if headed { richer - 4 } else { 0 }),
        (title::HARD_TIMES, if headed { -(less_poor + richer) } else { 0 }),
        (title::LAWS, i64::from(laws[1]) * 4),
        (title::VOTES, i64::from(votes[0]) * 9 - 12),
        (title::FELL, fell * 30),
        (title::FOUNDER, i64::from(founder) * 34),
        (title::TRADE, trade * 2 - 8),
        (title::CITY, if held.iter().any(|one| one.won && one.seat == 3) { 16 } else { 0 }),
        (title::QUIET, 6),
    ];
    let best = titles.into_iter().max_by_key(|&(title, weight)| (weight, std::cmp::Reverse(title)))?.0;
    Some(Past {
        person,
        how,
        day: world.today(),
        score: score.clamp(3, 98) as u8,
        title: best,
        event: EventId(0),
        from,
        poverty,
        each,
        hunger,
        laws,
        votes,
        years: years.max(0) as u32,
    })
}
