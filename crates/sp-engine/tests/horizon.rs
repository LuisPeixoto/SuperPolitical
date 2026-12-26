//! Science, nature, markets, a company and forecasts (phase 10).

mod common;

use std::sync::atomic::{AtomicBool, AtomicU32};

use sp_core::{EventId, EventKind};
use sp_engine::forecast::{self, Idea, Track};
use sp_engine::sandbox::Tool;
use sp_engine::{Series, World};
use sp_government::Refusal;
use sp_markets::Venture;
use sp_progress::{Plan, progress_rules};

use common::{FEW, live, played};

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
fn something_new_makes_a_country_richer_and_takes_jobs() {
    let mut world = played(4, Some("head"), 46);
    let mut told = Vec::new();
    for _ in 0..365 * 6 {
        world.advance();
        told.extend(world.log().iter().map(|(id, event)| (id, event.clone())));
        world.forget_events();
    }
    // Machines that take jobs come from something a country learnt, and that from who did it first.
    let replaced = told.iter().find(|(_, event)| event.kind == EventKind::JobsReplaced).expect("no job was replaced");
    let cause = told.iter().find(|(id, _)| *id == replaced.1.causes[0]).unwrap();
    assert_eq!(cause.1.kind, EventKind::TechMastered);
    let all = &world.state().progress;
    assert!(all.warming > 1_480 && all.warming < 1_620, "the world is {} thousandths warmer", all.warming);
    assert!(!all.disasters.is_empty());
    let dead: i64 = all.disasters.iter().map(|one| one.dead).sum();
    assert!(dead > 0);
    assert_eq!(world.verify(), Vec::<String>::new());
}

#[test]
fn a_government_pushes_science_and_answers_a_disease() {
    let mut world = played(8, Some("head"), 46);
    live(&mut world, 40);
    let country = world.geography().country_by_code("BR").unwrap();
    let grid = progress_rules().technology("grid").unwrap() as u8;
    assert_eq!(world.plan(&Plan::Push { technology: grid, on: true }), Err(Refusal::NotNow));
    world.plan(&Plan::Push { technology: 1, on: true }).unwrap();
    world.plan(&Plan::Invest { share: 30_000 }).unwrap();
    let before = world.state().progress.knowhow[country.index()].clone();
    live(&mut world, 200);
    let after = &world.state().progress.knowhow[country.index()];
    assert!(after.levels[1] - before.levels[1] > after.levels[0] - before.levels[0]);
    assert!(after.invest > before.invest);

    assert_eq!(world.plan(&Plan::Answer { which: 0 }), Err(Refusal::Gone));
    world.with_institutions(|_, hands| {
        let climate = &mut hands.scene.society.climates[country.index()];
        (climate.epidemic, climate.severity) = (14, 700);
    });
    world.with_progress(|progress, hands| {
        let event = sp_core::Event {
            day: hands.scene.day,
            kind: EventKind::EpidemicBegan,
            place: sp_core::Place::Country(country),
            people: vec![],
            causes: vec![],
            effects: vec![],
        };
        progress.hear_illness(hands, &[(EventId(1), event)]);
    });
    live(&mut world, 90);
    let one = &world.state().progress.outbreaks[0];
    assert!(one.regions.iter().filter(|&&ill| ill > 0).count() > 5, "it did not travel");
    let pace = one.pace;
    world.plan(&Plan::Answer { which: 0 }).unwrap();
    world.plan(&Plan::Answer { which: 3 }).unwrap();
    live(&mut world, 40);
    assert!(world.state().progress.outbreaks[0].pace < pace);
    assert_same_after_saving(&mut world);
}

#[test]
fn a_company_lives_from_what_it_decides() {
    let mut world = played(5, Some("business"), 40);
    live(&mut world, 200);
    let firm = world.state().markets.firm.clone().unwrap();
    assert!(firm.months.len() >= 6 && firm.year().0 > 0);
    assert_eq!(firm.own(), 1000);
    world.venture(&Venture::Dial { which: 3, value: 60 }).unwrap();
    assert_eq!(world.venture(&Venture::Dial { which: 0, value: 9_000 }), Err(Refusal::OutOfLimits));
    let savings = |world: &World| world.state().elections.career.as_ref().unwrap().savings;
    let had = savings(&world);
    world.venture(&Venture::Buy { kind: 2, which: 0, money: had / 4 }).unwrap();
    assert_eq!(world.venture(&Venture::Buy { kind: 2, which: 0, money: had * 9 }), Err(Refusal::NoMoney));
    assert_eq!(world.venture(&Venture::Buy { kind: 0, which: 9_999_999, money: 1_000 }), Err(Refusal::Gone));
    let listing = world.state().markets.listings[0].company;
    world.venture(&Venture::Buy { kind: 0, which: listing, money: had / 8 }).unwrap();
    live(&mut world, 365);
    let markets = &world.state().markets;
    assert_eq!(markets.positions.len(), 2);
    assert!(markets.past.len() > 10);
    world.venture(&Venture::Sell { kind: 2, which: 0, part: 1000 }).unwrap();
    // A year of interest is more than what was put in.
    assert!(savings(&world) > had * 6 / 10);
    assert_same_after_saving(&mut world);
    world.venture(&Venture::Close).unwrap();
    assert!(world.state().markets.firm.is_none());
}

#[test]
fn a_diplomat_brings_two_countries_closer() {
    let mut world = played(6, Some("diplomat"), 38);
    let host = world.state().markets.posting.as_ref().unwrap().host;
    let home = world.geography().country_by_code("BR").unwrap();
    assert_ne!(host, home);
    for _ in 0..4 {
        world.venture(&Venture::Mission { kind: 2 }).unwrap();
        assert_eq!(world.venture(&Venture::Mission { kind: 2 }), Err(Refusal::Already));
        live(&mut world, 25);
    }
    let posting = world.state().markets.posting.as_ref().unwrap();
    assert_eq!(posting.done.iter().sum::<u32>(), 4);
    assert!(posting.done[0] > 0);
}

#[test]
fn a_forecast_of_the_past_has_what_happened() {
    let mut world = played(12, None, 40);
    live(&mut world, 365);
    let (done, stop) = (AtomicU32::new(0), AtomicBool::new(false));
    let idea = Idea { changes: Vec::new(), years: 1, copies: 14 };
    let codes = ["BR", "US", "PT"].map(|code| world.geography().country_by_code(code).unwrap());
    let told: Vec<_> =
        codes.iter().map(|&country| forecast::run(&world, country, &idea, &done, &stop).unwrap().unwrap()).collect();
    let before = world.fingerprint();
    assert_eq!(done.load(std::sync::atomic::Ordering::Relaxed), 3 * forecast::days_of(&idea));
    live(&mut world, 365);
    assert_ne!(world.fingerprint(), before);
    let (mut inside, mut all) = (0, 0);
    for (country, one) in codes.iter().zip(&told) {
        let nation = &world.state().economy.nations[country.index()];
        let real = [
            (Track::Idle, nation.idle()),
            (Track::Inflation, world.state().statistics.ago(Series::Inflation, *country, 0)),
            (Track::Debt, nation.debt_share()),
            (Track::Approval, world.state().society.climates[country.index()].approval),
            (Track::Dollar, nation.worth),
        ];
        for (track, value) in real {
            let fan = one.fans[track as usize].last().unwrap();
            all += 1;
            inside += u32::from((fan[0]..=fan[2]).contains(&value));
        }
    }
    assert!(inside * 10 >= all * 8, "{inside} of {all} were inside the margin");
}

#[test]
fn an_idea_is_tried_without_changing_the_game() {
    let mut world = played(13, Some("head"), 46);
    live(&mut world, 60);
    let country = world.geography().country_by_code("BR").unwrap();
    let before = world.fingerprint();
    let (done, stop) = (AtomicU32::new(0), AtomicBool::new(false));
    let hot = Idea { changes: vec![Tool::Rate { country: country.0, value: 3_000 }], years: 1, copies: 6 };
    let told = forecast::run(&world, country, &hot, &done, &stop).unwrap().unwrap();
    let moved = told.moved.unwrap();
    assert!(moved[Track::Product as usize][1] < 0, "interest of 30% did not hold the country back");
    assert_eq!(world.fingerprint(), before, "the forecast changed the game");
    let wrong = Idea { changes: vec![Tool::Rate { country: country.0, value: -5 }], years: 1, copies: 3 };
    assert_eq!(forecast::run(&world, country, &wrong, &done, &stop).err(), Some(Refusal::OutOfLimits));
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(forecast::run(&world, country, &hot, &done, &stop).unwrap().is_none());
}
