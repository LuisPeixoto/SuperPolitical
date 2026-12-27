//! Lives some years without a player and says what happened between countries: `cargo run --release --example affairs -- 1 20`.

use std::collections::BTreeMap;
use std::sync::Arc;

use sp_core::{EventKind, Seed};
use sp_engine::World;
use sp_geo::package;
use sp_geopolitics::rules::world_rules;

fn main() {
    let mut given = std::env::args().skip(1).filter_map(|word| word.parse::<u64>().ok());
    let (seed, years) = (given.next().unwrap_or(1), given.next().unwrap_or(20) as i32);
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    let mut world = World::new(Arc::new(geography), print, Seed::new(seed), "2026-01-01".parse().unwrap(), None);
    let mut kinds: BTreeMap<EventKind, usize> = BTreeMap::new();
    let name = |id: sp_core::CountryId, world: &World| world.geography().country(id).code.clone();
    for year in 0..years {
        for _ in 0..365 {
            world.advance();
            for (_, event) in
                world.log().iter().filter(|(_, event)| event.kind as u16 >= EventKind::TreatySigned as u16)
            {
                *kinds.entry(event.kind).or_default() += 1;
            }
            world.forget_events();
        }
        let affairs = &world.state().affairs;
        let open: Vec<String> = affairs
            .conflicts
            .iter()
            .filter(|one| one.is_open())
            .map(|one| {
                let kind = &world_rules().conflicts.iter().find(|kind| kind.number == one.kind).unwrap().id;
                let sides: Vec<String> = one.sides.iter().flatten().map(|&id| name(id, &world)).collect();
                format!("{kind} {} {}k", sides.join("x"), one.all_dead() / 1000)
            })
            .collect();
        let inside = affairs.disputes.iter().filter(|one| one.ended.is_none() && one.is_inside()).count();
        let between = affairs.disputes.iter().filter(|one| one.ended.is_none() && !one.is_inside()).count();
        let lived: Vec<usize> =
            (0..affairs.postures.len()).filter(|&at| world.state().economy.nations[at].active).collect();
        let strains = {
            let mut all: Vec<i64> = lived.iter().map(|&at| affairs.postures[at].strain).collect();
            all.sort_unstable();
            format!("p50 {} p80 {} p95 {}", all[all.len() / 2], all[all.len() * 8 / 10], all[all.len() * 95 / 100])
        };
        let mean = |of: &dyn Fn(usize) -> i64| lived.iter().map(|&at| of(at)).sum::<i64>() / lived.len() as i64;
        let trust: i64 =
            affairs.ties.trust.iter().map(|&trust| i64::from(trust)).sum::<i64>() / affairs.ties.trust.len() as i64;
        println!(
            "{} trust {trust} strain {} margin {} short {} juntas {} disputes {between}+{inside} treaties {} refugees {}k dead {}k open {}: {}",
            2026 + year,
            strains,
            mean(&|at| affairs.postures[at].energy.margin),
            lived.iter().filter(|&&at| affairs.postures[at].energy.short > 0).count(),
            lived.iter().filter(|&&at| affairs.postures[at].regime == 2).count(),
            affairs.treaties.iter().filter(|one| one.holds()).count(),
            affairs.postures.iter().map(|one| one.refugees).sum::<i64>() / 1000,
            affairs.conflicts.iter().map(sp_geopolitics::state::Conflict::all_dead).sum::<i64>() / 1000,
            open.len(),
            open.join(", "),
        );
    }
    for (at, one) in world.state().affairs.postures.iter().enumerate().filter(|(_, one)| one.energy.short > 0).take(24)
    {
        let id = sp_core::CountryId(at as u32);
        let fuel = sp_geopolitics::energy::fuel_that_comes(&world.state().economy, id, 0, false);
        println!(
            "{} margin {} water {} fuel {fuel} need {} mix {:?} plants {}",
            name(id, &world),
            one.energy.margin,
            one.energy.water,
            one.energy.need,
            one.energy.mix(),
            one.energy.plants.len()
        );
    }
    let ties = &world.state().affairs.ties;
    let mut trust: Vec<i16> =
        ties.trust.iter().zip(&ties.near).filter(|(trust, _)| **trust != 500).map(|(trust, _)| *trust).collect();
    trust.sort_unstable();
    let at = |share: usize| trust[(trust.len() - 1) * share / 100];
    println!("trust p1 {} p10 {} p50 {} p90 {} p99 {}", at(1), at(10), at(50), at(90), at(99));
    for (kind, count) in &kinds {
        println!("{kind:?} {:.1} a year", *count as f64 / f64::from(years));
    }
    for fault in world.verify().iter().take(5) {
        println!("FAULT {fault}");
    }
    let affairs = &world.state().affairs;
    let mut ended: Vec<_> = affairs.conflicts.iter().filter(|one| one.ended.is_some()).collect();
    ended.sort_by_key(|one| std::cmp::Reverse(one.all_dead()));
    for one in ended.iter().take(12) {
        println!(
            "{} in {} {}..{} dead {:?} refugees {} outcome {}",
            world_rules().conflicts.iter().find(|kind| kind.number == one.kind).unwrap().id,
            name(one.place, &world),
            one.since,
            one.ended.unwrap(),
            one.dead,
            one.refugees,
            one.outcome
        );
    }
    println!("{:?}", world.spent());
}
