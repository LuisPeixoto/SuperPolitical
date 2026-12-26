//! Lives some years from each day of the past and shows a few countries: `cargo run --release --example past -- 5`.

use std::sync::Arc;

use sp_core::Seed;
use sp_engine::World;
use sp_engine::statistics::Series;
use sp_geo::package;
use sp_geo::past::past_years;

fn main() {
    let years = std::env::args().nth(1).and_then(|word| word.parse::<i32>().ok()).unwrap_or(5);
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    for year in past_years() {
        let then = Arc::new(geography.as_of(year));
        let mut world = World::new(then.clone(), print, Seed::new(1), year.start.parse().unwrap(), None);
        world.begin_in_the_past(year);
        println!("{}", year.id);
        for passed in 0..=years {
            if passed > 0 {
                for _ in 0..365 {
                    world.advance();
                    world.forget_events();
                }
            }
            let line = ["US", "BR", "DE", "JP", "CN", "NG", "RU"].map(|code| {
                let id = then.country_by_code(code).unwrap();
                let nation = &world.state().economy.nations[id.index()];
                let first = world.state().statistics.ago(Series::Product, id, (passed * 12) as usize).max(1);
                format!(
                    "{code} {:>4}% idle {:>2} prices {:>4} {:>2}%",
                    world.state().statistics.ago(Series::Product, id, 0) * 100 / first,
                    nation.idle() / 10_000,
                    nation.inflation() / 10_000,
                    world.state().society.climates[id.index()].approval / 10_000
                )
            });
            let open = world.state().affairs.conflicts.iter().filter(|one| one.is_open()).count();
            println!("  +{passed}: {} | {open} conflicts", line.join(" | "));
        }
    }
}
