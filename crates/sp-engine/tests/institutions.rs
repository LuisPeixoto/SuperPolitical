//! Institutions (phase 9): secrets come out alone, the player is found as anybody else, and what a court or a parliament decides is done.

mod common;

use std::sync::Arc;

use sp_core::{EffectKind, Event, EventId, EventKind, Seed};
use sp_engine::World;
use sp_geo::package;
use sp_government::Refusal;
use sp_institutions::acts::{self, NO_BODY};
use sp_institutions::{Measure, cases};

use common::{FEW, live, played};

/// The first causes of an event, one after the other.
fn chain(all: &[(EventId, Event)], from: EventId) -> Vec<EventKind> {
    let mut found = Vec::new();
    let mut next = Some(from);
    while let Some(event) = next.and_then(|id| all.iter().find(|(other, _)| *other == id)) {
        found.push(event.1.kind);
        next = event.1.causes.first().copied();
    }
    found
}

#[test]
fn a_scandal_is_born_found_and_brings_somebody_down() {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    let mut world = World::new(Arc::new(geography), print, Seed::new(1), "2026-01-01".parse().unwrap(), None);
    let mut all: Vec<(EventId, Event)> = Vec::new();
    for _ in 0..365 * 4 {
        world.advance();
        all.extend(world.log().iter().map(|(id, event)| (id, event.clone())));
        world.forget_events();
    }
    let condemned: Vec<EventId> = all
        .iter()
        .filter(|(_, event)| {
            event.kind == EventKind::CaseDecided
                && event.effects.iter().any(|one| one.what == EffectKind::Worked && one.amount == 1)
        })
        .map(|(id, _)| *id)
        .collect();
    assert!(condemned.len() > 10, "only {} were condemned in four years", condemned.len());
    let stories: Vec<Vec<EventKind>> = condemned.iter().map(|&id| chain(&all, id)).collect();
    // A newspaper told it, there was a case, somebody was accused and condemned, and it goes back to how they got there.
    assert!(
        stories.iter().any(|story| {
            [EventKind::CaseDecided, EventKind::Charged, EventKind::CaseOpened, EventKind::ScandalBroke]
                .iter()
                .all(|kind| story.contains(kind))
                && story.len() > 4
        }),
        "no story is whole: {stories:?}"
    );
    let fell = all
        .iter()
        .filter(|(_, event)| event.kind == EventKind::Charged)
        .any(|(id, _)| all.iter().any(|(_, event)| event.kind == EventKind::MinisterLeft && event.causes.contains(id)));
    assert!(fell, "nobody lost anything");
    assert_eq!(world.verify(), Vec::<String>::new());
}

#[test]
fn the_player_is_found_as_anybody_else() {
    let mut world = played(7, Some("head"), 46);
    live(&mut world, 40);
    let country = world.geography().country_by_code("BR").unwrap();
    let me = world.state().elections.career.as_ref().unwrap().person;
    world.with_institutions(|all, hands| {
        let other = hands.governments.nations[country.index()].ministries[0].minister;
        let eyes = all.eyes_of(country);
        let origin = hands.scene.people.origin(me);
        let mut mine = acts::commit(hands, 900, country, me, 0, NO_BODY, origin);
        let mut theirs = acts::commit(hands, 900, country, other, 0, NO_BODY, origin);
        // The same trail has the same chance, whoever left it.
        (mine.trail, theirs.trail) = (600, 600);
        assert_eq!(acts::risk(&mine, &eyes), acts::risk(&theirs, &eyes));
        assert!(acts::risk_in(&mine, &eyes, 48) > 40);
        // A clear act of the player ends in a case, and the case can end the office.
        mine.trail = 980;
        mine.number = 901;
        all.acts.push(mine);
    });
    let mut kinds = Vec::new();
    let mut mine = false;
    for _ in 0..12 * 5 {
        kinds.extend(live(&mut world, 30));
        mine |= world.state().institutions.cases.iter().any(|case| case.act.person == me);
    }
    assert!(mine && kinds.contains(&EventKind::CaseOpened), "nobody found it in five years");
}

#[test]
fn a_parliament_that_votes_for_the_end_ends_a_government() {
    let mut world = played(3, Some("head"), 46);
    live(&mut world, 20);
    let country = world.geography().country_by_code("BR").unwrap();
    let me = world.state().elections.career.as_ref().unwrap().person;
    world.with_institutions(|all, hands| {
        let origin = hands.scene.people.origin(me);
        let act = acts::commit(hands, 1, country, me, 0, NO_BODY, origin);
        all.discover(hands, act, 2, None);
        for party in &mut hands.governments.nations[country.index()].parliament.parties {
            (party.bond, party.inside) = (40, false);
        }
        let event = all.cases[0].event;
        all.impeachments.push(cases::Impeachment {
            country,
            asked: hands.scene.day,
            vote: hands.scene.day.plus_days(1),
            requests: 3,
            event,
        });
    });
    let kinds = live(&mut world, 2);
    assert!(kinds.contains(&EventKind::ImpeachmentVoted));
    let state = world.state();
    assert!(state.governments.me.is_none(), "the player still governs");
    assert_ne!(
        world.view().offices.holder(world.geography(), sp_core::Place::Country(country)).map(|one| one.0),
        Some(me)
    );
    let career = state.elections.career.as_ref().unwrap();
    assert!(career.barred.is_some_and(|until| until > world.today().plus_years(7)));
    assert_eq!(career.falls.last().unwrap().kind, sp_elections::career::FallKind::Removed as u8);
    assert_eq!(world.step(&sp_elections::Step::Run { office: "mayor".into() }), Err(Refusal::Barred));
    assert_same_after_saving(&mut world);
}

/// A copy of the world goes on as the world does.
fn assert_same_after_saving(world: &mut World) {
    let bytes = world.snapshot();
    let mut copy = World::restore(FEW.0.clone(), FEW.1, &bytes).unwrap();
    assert_eq!(copy.fingerprint(), world.fingerprint());
    for _ in 0..40 {
        copy.advance();
        world.advance();
    }
    assert_eq!(copy.fingerprint(), world.fingerprint());
}

#[test]
fn the_player_talks_receives_names_and_looks_abroad() {
    let mut world = played(11, Some("head"), 46);
    live(&mut world, 60);
    let country = world.geography().country_by_code("BR").unwrap();
    let before = world.state().institutions.account.as_ref().unwrap().followers;
    world.measure(&Measure::Post { kind: 1, tone: 0, about: 2, days: 0 }).unwrap();
    let account = world.state().institutions.account.as_ref().unwrap();
    assert!(account.followers >= before && account.posts[0].event.is_some());
    world.measure(&Measure::Post { kind: 4, tone: 0, about: 0, days: 0 }).unwrap();
    for _ in 0..4 {
        world.measure(&Measure::Answer { choice: 0 }).unwrap();
    }
    assert_eq!(world.measure(&Measure::Answer { choice: 0 }), Err(Refusal::Gone));
    assert_eq!(world.measure(&Measure::Post { kind: 9, tone: 0, about: 0, days: 0 }), Err(Refusal::OutOfLimits));

    let groups = world.state().institutions.groups.clone();
    assert_eq!(groups.len(), 10);
    world.measure(&Measure::Receive { group: 0 }).unwrap();
    world.measure(&Measure::Promise { group: 0 }).unwrap();
    assert_eq!(world.measure(&Measure::Refuse { group: 0 }), Err(Refusal::Already));

    let friend = world.geography().country_by_code("US").unwrap();
    world.measure(&Measure::Operate { target: friend.0, goal: 1 }).unwrap();
    assert_eq!(world.measure(&Measure::Operate { target: friend.0, goal: 1 }), Err(Refusal::Already));
    assert_eq!(world.measure(&Measure::Operate { target: country.0, goal: 1 }), Err(Refusal::Gone));
    let kinds = live(&mut world, 200);
    assert!(kinds.contains(&EventKind::OperationEnded) || kinds.contains(&EventKind::SpyCaught));
    assert!(!world.state().institutions.agents.as_ref().unwrap().reports.is_empty());
    // A regulator has a term that who governs cannot cut, and a state company does not.
    let company = 5;
    world.measure(&Measure::Director { agency: company, close: true }).unwrap();
    assert_eq!(world.measure(&Measure::Director { agency: 4, close: true }), Err(Refusal::NotNow));
    assert_same_after_saving(&mut world);
}
