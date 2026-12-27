//! What comes with a sign before, what takes decades, and what belongs to one country only.

#[allow(dead_code)]
mod common;

use sp_core::EventKind;
use sp_engine::World;
use sp_government::Refusal;
use sp_planet::{CLAUSES, Order, planet_rules};

use common::{FEW as DATA, live, played};

fn strength(world: &mut World) {
    world.with_story(|_, stage| {
        if let Some(me) = &mut stage.governments.me {
            me.capital = 95_000;
        }
    });
}

#[test]
fn every_page_of_the_planet_can_be_read() {
    let rules = planet_rules();
    assert!(rules.themes.iter().all(|theme| theme.clauses.len() == CLAUSES));
    for own in &rules.own {
        assert_eq!((own.gauges.len(), own.acts.len()), (4, 5), "{}", own.id);
        assert!(own.codes.is_empty() != own.kind.is_empty(), "{}", own.id);
        for act in &own.acts {
            assert!(
                act.pt.split(' ').count() <= 11 && (act.said.max(act.trust) > 0 || act.gauges.iter().any(|&by| by > 0)),
                "{}",
                act.pt
            );
        }
    }
}

#[test]
fn a_president_has_a_project_a_table_and_a_secret() {
    let mut world = played(101, Some("head"), 50);
    live(&mut world, 50);
    strength(&mut world);
    let ours = world.state().planet.ours[0].clone();
    assert_eq!(planet_rules().own[usize::from(ours.own)].id, "brazil");
    world.decide_far(&Order::Own { act: 3 }).unwrap();
    assert!(world.state().planet.ours[0].gauges[3] > ours.gauges[3]);
    assert_eq!(world.decide_far(&Order::Own { act: 3 }), Err(Refusal::NotNow));
    world.decide_far(&Order::Project { project: 2 }).unwrap();
    strength(&mut world);
    world.decide_far(&Order::Summit { theme: 0 }).unwrap();
    let mut rounds = 0;
    while world.state().planet.summits[0].state == 0 {
        strength(&mut world);
        let summit = &world.state().planet.summits[0];
        let order = match summit.closed.iter().position(|done| !done) {
            Some(about) if rounds > 2 => Order::Speak { how: 3, about: about as u8 },
            _ => Order::Speak { how: 0, about: (rounds % summit.guests.len()) as u8 },
        };
        world.decide_far(&order).unwrap();
        rounds += 1;
    }
    assert!(rounds <= 7);
    let us = world.geography().country_by_code("US").unwrap();
    strength(&mut world);
    world.decide_far(&Order::Secret { target: us.0 as u32, kind: 3 }).unwrap();
    live(&mut world, 150);
    let planet = &world.state().planet;
    assert!(planet.secrets[0].state != 0, "{:?}", planet.secrets);
    assert!(planet.works.iter().any(|one| one.project == 2 && one.done > 10_000));
    assert!(world.verify().is_empty(), "{:?}", world.verify());
    let copy = World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).unwrap();
    assert_eq!(copy.fingerprint(), world.fingerprint());
}

#[test]
fn nothing_rare_comes_without_a_sign() {
    let mut world = played(7, None, 40);
    let mut kinds = Vec::new();
    for _ in 0..12 {
        kinds.extend(live(&mut world, 365));
    }
    let count = |kind| kinds.iter().filter(|&&one| one == kind).count();
    let (signs, came) = (count(EventKind::SignSeen), count(EventKind::SwanCame));
    assert!((6..=24).contains(&signs), "{signs}");
    assert!(came >= 1 && came < signs, "{came} of {signs}");
}
