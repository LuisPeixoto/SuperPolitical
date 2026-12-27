//! Governments that decide alone, and a player who governs by the same rules.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use sp_core::codec::Fingerprint;
use sp_core::{EventKind, MunicipalityId, Place, Seed};
use sp_engine::World;
use sp_geo::{Field, Geography, package};
use sp_government::act::Metric;
use sp_government::{Act, Lever, Refusal, rules};
use sp_people::{NewPlayer, Sex};

static DATA: LazyLock<(Arc<Geography>, Fingerprint)> = LazyLock::new(|| {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    (Arc::new(geography.keep(&["BR", "US", "DE", "UY", "PT"])), print)
});

fn campos() -> MunicipalityId {
    let geography = &*DATA.0;
    let at = geography.municipalities.names.iter().position(|name| name == "Campos dos Goytacazes").unwrap();
    MunicipalityId::from_index(at)
}

fn world(seed: u64, office: Option<&str>) -> World {
    let geography = &DATA.0;
    let day = "2026-01-01".parse().unwrap();
    let player = office.map(|office| {
        let mut other = World::new(geography.clone(), DATA.1, Seed::new(9), day, None);
        other.advance();
        let head = other.state().offices.holder(geography, Place::Country(geography.country_of(campos()))).unwrap().0;
        NewPlayer {
            given: "Marina".into(),
            family: "Couto".into(),
            sex: Sex::Female,
            birth: "1985-05-04".parse().unwrap(),
            home: campos(),
            traits: other.state().people.traits(geography, Seed::new(9), head),
            mortal: false,
            office: Some(office.into()),
        }
    });
    World::new(geography.clone(), DATA.1, Seed::new(seed), day, player)
}

fn live(world: &mut World, days: i32) -> BTreeMap<EventKind, usize> {
    let mut kinds = BTreeMap::new();
    for _ in 0..days {
        world.advance();
        for (_, event) in world.log().iter() {
            *kinds.entry(event.kind).or_default() += 1;
        }
        world.forget_events();
    }
    kinds
}

fn law(id: &str) -> u16 {
    rules().laws.iter().find(|law| law.id == id).unwrap().number
}

fn kind(id: &str) -> u8 {
    rules().kind_called(id).unwrap().number
}

/// A mandate ends: whoever wins the next vote governs, and the player keeps the office only when it is them.
#[test]
fn an_office_ends_with_its_term() {
    let mut world = world(3, Some("head"));
    let place = Place::Country(world.geography().country_of(campos()));
    live(&mut world, 365 * 2);
    let holder = world.state().offices.holder(world.geography(), place).unwrap().0;
    let me = world.state().people.player().unwrap().person;
    assert_eq!(world.state().governments.me.is_some(), holder == me);
}

/// The three levels go on for years with nobody playing: laws of the country, rules of regions and towns, ministers, works and crises.
#[test]
fn governments_of_the_three_levels_work_alone() {
    let mut world = world(3, None);
    let kinds = live(&mut world, 365 * 8);
    let of = |kind: EventKind| kinds.get(&kind).copied().unwrap_or(0);
    assert!(of(EventKind::LawPassed) > 40, "{kinds:?}");
    assert!(of(EventKind::LawRejected) > 0 && of(EventKind::MinisterNamed) > 20, "{kinds:?}");
    assert!(
        of(EventKind::WorkOpened) > 5 && of(EventKind::CrisisDecided) > 5 && of(EventKind::LocalLaws) > 20,
        "{kinds:?}"
    );
    assert_eq!(world.verify(), Vec::<String>::new());
    let changed = &world.state().governments.local;
    let first = sp_government::state::Local::new(&DATA.0, rules());
    assert!(changed.towns != first.towns && changed.regions != first.regions);
    let copy = World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).unwrap();
    assert_eq!(copy.fingerprint(), world.fingerprint());
}

/// The same law, by the same code, from the player and from everybody else (SIM-06). It is felt when it holds.
#[test]
fn a_president_brings_a_law_and_it_changes_the_country() {
    let mut world = world(4, Some("head"));
    let brazil = DATA.0.country_of(campos());
    let me = world.state().people.player().unwrap().person;
    assert_eq!(world.state().offices.holder(&DATA.0, Place::Country(brazil)).unwrap().0, me);
    let act = Act::Propose { law: law("minimum-wage"), kind: kind("provisional"), values: vec![50_000] };
    assert_eq!(world.may(&act), Ok(()));
    world.act(&act).unwrap();
    assert_eq!(world.act(&act), Err(Refusal::Already), "one at a time");
    live(&mut world, 30);
    let government = world.state().governments.of(brazil);
    assert!(
        government.laws.iter().any(|line| line.law == law("minimum-wage") && line.until.is_some()),
        "it holds before the vote"
    );
    assert!(government.applied[Lever::Assistance as usize] > 0);
    // Nobody signs, appoints or decides for her.
    let decisions = &world.state().governments.decisions;
    assert_eq!((decisions.len(), decisions[0].metric), (1, Metric::Approval as u8));
    live(&mut world, 300);
    assert!(world.state().governments.decisions[0].seen.is_some(), "what happened is measured");
}

/// GOV-01: what an office cannot do is refused by the engine, whatever the interface asks for.
#[test]
fn an_office_cannot_do_what_belongs_to_another() {
    let mut world = world(5, Some("mayor"));
    let brazil = DATA.0.country_of(campos());
    let before = world.fingerprint();
    for (act, why) in [
        (Act::Propose { law: law("minimum-wage"), kind: kind("ordinary"), values: vec![50_000] }, Refusal::OtherLevel),
        (Act::Propose { law: law("student-pass"), kind: kind("amendment"), values: vec![50_000] }, Refusal::WrongKind),
        (
            Act::Propose { law: law("student-pass"), kind: kind("ordinary"), values: vec![900_000] },
            Refusal::OutOfLimits,
        ),
        (Act::Create { body: 14 }, Refusal::NotYourPower),
        (Act::Inspect { contract: 1 }, Refusal::NotYourPower),
        (Act::Divide { shares: vec![250, 0, 0, 0, 0, 0, 0, 0] }, Refusal::OutOfLimits),
        (Act::Sign { bill: 99 }, Refusal::Gone),
    ] {
        assert_eq!(world.act(&act), Err(why), "{act:?}");
    }
    assert_eq!(world.fingerprint(), before, "what is refused changes nothing");
    let elsewhere = DATA.0.municipalities_of(brazil).start as u32;
    assert_eq!(world.act(&Act::Build { work: 2, town: elsewhere }), Err(Refusal::OtherLevel));
}

#[test]
fn a_mayor_passes_a_law_in_the_council_and_the_city_changes() {
    let mut world = world(6, Some("mayor"));
    let me = world.state().governments.me.clone().unwrap();
    assert_eq!(me.council.as_ref().unwrap().members(0), 25);
    let act = Act::Propose { law: law("student-pass"), kind: kind("ordinary"), values: vec![100_000] };
    world.act(&act).unwrap();
    let number = world.state().governments.local_bills[0].number;
    for party in 0..me.council.unwrap().parties.len() as u8 {
        let _ = world.act(&Act::Persuade { bill: number, party });
    }
    live(&mut world, 170);
    let place = campos().index();
    let rules = rules();
    let at = rules.laws_of(sp_government::Level::Town).position(|line| line.id == "student-pass").unwrap();
    let byte = world.state().governments.local.of(rules, sp_government::Level::Town, place)[at];
    let holds = byte == 200;
    let refused = world.state().governments.local_bills.is_empty();
    assert!(holds || refused, "it was voted: {byte}");
    assert_eq!(world.verify(), Vec::<String>::new());
}

/// Living the past again gives the same world, with what the player did in it (ADR 0007).
#[test]
fn what_the_player_did_is_done_again_on_the_same_days() {
    let mut world = world(7, Some("head"));
    live(&mut world, 20);
    let copy = world.snapshot();
    live(&mut world, 11);
    world.act(&Act::Propose { law: law("tariffs"), kind: kind("decree"), values: vec![180_000] }).unwrap();
    live(&mut world, 9);
    let ministry = world.state().governments.of(DATA.0.country_of(campos())).ministries[3].body;
    world.act(&Act::Search { body: ministry }).unwrap();
    let person = world.state().governments.me.as_ref().unwrap().shortlist[0].person.0;
    world.act(&Act::Appoint { body: ministry, person }).unwrap();
    live(&mut world, 40);
    let mut again = World::restore(DATA.0.clone(), DATA.1, &copy).unwrap();
    while again.today() < world.today() {
        again.repeat(&world.state().orders);
        again.advance();
        again.forget_events();
    }
    assert_eq!(again.fingerprint(), world.fingerprint());
}

#[test]
fn a_councillor_and_a_governor_have_their_own_tools() {
    let mut councillor = world(8, Some("councillor"));
    let me = councillor.state().people.player().unwrap().person;
    assert_ne!(
        councillor.state().offices.holder(&DATA.0, Place::Municipality(campos())).unwrap().0,
        me,
        "she is not the mayor"
    );
    councillor.act(&Act::Inspect { contract: 0 }).unwrap();
    councillor.act(&Act::Propose { law: law("night-bus"), kind: kind("ordinary"), values: vec![60_000] }).unwrap();
    assert_eq!(councillor.act(&Act::Decide { choice: 0 }), Err(Refusal::NotYourPower));
    let mut governor = world(8, Some("governor"));
    let rio = DATA.0.municipalities.regions[campos().index()];
    governor.act(&Act::Negotiate { region: rio.0, topic: 1 }).unwrap();
    assert_eq!(governor.act(&Act::Negotiate { region: rio.0, topic: 1 }), Err(Refusal::Already));
    governor.act(&Act::Propose { law: law("region-police"), kind: kind("decree"), values: vec![120_000] }).unwrap_err();
    governor.act(&Act::Propose { law: law("region-police"), kind: kind("ordinary"), values: vec![120_000] }).unwrap();
    live(&mut governor, 60);
    assert_eq!(governor.verify(), Vec::<String>::new());
    assert!(DATA.0.total(campos().index()..campos().index() + 1, Field::Population) > 0);
}
