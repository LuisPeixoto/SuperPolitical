//! Lives some years without a player and counts what institutions did: scandals, cases, what courts decided and what services found.
//!
//! `cargo run --release -p sp-engine --example institutions -- SEED YEARS`

use std::collections::BTreeMap;
use std::sync::Arc;

use sp_core::{EventKind, Seed};
use sp_engine::World;
use sp_geo::package;

fn main() {
    let mut given = std::env::args().skip(1).filter_map(|word| word.parse::<u64>().ok());
    let (seed, years) = (given.next().unwrap_or(1), given.next().unwrap_or(10) as i32);
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    let start: sp_core::Date = "2026-01-01".parse().unwrap();
    let mut world = World::new(Arc::new(geography), print, Seed::new(seed), start, None);
    let kinds = [
        EventKind::ScandalBroke,
        EventKind::CaseOpened,
        EventKind::Charged,
        EventKind::CaseDecided,
        EventKind::InquiryOpened,
        EventKind::ImpeachmentAsked,
        EventKind::ImpeachmentVoted,
        EventKind::CourtDecided,
        EventKind::LawFell,
        EventKind::VoteContested,
        EventKind::SpyCaught,
        EventKind::CyberAttack,
        EventKind::WorldPunished,
        EventKind::JudgeNamed,
        EventKind::GovernmentFell,
        EventKind::MinisterLeft,
    ];
    for year in 1..=years {
        let first = world.log().next();
        let end = start.plus_years(year);
        while world.today() < end {
            world.advance();
        }
        let mut count: BTreeMap<EventKind, u32> = BTreeMap::new();
        let (mut removed, mut condemned) = (0, 0);
        for event in world.log().since(first) {
            *count.entry(event.kind).or_default() += 1;
            let worked = event.effects.iter().any(|one| one.what == sp_core::EffectKind::Worked && one.amount == 1);
            removed += u32::from(event.kind == EventKind::ImpeachmentVoted && worked);
            condemned += u32::from(event.kind == EventKind::CaseDecided && worked);
        }
        let all = &world.state().institutions;
        let line: Vec<String> =
            kinds.iter().map(|kind| format!("{kind:?} {}", count.get(kind).copied().unwrap_or(0))).collect();
        println!(
            "{year}: {} | removed {removed} condemned {condemned} | hidden {} open {} operations {}",
            line.join(" "),
            all.acts.len(),
            all.cases.iter().filter(|case| case.is_open()).count(),
            all.operations.len()
        );
        world.forget_events();
    }
    for fault in world.verify() {
        println!("FAULT {fault}");
    }
}
