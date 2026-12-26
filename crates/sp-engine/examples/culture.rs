//! Lives some years without a player and says who travelled, who won and how people live: `cargo run --release --example culture -- 1 9`.

use std::sync::Arc;

use sp_core::Seed;
use sp_culture::culture_rules;
use sp_engine::World;
use sp_geo::package;

fn main() {
    let mut given = std::env::args().skip(1).filter_map(|word| word.parse::<u64>().ok());
    let (seed, years) = (given.next().unwrap_or(1), given.next().unwrap_or(9) as i32);
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    let start: sp_core::Date = "2026-01-01".parse().unwrap();
    let mut world = World::new(Arc::new(geography), print, Seed::new(seed), start, None);
    let some: Vec<_> =
        ["US", "FR", "BR", "IN", "NG", "EG"].map(|code| world.geography().country_by_code(code).unwrap()).to_vec();
    let mut cup = None;
    for year in 0..=years {
        if year > 0 {
            for _ in 0..365 {
                world.advance();
                world.forget_events();
            }
        }
        let (all, geography) = (&world.state().culture, world.geography());
        let visitors: i64 = all.lives.iter().map(|life| life.visitors).sum();
        let soared = all.lives.iter().filter(|life| life.pride > life.pride_before + 60).count();
        println!("{year}: {} million visitors, {soared} countries much prouder", visitors / 1_000_000);
        if all.cup.as_ref().map(|cup| cup.day) != cup {
            cup = all.cup.as_ref().map(|cup| cup.day);
            let best = all.cup.iter().flat_map(|cup| &cup.best).map(|&one| geography.country(one).name.as_str());
            println!("   cup: {}", best.collect::<Vec<_>>().join(", "));
        }
        for &country in &some {
            let life = &all.lives[country.index()];
            let largest = life.faiths.iter().enumerate().max_by_key(|&(_, share)| *share).map_or(0, |(at, _)| at);
            let nation = &world.state().economy.nations[country.index()];
            println!(
                "   {} visitors {} thousand, pride {}, team {}, {} {} trust {}, rent and pay {:?}, signal {}, online {}, traffic {} min, idle {}, said {:?}",
                geography.country(country).code,
                life.visitors / 1000,
                life.pride,
                life.team,
                culture_rules().faiths[largest].id,
                life.faiths[largest],
                life.trust[largest],
                life.rents[0],
                life.signal,
                life.online,
                life.traffic,
                nation.idle() / 1000,
                world.state().governments.nations[country.index()].said
            );
        }
    }
}
