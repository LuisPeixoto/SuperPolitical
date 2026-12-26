//! Life outside politics is in the game only because each part of it changes something else (EXT-01).

mod common;

use common::{live, played};
use sp_core::{CountryId, EventKind};
use sp_culture::Custom;
use sp_engine::World;
use sp_government::Refusal;

fn brazil(world: &World) -> CountryId {
    world.geography().country_by_code("BR").unwrap()
}

/// Two worlds with the same luck: in the second one the government does something.
fn compared(seed: u64, days: i32, does: impl Fn(&mut World)) -> (World, World) {
    let mut quiet = played(seed, Some("head"), 46);
    live(&mut quiet, 40);
    let mut other = quiet.twin();
    does(&mut other);
    live(&mut quiet, days);
    live(&mut other, days);
    (quiet, other)
}

#[test]
fn visitors_bring_money_from_abroad() {
    let (quiet, other) = compared(3, 420, |world| {
        world.custom(&Custom::Campaign { level: 100 }).unwrap();
        world.custom(&Custom::Visas { open: true }).unwrap();
    });
    let at = brazil(&quiet).index();
    let visitors = |world: &World| world.state().culture.lives[at].visitors;
    assert!(visitors(&other) * 100 > visitors(&quiet) * 112, "{} against {}", visitors(&other), visitors(&quiet));
    let support = |world: &World| world.state().economy.nations[at].support;
    assert!(support(&other) > support(&quiet));
}

#[test]
fn culture_gives_work_and_pride() {
    let (quiet, other) = compared(5, 500, |world| {
        for which in 0..4 {
            world.custom(&Custom::Culture { which, level: 90 }).unwrap();
        }
    });
    let at = brazil(&quiet).index();
    let life = |world: &World| world.state().culture.lives[at].clone();
    assert!(life(&other).pride > life(&quiet).pride + 20);
    let people = quiet.state().economy.nations[at].people;
    let jobs = |world: &World| life(world).jobs(people).iter().sum::<i64>();
    assert!(jobs(&other) > jobs(&quiet) + 100_000);
    // Somebody pays for it.
    let relief = |world: &World| world.state().governments.nations[at].relief.iter().map(|one| one.amount).sum::<i64>();
    let mut paying = played(5, Some("head"), 46);
    live(&mut paying, 40);
    let before = relief(&paying);
    paying.custom(&Custom::Culture { which: 0, level: 90 }).unwrap();
    assert!(relief(&paying) > before);
}

#[test]
fn a_cup_changes_what_people_think_and_is_forgotten() {
    let mut world = played(6, Some("head"), 46);
    let at = brazil(&world);
    assert_eq!(world.custom(&Custom::Receive), Err(Refusal::NotNow));
    world.with_culture(|culture, _| {
        for (country, life) in culture.lives.iter_mut().enumerate() {
            life.team = if country == at.index() { 97 } else { 40 };
        }
    });
    let kinds = live(&mut world, 199);
    assert!(kinds.contains(&EventKind::CupWon), "the final is on 19 July 2026");
    let cup = world.state().culture.cup.clone().unwrap();
    assert_eq!((cup.best.first(), cup.best.len()), (Some(&at), 2), "three countries make one game");
    let said = |world: &World| world.state().governments.nations[at.index()].said.iter().sum::<i64>();
    let before = said(&world);
    let strength = world.state().elections.career.as_ref().unwrap().strength;
    world.custom(&Custom::Receive).unwrap();
    assert!(said(&world) > before);
    assert!(world.state().elections.career.as_ref().unwrap().strength < strength);
    assert_eq!(world.custom(&Custom::Receive), Err(Refusal::Already));
    let happy = world.state().culture.lives[at.index()].pride;
    live(&mut world, 120);
    let proud = world.state().culture.lives[at.index()].pride;
    live(&mut world, 700);
    let later = world.state().culture.lives[at.index()].pride;
    assert!(proud > happy && proud > later, "{happy}, {proud}, {later}");
}

#[test]
fn leaders_of_a_faith_are_heard() {
    let (quiet, other) = compared(7, 150, |world| {
        for faith in [0, 1] {
            world.custom(&Custom::Meet { faith }).unwrap();
            assert_eq!(world.custom(&Custom::Meet { faith }), Err(Refusal::Already));
        }
        assert_eq!(world.custom(&Custom::Meet { faith: 6 }), Err(Refusal::Gone));
    });
    let at = brazil(&quiet).index();
    // Who is old goes to church the most, and remembers.
    let old = |world: &World| world.state().governments.nations[at].said[5];
    assert!(old(&other) > old(&quiet), "{} against {}", old(&other), old(&quiet));
}

#[test]
fn rents_phones_and_traffic_reach_the_rest_of_the_country() {
    let mut world = played(8, Some("head"), 46);
    let at = brazil(&world).index();
    live(&mut world, 40);
    let mut worse = world.twin();
    // The same months, with buses that stopped, rents that ran away and a network that grew.
    worse.with_culture(|culture, hands| {
        let life = &mut culture.lives[at];
        life.signal = (life.signal - 200).max(0);
        life.traffic = (life.traffic - 25).max(0);
        let nation = &mut hands.scene.economy.nations[at];
        nation.parts[sp_economy::Basket::Housing.index()] *= 2;
    });
    live(&mut world, 28);
    live(&mut worse, 28);
    let capacity = |world: &World| world.state().economy.nations[at].capacity;
    assert!(capacity(&worse) < capacity(&world), "an hour in the traffic is not free");
    let students = |world: &World| world.state().governments.nations[at].said[6];
    assert!(students(&worse) < students(&world), "rents are felt by who does not own a home");
}
