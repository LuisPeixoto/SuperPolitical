//! A war from the table of who decides it, and a light on a screen.

#[allow(dead_code)]
mod common;

use sp_core::{CountryId, EventKind, Topic};
use sp_engine::World;
use sp_geopolitics::conflicts::kind;
use sp_government::Refusal;
use sp_war::{Alarm, Order};

use common::{FEW as DATA, live, played};

fn code(world: &World, code: &str) -> CountryId {
    world.geography().country_by_code(code).unwrap()
}

fn strength(world: &mut World) {
    world.with_story(|_, stage| {
        if let Some(me) = &mut stage.governments.me {
            me.capital = 95_000;
        }
    });
}

/// The country of the player against another one.
fn fight(world: &mut World, other: &str) -> u32 {
    let (own, other) = (code(world, "BR"), code(world, other));
    world.with_affairs(|affairs, governments, scene| {
        let number =
            affairs.open_dispute(scene, 1, [own, other], None, 900, &[sp_core::Because::Of(Topic::Government)]);
        let briefs = affairs.briefs(&scene.view(), governments);
        let at = affairs.disputes.iter().position(|dispute| dispute.number == number).unwrap();
        affairs.begin_conflict(scene, &briefs, at, kind::WAR, [Some(own), Some(other)])
    })
}

#[test]
fn a_war_has_a_reason_a_general_a_road_and_papers_that_lie() {
    let mut world = played(101, Some("head"), 50);
    live(&mut world, 10);
    assert_eq!(world.command(&Order::Send { good: 0 }), Err(Refusal::Gone), "there is no war");
    fight(&mut world, "PT");
    live(&mut world, 70);
    let room = world.state().war.rooms[0].clone();
    assert!(room.reports.len() >= 5, "{room:?}");
    strength(&mut world);
    world.command(&Order::Send { good: 0 }).unwrap();
    assert!(world.state().war.rooms[0].goods[0] > room.goods[0] || room.goods[0] == 100);
    let before = world.state().war.rooms[0].general.clone();
    world.command(&Order::General { which: 0 }).unwrap();
    assert_ne!(world.state().war.rooms[0].general, before);
    world.command(&Order::Aim { aim: 2, told: false }).unwrap();
    world.command(&Order::Ration { level: 2 }).unwrap();
    world.command(&Order::Truth).unwrap();
    live(&mut world, 11);
    let last = world.state().war.rooms[0].reports[0];
    assert_eq!((last.says, last.dead_said), (last.truth, last.dead), "whoever asked for the truth has it for a month");
    assert_eq!(world.command(&Order::Ladder { up: true }), Err(Refusal::NotYourPower), "no bomb, no ladder");
    assert!(world.verify().is_empty(), "{:?}", world.verify());
    let copy = World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).unwrap();
    assert_eq!(copy.fingerprint(), world.fingerprint());
}

#[test]
fn a_war_leaves_veterans_and_a_light_can_end_two_countries() {
    let mut world = played(101, Some("head"), 50);
    live(&mut world, 10);
    let number = fight(&mut world, "US");
    live(&mut world, 20);
    let (own, other) = (code(&world, "BR"), code(&world, "US"));
    let day = world.today();
    world.set_alarm(own, Alarm { day, other, real: false, answer: 0 });
    strength(&mut world);
    let people = world.state().population.of_towns(world.geography().municipalities_of(other));
    // Waiting costs nothing when the light is wrong.
    world.command(&Order::Alarm { answer: 1 }).unwrap();
    assert_eq!(world.command(&Order::Alarm { answer: 3 }), Err(Refusal::Gone), "a light is answered once");
    world.set_alarm(own, Alarm { day, other, real: false, answer: 0 });
    world.command(&Order::Alarm { answer: 3 }).unwrap();
    let kinds: Vec<_> = world.log().iter().map(|(_, event)| event.kind).collect();
    assert!(kinds.contains(&EventKind::FireFell));
    assert!(world.state().population.of_towns(world.geography().municipalities_of(other)) < people);
    world.with_affairs(|affairs, _, scene| {
        let at = affairs.conflicts.iter().position(|one| one.number == number).unwrap();
        affairs.conflicts[at].phase = sp_geopolitics::state::phase::ENDED;
        affairs.conflicts[at].ended = Some(scene.day);
    });
    live(&mut world, 12);
    assert!(world.state().war.rooms.is_empty());
    assert!(world.state().war.home(own).unwrap().after.veterans > 0);
}
