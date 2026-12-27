//! From the field to the table, and what the State can do about it.

#[allow(dead_code)]
mod common;

use sp_core::EventKind;
use sp_engine::World;
use sp_government::Refusal;
use sp_supply::{Order, cause, measure};

use common::{FEW as DATA, live, played};

fn table(world: &World) -> &sp_supply::Table {
    &world.state().supply.tables[world.geography().country_by_code("BR").unwrap().index()]
}

fn rich(world: &mut World) {
    world.with_story(|_, stage| stage.governments.me.as_mut().unwrap().capital = 95_000);
}

#[test]
fn a_price_says_why_and_a_shelf_can_be_empty() {
    let mut world = played(81, Some("head"), 50);
    live(&mut world, 240);
    let now = table(&world).clone();
    for chain in &now.chains {
        assert!(!chain.causes.is_empty(), "a price that moved has a reason: {chain:?}");
        assert!(
            chain.past.len() >= 8 && chain.past.iter().all(|&price| (40..400).contains(&price)),
            "{:?} {:?}",
            chain.causes,
            chain.past
        );
    }
    // To forbid a price while everything pushes it up empties the shelf, and the record says when it began.
    let country = world.geography().country_by_code("BR").unwrap();
    let push = |world: &mut World| {
        let mut copy = World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).unwrap();
        copy.with_story(|_, stage| {
            stage.world.economy.nations[country.index()].drought = 14;
            stage.world.economy.trade.scarce = [16, 0];
        });
        copy
    };
    let mut free = push(&mut world);
    let mut frozen = push(&mut world);
    rich(&mut frozen);
    frozen.provide(&Order::Measure { chain: 0, how: measure::FREEZE }).unwrap();
    assert_eq!(frozen.provide(&Order::Measure { chain: 0, how: measure::FREEZE }), Err(Refusal::Already));
    live(&mut free, 110);
    let kinds = live(&mut frozen, 110);
    assert!(table(&frozen).chains[0].shortage > table(&free).chains[0].shortage + 8);
    assert!(kinds.contains(&EventKind::ShortageBegan), "{:?}", table(&frozen).chains[0]);
    assert!(
        table(&free).chains[0]
            .causes
            .iter()
            .any(|(code, by)| matches!(*code, cause::HARVEST | cause::WORLD) && *by > 0)
    );
}

#[test]
fn who_changes_everybody_breaks_the_machine_and_the_same_orders_give_the_same_country() {
    let mut world = played(82, Some("head"), 50);
    live(&mut world, 40);
    let start = world.snapshot();
    let before = table(&world).clone();
    for order in [Order::Staff { how: 0 }, Order::Inspect, Order::Shadow { how: 1 }, Order::Bet { area: 3 }] {
        rich(&mut world);
        world.provide(&order).unwrap();
    }
    let after = table(&world).clone();
    assert!(after.capacity < before.capacity && after.fear > before.fear && after.evasion < before.evasion);
    assert_eq!(world.provide(&Order::Measure { chain: 9, how: 0 }), Err(Refusal::OutOfLimits));
    live(&mut world, 90);
    let mut again = World::restore(DATA.0.clone(), DATA.1, &start).unwrap();
    while again.today() < world.today() {
        rich(&mut again);
        again.repeat(&world.state().orders);
        again.advance();
        again.forget_events();
    }
    assert_eq!(again.state().supply, world.state().supply);
    assert!(world.verify().is_empty());

    let mut town = played(83, Some("councillor"), 40);
    live(&mut town, 40);
    assert_eq!(town.provide(&Order::Inspect), Err(Refusal::NotYourPower));
}

#[test]
fn families_are_followed_for_decades() {
    let mut world = played(84, Some("mayor"), 30);
    live(&mut world, 365 * 12);
    let families = &world.state().story.as_ref().unwrap().families;
    assert_eq!(families.len(), 6);
    assert!(families.iter().all(|one| one.costs > 0 && one.table <= 4));
    assert!(families.iter().map(|one| one.notes.len()).sum::<usize>() >= 6, "{families:?}");
    let tables: std::collections::BTreeSet<u8> = families.iter().map(|one| one.table).collect();
    assert!(tables.len() >= 2, "they do not all live the same life: {families:?}");
}
