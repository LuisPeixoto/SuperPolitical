//! Several people in the same world (MOD-07).

mod common;

use common::{FEW, live, played};
use sp_core::{CountryId, MunicipalityId};
use sp_culture::Custom;
use sp_engine::World;
use sp_geopolitics::Move;
use sp_government::Refusal;
use sp_people::{NewPlayer, Sex};

fn code(world: &World, code: &str) -> CountryId {
    world.geography().country_by_code(code).unwrap()
}

/// Somebody who arrives, in the largest city of a country.
fn guest(world: &World, country: &str, given: &str, office: Option<&str>) -> NewPlayer {
    let geography = world.geography();
    let home = geography
        .municipalities_of(code(world, country))
        .max_by_key(|&town| world.state().population.of(MunicipalityId::from_index(town)))
        .unwrap();
    let somebody = world.state().offices.holders().next().unwrap();
    NewPlayer {
        given: given.into(),
        family: "Prado".into(),
        sex: Sex::Male,
        birth: world.today().plus_years(-50),
        home: MunicipalityId::from_index(home),
        traits: world.state().people.traits(geography, world.seed(), somebody),
        mortal: true,
        office: office.map(str::to_owned),
    }
}

fn two() -> World {
    let mut world = played(3, Some("head"), 46);
    live(&mut world, 20);
    world.share("marina");
    let other = guest(&world, "PT", "Elias", Some("head"));
    assert_eq!(world.welcome("elias", other), Ok(1));
    world
}

#[test]
fn two_people_govern_and_neither_sees_the_life_of_the_other() {
    let mut world = two();
    let (brazil, portugal) = (code(&world, "BR"), code(&world, "PT"));
    assert_eq!((world.who_governs(brazil), world.who_governs(portugal)), (Some(0), Some(1)));
    let again = guest(&world, "PT", "Ana", Some("head"));
    assert_eq!(world.welcome("ana", again), Err(Refusal::Already), "a country has one head");
    let names: Vec<String> = world.seen().into_iter().map(|one| one.name).collect();
    assert_eq!(names, ["marina", "elias"]);

    // Each one decides only for their own country.
    world.custom(&Custom::Campaign { level: 90 }).unwrap();
    world.sit(1);
    world.custom(&Custom::Campaign { level: 10 }).unwrap();
    let person = world.state().people.player().unwrap().person;
    assert_eq!(world.state().people.name(world.geography(), person), "Elias Prado");
    world.sit(0);
    let level = |country: CountryId| world.state().culture.lives[country.index()].campaign;
    assert_eq!((level(brazil), level(portugal)), (90, 10));
    assert_eq!(world.state().people.name(world.geography(), person), "Elias Prado", "who waits keeps their name");

    // Months pass, and both have strength again, a life and a government that waited for them.
    let strength = |world: &mut World, seat| {
        world.sit(seat);
        let now = world.state().elections.career.as_ref().unwrap().strength;
        world.sit(0);
        now
    };
    let (before, other) = (strength(&mut world, 0), strength(&mut world, 1));
    live(&mut world, 95);
    assert!(strength(&mut world, 0) >= before && strength(&mut world, 1) >= other);
    assert_eq!((world.who_governs(brazil), world.who_governs(portugal)), (Some(0), Some(1)));
    assert_eq!(world.verify(), Vec::<String>::new());
}

#[test]
fn who_looks_does_not_change_the_world_and_a_save_keeps_everybody() {
    let mut world = two();
    let mut other = world.twin();
    for day in 0..70 {
        world.advance();
        // In one of the two worlds people come and go all the time.
        other.sit(day % 2);
        other.advance();
        world.forget_events();
        other.forget_events();
    }
    other.sit(0);
    assert_eq!(world.fingerprint(), other.fingerprint());
    let mut copy = World::restore(FEW.0.clone(), FEW.1, &world.snapshot()).unwrap();
    assert_eq!(copy.fingerprint(), world.fingerprint());
    live(&mut copy, 40);
    live(&mut world, 40);
    assert_eq!(copy.fingerprint(), world.fingerprint());
}

#[test]
fn a_past_day_is_lived_again_with_what_each_one_decided() {
    let mut world = two();
    let mut again = world.twin();
    let decide = |world: &mut World| {
        world.sit(1);
        world.custom(&Custom::Visas { open: !world.state().culture.lives[code(world, "PT").index()].open }).unwrap();
        world.sit(0);
        world.custom(&Custom::Culture { which: 2, level: 70 }).unwrap();
    };
    live(&mut world, 5);
    decide(&mut world);
    live(&mut world, 5);
    let orders = world.state().orders.clone();
    for _ in 0..10 {
        again.repeat(&orders);
        again.advance();
        again.forget_events();
    }
    again.sit(0);
    assert_eq!(again.fingerprint(), world.fingerprint());
}

#[test]
fn a_country_goes_on_alone_when_somebody_is_away() {
    let mut world = two();
    let portugal = code(&world, "PT");
    let works = |world: &World| {
        world.state().governments.nations[portugal.index()].bills.len()
            + world.state().governments.nations[portugal.index()].works.len()
    };
    assert!(world.state().governments.is_held(portugal));
    let quiet = {
        let mut twin = world.twin();
        live(&mut twin, 500);
        works(&twin)
    };
    world.set_away(1, true);
    assert!(!world.state().governments.is_held(portugal));
    live(&mut world, 500);
    assert!(works(&world) != quiet || !world.state().governments.nations[portugal.index()].laws.is_empty());
    // Who comes back finds the office where it was, unless a vote gave it to somebody else.
    world.set_away(1, false);
    world.sit(1);
    assert!(world.state().elections.career.is_some());
}

#[test]
fn two_people_vote_in_the_same_room() {
    let mut world = two();
    let (brazil, portugal) = (code(&world, "BR"), code(&world, "PT"));
    let mut found = None;
    for _ in 0..900 {
        world.advance();
        world.forget_events();
        let open =
            |one: &&sp_geopolitics::state::Motion| one.passed.is_none() && one.by != brazil && one.by != portugal;
        if let Some(motion) = world.state().affairs.motions.iter().find(open) {
            found = Some(motion.number);
            break;
        }
    }
    let number = found.expect("nothing was voted in two years");
    let ballot = |world: &mut World, seat: usize, vote: u8| {
        world.sit(seat);
        let done = world.deal(&Move::Ballot { motion: number, vote });
        world.sit(0);
        done
    };
    if world.who_governs(brazil).is_some() {
        ballot(&mut world, 0, 1).unwrap();
    }
    if world.who_governs(portugal).is_some() {
        ballot(&mut world, 1, 3).unwrap();
    }
    let motion = world.state().affairs.motions.iter().find(|one| one.number == number).unwrap();
    assert!(motion.said.len() == 2, "{:?}", motion.said);
    assert_eq!((motion.said_by(brazil), motion.said_by(portugal)), (1, 3));
}

#[test]
fn two_people_run_against_each_other() {
    use sp_elections::step::Step;
    let mut world = played(5, None, 46);
    world.share("marina");
    let other = guest(&world, "BR", "Elias", None);
    world.welcome("elias", other).unwrap();
    // Both are known in the whole country, and each one has a party.
    for seat in 0..2 {
        world.sit(seat);
        world.with_elections(|elections, _, _| {
            let career = elections.career.as_mut().unwrap();
            career.party = Some(seat as u8);
            career.hold = 900;
            career.regions.iter_mut().for_each(|known| *known = 700);
        });
    }
    world.sit(0);
    // The vote of 4 October 2026.
    live(&mut world, 130);
    for seat in 0..2 {
        world.sit(seat);
        world.step(&Step::Run { office: "head".into() }).unwrap_or_else(|why| panic!("{seat}: {why:?}"));
    }
    world.sit(0);
    let brazil = code(&world, "BR");
    let race = world.state().elections.races.iter().rev().find(|race| race.country == brazil && race.you.is_some());
    let number = race.unwrap().number;
    let mut kept = world.twin();
    live(&mut world, 250);
    let race = world.state().elections.race(number).unwrap().clone();
    let winner = race.candidates[usize::from(race.winner.unwrap())].person;
    let people: Vec<_> = world.seen().iter().map(|one| one.person.unwrap()).collect();
    assert!(race.candidates.iter().filter(|one| people.contains(&one.person)).count() == 2, "both are in the race");
    // Who won has an office from January on, and who lost has what a defeat leaves, whoever they are.
    for (seat, &person) in people.iter().enumerate() {
        world.sit(seat);
        let career = world.state().elections.career.clone().unwrap();
        assert!(career.campaign.is_none(), "{seat} is still asking for votes");
        let governs = world.state().governments.me.is_some();
        assert_eq!(governs, person == winner, "seat {seat}");
        if person != winner {
            assert!(career.falls.iter().any(|fall| fall.race == Some(number)), "nobody told seat {seat} that it lost");
        }
    }
    world.sit(0);
    live(&mut kept, 250);
    assert_eq!(kept.fingerprint(), world.fingerprint());
}
