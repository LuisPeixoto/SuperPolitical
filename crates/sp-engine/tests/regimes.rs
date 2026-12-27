//! The rules of a country, changed with votes and with tanks.

#[allow(dead_code)]
mod common;

use sp_core::{EventKind, Place};
use sp_engine::World;
use sp_government::Refusal;
use sp_regimes::{Charter, Order, form, way};

use common::{FEW as DATA, live, played};

fn brazil(world: &World) -> usize {
    world.geography().country_by_code("BR").unwrap().index()
}

fn charter(world: &World) -> &Charter {
    &world.state().regimes.charters[brazil(world)]
}

/// Gives strength, and makes every pillar hold the same.
fn hold(world: &mut World, with: i16) {
    let at = brazil(world);
    world.with_story(|_, stage| {
        if let Some(me) = &mut stage.governments.me {
            me.capital = 95_000;
        }
        stage.world.society.climates[at].approval = i64::from(with) * 10_000;
    });
    world.set_pillars(at, with);
}

#[test]
fn an_article_changes_with_votes_and_the_same_orders_give_the_same_rules() {
    let mut world = played(101, Some("head"), 50);
    live(&mut world, 40);
    let start = world.snapshot();
    assert_eq!(charter(&world).form(), form::PRESIDENTIAL);
    hold(&mut world, 92);
    let two = Order::Change { way: way::AMENDMENT, articles: vec![(1, 1), (2, 1)] };
    assert_eq!(world.rule(&two), Err(Refusal::WrongKind), "one article at a time");
    world.rule(&Order::Change { way: way::PLEBISCITE, articles: vec![(0, 1)] }).unwrap();
    assert_eq!(world.rule(&Order::Change { way: way::PLEBISCITE, articles: vec![(0, 1)] }), Err(Refusal::Already));
    let mut kinds = Vec::new();
    for _ in 0..120 {
        // People change their minds every month, so the campaign never stops.
        hold(&mut world, 92);
        kinds.extend(live(&mut world, 1));
    }
    assert!(kinds.contains(&EventKind::CharterDecided));
    assert_eq!(charter(&world).form(), form::PARLIAMENTARY);
    assert!(world.verify().is_empty());
    let copy = World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).unwrap();
    assert_eq!(copy.fingerprint(), world.fingerprint());

    let mut again = World::restore(DATA.0.clone(), DATA.1, &start).unwrap();
    hold(&mut again, 92);
    again.repeat(&world.state().orders);
    assert_eq!(charter(&again).change.as_ref().map(|change| change.way), Some(way::PLEBISCITE));
}

#[test]
fn a_coup_takes_months_and_ends_in_the_palace_or_behind_a_door() {
    let run = |with: i16| {
        let mut world = played(102, Some("councillor"), 45);
        live(&mut world, 40);
        hold(&mut world, with);
        world.rule(&Order::Change { way: way::COUP, articles: vec![(7, 2)] }).unwrap();
        for _ in 0..6 {
            hold(&mut world, with);
            live(&mut world, 30);
        }
        assert!(world.verify().is_empty());
        World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).expect("it opens again");
        world
    };
    let won = run(99);
    let me = won.state().governments.me.as_ref().expect("the player governs");
    assert!(me.office == "head" && matches!(me.place, Place::Country(_)));
    assert_eq!(charter(&won).form(), form::JUNTA);
    assert!(won.state().governments.nations[brazil(&won)].suspended, "nobody votes");
    let player = won.state().people.player().unwrap().person;
    assert_eq!(won.state().offices.holder(won.geography(), me.place).unwrap().0, player);
    let lost = run(18);
    assert!(lost.state().governments.me.is_none(), "who loses with tanks loses the office too");
    assert!(lost.state().story.as_ref().unwrap().has("coup-failed"));
}

#[test]
fn every_country_has_a_name_for_how_it_is_governed() {
    let mut world = played(103, None, 40);
    live(&mut world, 365 * 3);
    let regimes = &world.state().regimes;
    assert_eq!(regimes.charters.len(), world.geography().countries.len());
    assert!(regimes.charters.iter().all(|one| usize::from(one.form()) < sp_regimes::FORMS.len()));
    assert_eq!(world.rule(&Order::Desist), Err(Refusal::NoOffice));
}
