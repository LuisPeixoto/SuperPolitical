//! People with a memory, families, work, and three generations of the same player.

use std::sync::{Arc, LazyLock};

use sp_core::codec::Fingerprint;
use sp_core::{EventKind, MunicipalityId, PersonId, Seed};
use sp_elections::Step;
use sp_engine::World;
use sp_geo::{Geography, package};
use sp_government::Refusal;
use sp_lives::Deed;
use sp_lives::memory::why;
use sp_people::{NewPlayer, Sex};

static FEW: LazyLock<(Arc<Geography>, Fingerprint)> = LazyLock::new(|| {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    (Arc::new(geography.keep(&["BR", "US", "PT"])), print)
});

fn played(seed: u64, office: Option<&str>, age: i32) -> World {
    let (geography, print) = &*FEW;
    let day = "2026-01-01".parse().unwrap();
    let home = geography.municipalities.names.iter().position(|name| name == "Campos dos Goytacazes").unwrap();
    let mut other = World::new(geography.clone(), *print, Seed(9), day, None);
    other.advance();
    let head = other.state().offices.holders().next().unwrap();
    let mut traits = other.state().people.traits(geography, Seed(9), head);
    (traits.skills, traits.profession, traits.degree) = ([80, 78, 70, 82, 70, 70], 2, 2);
    let player = NewPlayer {
        given: "Marina".into(),
        family: "Couto".into(),
        sex: Sex::Female,
        birth: day.plus_years(-age),
        home: MunicipalityId::from_index(home),
        traits,
        mortal: true,
        office: office.map(str::to_owned),
    };
    World::new(geography.clone(), *print, Seed(seed), day, Some(player))
}

fn live(world: &mut World, days: i32) -> Vec<EventKind> {
    let mut kinds = Vec::new();
    for _ in 0..days {
        world.advance();
        kinds.extend(world.log().iter().map(|(_, event)| event.kind));
        world.forget_events();
    }
    kinds
}

fn me(world: &World) -> PersonId {
    world.state().people.player().unwrap().person
}

#[test]
fn ministers_remember_and_answer() {
    let mut world = played(3, Some("head"), 46);
    let mut told = Vec::new();
    for _ in 0..365 * 5 {
        world.advance();
        told.extend(
            world
                .log()
                .iter()
                .filter(|(_, event)| {
                    matches!(
                        event.kind,
                        EventKind::MinisterDisagreed | EventKind::SecretLeaked | EventKind::MinisterLeft
                    )
                })
                .map(|(_, event)| event.clone()),
        );
        world.forget_events();
    }
    let of = |kind: EventKind| told.iter().filter(|event| event.kind == kind).count();
    assert!(of(EventKind::MinisterLeft) > 0 && of(EventKind::MinisterDisagreed) + of(EventKind::SecretLeaked) > 0);
    // Nobody can know who told the press: the record itself does not say it (SIM-07).
    assert!(told.iter().filter(|event| event.kind == EventKind::SecretLeaked).all(|event| event.people.is_empty()));
    let recalls = &world.state().lives.recalls;
    assert!(!recalls.is_empty() && recalls.len() < 3_000);
    assert!(world.verify().is_empty());
}

#[test]
fn a_life_outside_politics() {
    let mut world = played(4, None, 30);
    live(&mut world, 40);
    let work = world.state().lives.work.clone().unwrap();
    assert!(work.openings.len() >= 8 && work.job.is_none());
    assert_eq!(world.live_on(&Deed::Answer { choice: 0 }), Err(Refusal::Gone));
    // The best chances first, until somebody says yes.
    let mut hired = false;
    for _ in 0..12 {
        let work = world.state().lives.work.clone().unwrap();
        let traits = world.state().people.player().unwrap().traits.clone();
        let best = work.openings.iter().max_by_key(|one| work.chance(&traits, &one.post, false)).unwrap().number;
        world.live_on(&Deed::Apply { opening: best }).unwrap();
        assert_eq!(world.live_on(&Deed::Apply { opening: best }), Err(Refusal::Already));
        world.live_on(&Deed::Answer { choice: 0 }).unwrap();
        hired = world.state().lives.work.as_ref().unwrap().job.is_some();
        if hired {
            break;
        }
        live(&mut world, 30);
    }
    assert!(hired, "nobody hired a lawyer in a year");
    assert_eq!(world.live_on(&Deed::Raise), Err(Refusal::NotNow), "a raise is asked after a year");
    let savings = world.state().elections.career.as_ref().unwrap().savings;
    world.live_on(&Deed::Study { hours: 20 }).unwrap();
    world.live_on(&Deed::Exam).unwrap();
    assert_eq!(world.live_on(&Deed::Study { hours: 90 }), Err(Refusal::OutOfLimits));
    let kinds = live(&mut world, 365 * 4);
    assert!(kinds.contains(&EventKind::ExamTaken));
    assert!(world.state().elections.career.as_ref().unwrap().savings > savings);
    let before = world.state().people.player().unwrap().traits.skills[0];
    world.live_on(&Deed::Course { course: 0 }).unwrap();
    live(&mut world, 230);
    assert!(world.state().people.player().unwrap().traits.skills[0] > before);
    world.live_on(&Deed::Family).unwrap();
}

#[test]
fn people_answer_to_how_they_are_treated() {
    let mut world = played(5, Some("head"), 46);
    live(&mut world, 5);
    let country = world.geography().country_by_code("BR").unwrap();
    let leader = world.state().governments.nations[country.index()]
        .parliament
        .parties
        .iter()
        .filter_map(|party| party.leader)
        .next()
        .unwrap();
    let known = |world: &World| world.state().lives.known(&world.view(), &world.state().governments, leader);
    let before = known(&world);
    world.live_on(&Deed::Meet { person: leader.0 }).unwrap();
    assert_eq!(world.live_on(&Deed::Meet { person: leader.0 }), Err(Refusal::Already));
    world.live_on(&Deed::Deal { person: leader.0 }).unwrap();
    world.live_on(&Deed::Investigate { person: leader.0 }).unwrap();
    assert!(known(&world) > before + 30);
    let recalls = &world.state().lives.recalls;
    assert!(recalls.of(leader).iter().any(|one| one.about == me(&world) && one.why == why::TALKED));
    let facts = world.state().lives.facts(&world.view(), &world.state().governments, leader);
    assert!(!facts.is_empty() && facts == world.state().lives.facts(&world.view(), &world.state().governments, leader));
}

#[test]
fn three_generations_of_one_player() {
    let mut world = played(8, Some("mayor"), 52);
    let mut names = Vec::new();
    for generation in 0..3 {
        let mine = me(&world);
        names.push(world.state().people.name(world.geography(), mine));
        let mut days = 0;
        while !world.state().lives.waiting {
            live(&mut world, 30);
            days += 30;
            // Some lives end with a farewell, and others with a death.
            if generation == 1 && days > 365 * 14 {
                let _ = world.live_on(&Deed::Retire);
            }
            assert!(days < 365 * 75, "nobody lives this long");
        }
        let past = *world.state().lives.past.last().unwrap();
        assert_eq!((past.person, world.state().lives.past.len()), (mine, generation + 1));
        assert!((3..=98).contains(&past.score) && past.event.0 > 0);
        assert!(world.step(&Step::Resign).is_err());
        let able = world.state().lives.successors(&world.view(), &world.state().governments, mine);
        assert!(!able.is_empty(), "nobody to go on");
        assert_eq!(world.live_on(&Deed::GoOn { person: mine.0 }), Err(Refusal::Gone));
        let next = able[0].0;
        world.live_on(&Deed::GoOn { person: next.0 }).unwrap();
        assert_eq!(me(&world), next);
        assert!(!world.state().lives.waiting && world.state().lives.work.is_some());
        // A child has the name of the family, and a face that comes from the parents.
        if world.state().people.parents(next).is_some_and(|parents| parents.contains(&mine)) {
            let family = names.last().unwrap().split(' ').next_back().unwrap().to_owned();
            assert!(world.state().people.name(world.geography(), next).ends_with(&family));
        }
        assert!(world.verify().is_empty(), "{:?}", world.verify());
        let copy = World::restore(FEW.0.clone(), FEW.1, &world.snapshot()).unwrap();
        assert_eq!(copy.fingerprint(), world.fingerprint());
    }
}

#[test]
fn two_worlds_have_other_politicians_in_2050() {
    let leaders = |seed: u64| {
        let (geography, print) = &*FEW;
        let mut world = World::new(geography.clone(), *print, Seed(seed), "2026-01-01".parse().unwrap(), None);
        live(&mut world, 365 * 24);
        let state = world.state();
        state.governments.nations[0]
            .parliament
            .parties
            .iter()
            .filter_map(|party| party.leader)
            .map(|leader| state.people.name(world.geography(), leader))
            .collect::<Vec<_>>()
    };
    assert_ne!(leaders(1), leaders(2));
}

#[test]
fn a_free_world_changes_and_its_accounts_close() {
    use sp_engine::sandbox::Tool;
    let (geography, print) = &*FEW;
    let mut world = World::new(geography.clone(), *print, Seed(6), "2026-01-01".parse().unwrap(), None);
    let brazil = geography.country_by_code("BR").unwrap();
    let states = geography.country_by_code("US").unwrap();
    let money = Tool::Money { country: brazil.0, millions: 50_000 };
    assert_eq!(world.shape(&money), Err(Refusal::NotYourPower));
    world.set_free();
    live(&mut world, 40);
    let region = geography.regions_of(brazil).start as u32;
    let leader = world.state().governments.nations[brazil.index()]
        .parliament
        .parties
        .iter()
        .filter_map(|party| party.leader)
        .find(|&leader| world.state().offices.post(geography, leader).is_none())
        .unwrap();
    let tools = [
        money,
        Tool::Product { country: brazil.0, percent: 130 },
        Tool::Inflation { country: brazil.0, value: 180 },
        Tool::Idle { country: states.0, value: 120 },
        Tool::Water { country: brazil.0, dry: 9 },
        Tool::Approval { country: brazil.0, value: 700 },
        Tool::Forces { country: brazil.0, people: 500_000 },
        Tool::Bloc { country: brazil.0, bloc: 2, joins: true },
        Tool::Leader { country: brazil.0, person: Some(leader.0) },
        Tool::Border { region, country: states.0 },
        Tool::Price { product: 1, percent: 180 },
        Tool::Disaster { country: states.0, kind: 2 },
        Tool::Disaster { country: brazil.0, kind: 1 },
        Tool::War { one: brazil.0, other: states.0 },
        Tool::Discovery { country: brazil.0, percent: 80 },
        Tool::Regime { country: brazil.0, regime: 2 },
    ];
    for tool in &tools {
        world.shape(tool).unwrap_or_else(|why| panic!("{tool:?}: {why}"));
        assert!(world.verify().is_empty(), "{tool:?}: {:?}", world.verify());
    }
    assert_eq!(world.shape(&Tool::Product { country: brazil.0, percent: 9_000 }), Err(Refusal::OutOfLimits));
    let conflict = world.state().affairs.conflicts.iter().find(|one| one.is_open()).unwrap().number;
    world.shape(&Tool::Peace { conflict }).unwrap();
    live(&mut world, 800);
    assert!(world.verify().is_empty(), "{:?}", world.verify());
    assert!(world.state().economy.created > 0);
    // Undoing is going back to the copy of before, and the same tools give the same world.
    let copy = World::restore(geography.clone(), *print, &world.snapshot()).unwrap();
    assert_eq!(copy.fingerprint(), world.fingerprint());
}
