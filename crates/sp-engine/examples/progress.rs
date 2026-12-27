//! Lives some years without a player and says what was learnt, how warm the world is and what nature did: `cargo run --release --example progress -- 1 10`.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use sp_core::{EffectKind, EventKind, Seed};
use sp_engine::World;
use sp_geo::package;
use sp_progress::progress_rules;

fn main() {
    let mut given = std::env::args().skip(1).filter_map(|word| word.parse::<u64>().ok());
    let (seed, years) = (given.next().unwrap_or(1), given.next().unwrap_or(10) as i32);
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    let start: sp_core::Date = "2026-01-01".parse().unwrap();
    let mut world = World::new(Arc::new(geography), print, Seed::new(seed), start, None);
    let some: Vec<_> =
        ["US", "CN", "DE", "BR", "IN", "NG"].map(|code| world.geography().country_by_code(code).unwrap()).to_vec();
    for year in 0..=years {
        let begin = Instant::now();
        let mut kinds: BTreeMap<EventKind, (usize, i64)> = BTreeMap::new();
        let mut firsts = Vec::new();
        if year > 0 {
            for _ in 0..365 {
                world.advance();
                for (_, event) in world.log().iter().filter(|(_, event)| {
                    (134..=149).contains(&(event.kind as u16))
                        || matches!(event.kind, EventKind::DroughtBegan | EventKind::EpidemicBegan)
                }) {
                    let of = |what: EffectKind| {
                        event.effects.iter().find(|one| one.what == what).map_or(0, |one| one.amount)
                    };
                    let line = kinds.entry(event.kind).or_default();
                    (line.0, line.1) = (line.0 + 1, line.1 + of(EffectKind::Dead));
                    if event.kind == EventKind::TechMastered && of(EffectKind::Worked) == 1 {
                        firsts.push(progress_rules().technologies[of(EffectKind::Technology) as usize].id.clone());
                    }
                }
                world.forget_events();
            }
        }
        let all = &world.state().progress;
        println!(
            "{year}: warming {} emissions {} Mt price {} | {kinds:?} | first {firsts:?} | {} ms",
            all.warming,
            all.emissions / 1000,
            all.price,
            begin.elapsed().as_millis() / 365
        );
        for &country in &some {
            let (one, land, care) =
                (&all.knowhow[country.index()], &all.nature[country.index()], &all.care[country.index()]);
            println!(
                "   {} mark {} place {} invest {} people {} patents {} left {} levels {:?} | forest {} cleared {} planted {} air {} waste {} | plans {}",
                world.geography().country(country).code,
                one.mark,
                one.place,
                one.invest,
                one.people,
                one.patents[0],
                one.left,
                one.levels,
                land.forest,
                land.cleared,
                land.planted,
                land.emissions / 1000,
                land.waste,
                care.plans
            );
        }
    }
    for fault in world.verify() {
        println!("FAULT {fault}");
    }
}
