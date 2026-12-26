//! Countries that trust, argue, fight and make peace, with and without a player.

use std::sync::{Arc, LazyLock};

use sp_core::codec::Fingerprint;
use sp_core::{Because, CountryId, EventKind, MunicipalityId, Seed, Topic};
use sp_engine::World;
use sp_geo::{Geography, package};
use sp_geopolitics::Move;
use sp_geopolitics::conflicts::{ADVANCE, kind};
use sp_geopolitics::state::{phase, regime};
use sp_geopolitics::ties::flag;
use sp_government::Refusal;
use sp_people::{NewPlayer, Sex};

static DATA: LazyLock<(Geography, Fingerprint)> = LazyLock::new(|| {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    (geography, print)
});
/// A part of the world with rich and poor, near and far.
static SOME: LazyLock<Arc<Geography>> = LazyLock::new(|| {
    Arc::new(DATA.0.keep(&[
        "BR", "AR", "UY", "PY", "BO", "US", "DE", "FR", "SD", "SS", "TD", "CF", "UG", "RW", "BI", "CD", "YE", "SA",
    ]))
});
static FEW: LazyLock<Arc<Geography>> = LazyLock::new(|| Arc::new(DATA.0.keep(&["BR", "PY", "DE", "FR"])));

fn alone(geography: &Arc<Geography>, seed: u64) -> World {
    World::new(geography.clone(), DATA.1, Seed::new(seed), "2026-01-01".parse().unwrap(), None)
}

fn played(geography: &Arc<Geography>, town: &str, office: &str) -> World {
    let day = "2026-01-01".parse().unwrap();
    let home = geography.municipalities.names.iter().position(|name| name == town).unwrap();
    let mut other = alone(geography, 9);
    other.advance();
    let head = other.state().offices.holders().next().unwrap();
    let player = NewPlayer {
        given: "Marina".into(),
        family: "Couto".into(),
        sex: Sex::Female,
        birth: "1980-05-04".parse().unwrap(),
        home: MunicipalityId::from_index(home),
        traits: other.state().people.traits(geography, Seed::new(9), head),
        mortal: false,
        office: Some(office.into()),
    };
    World::new(geography.clone(), DATA.1, Seed::new(4), day, Some(player))
}

fn code(world: &World, code: &str) -> CountryId {
    world.geography().country_by_code(code).unwrap()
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

#[test]
fn no_conflict_comes_from_nothing() {
    let mut world = alone(&SOME, 1);
    let began = world.today();
    let mut opened = 0;
    for _ in 0..365 * 9 {
        world.advance();
        for (id, event) in world.log().iter() {
            if event.kind == EventKind::ConflictBegan {
                opened += 1;
                assert!(!event.causes.is_empty(), "{id:?} has no cause");
                assert!(event.causes.iter().all(|cause| cause.0 > 0), "{id:?} came from the beginning of the world");
            }
        }
        world.forget_events();
    }
    let affairs = &world.state().affairs;
    assert!(opened > 0 && affairs.conflicts.len() >= 2, "nobody argued enough in nine years");
    for conflict in &affairs.conflicts {
        let dispute = affairs.dispute(conflict.dispute).unwrap();
        assert!(dispute.since < conflict.since, "a conflict on the day of its dispute");
        assert!(dispute.chain.len() >= 2, "a dispute without a history");
        assert!(conflict.since.days() - began.days() > 180, "a war in the first months");
    }
    assert!(affairs.treaties.iter().any(|treaty| treaty.clauses.len() >= 2));
    assert!(affairs.motions.iter().any(|motion| motion.passed == Some(true)));
    assert!(world.verify().is_empty(), "{:?}", world.verify());
    let copy = World::restore(SOME.clone(), DATA.1, &world.snapshot()).unwrap();
    assert_eq!(copy.fingerprint(), world.fingerprint());
}

#[test]
fn a_war_costs_lives_and_the_accounts_close() {
    let mut world = alone(&SOME, 3);
    live(&mut world, 40);
    let (one, other) = (code(&world, "SD"), code(&world, "SS"));
    let before = world.state().population.of_towns(world.geography().municipalities_of(other));
    let number = world.with_affairs(|affairs, governments, scene| {
        let number = affairs.open_dispute(scene, 1, [one, other], None, 900, &[Because::Of(Topic::Government)]);
        let briefs = affairs.briefs(&scene.view(), governments);
        let at = affairs.disputes.iter().position(|dispute| dispute.number == number).unwrap();
        affairs.begin_conflict(scene, &briefs, at, kind::WAR, [Some(one), Some(other)])
    });
    assert!(world.state().affairs.ties.is(one, other, flag::WAR));
    let first = world.state().affairs.conflict(number).unwrap().clone();
    assert_eq!(first.place, other);
    assert!(!first.fronts.is_empty() && first.fronts[0].orders[0] == ADVANCE);
    live(&mut world, 400);
    let war = world.state().affairs.conflict(number).unwrap();
    assert!(war.dead[0] > 0 && war.dead[1] > 0, "{:?}", war.dead);
    assert!(war.refugees > 0 && war.ruined > 0 && war.cost[0] > 0);
    let births = world.state().population.changes(other);
    let now = world.state().population.of_towns(world.geography().municipalities_of(other));
    assert!(now < before + births.0, "nobody died and nobody left");
    assert!(world.verify().is_empty(), "{:?}", world.verify());
    // Every war ends some day, and says how.
    live(&mut world, 365 * 7);
    let war = world.state().affairs.conflict(number).unwrap();
    assert_eq!(war.phase, phase::ENDED);
    assert!(war.outcome > 0 && war.ended.is_some());
    // They may be fighting about something else by now. The flag says so, and nothing more than that.
    let again = world.state().affairs.conflicts_of(one).any(|conflict| conflict.side_of(other).is_some());
    assert_eq!(world.state().affairs.ties.is(one, other, flag::WAR), again);
}

#[test]
fn who_takes_the_power_by_force_calls_the_votes_off() {
    let mut world = alone(&FEW, 2);
    live(&mut world, 10);
    let home = code(&world, "PY");
    world.with_affairs(|affairs, governments, scene| {
        affairs.change_regime(scene, governments, home, regime::JUNTA, sp_core::EventId(1));
        affairs.postures[home.index()].until = Some(scene.day.plus_days(1_200));
    });
    let votes = |kinds: &[EventKind]| kinds.iter().filter(|&&kind| kind == EventKind::ElectionHeld).count();
    let mut in_paraguay = 0;
    for _ in 0..1_190 {
        world.advance();
        in_paraguay += world
            .log()
            .iter()
            .filter(|(_, event)| event.kind == EventKind::ElectionHeld && event.place == sp_core::Place::Country(home))
            .count();
        world.forget_events();
    }
    assert_eq!(in_paraguay, 0, "they voted under a junta");
    let after = live(&mut world, 365 * 6);
    assert_eq!(world.state().affairs.postures[home.index()].regime, regime::VOTES);
    assert!(votes(&after) > 0);
    assert!(world.state().affairs.changes.iter().filter(|change| change.kind == 0).count() >= 2);
}

/// NF-11: another country, with a parliament that chooses who governs, needs only its data.
#[test]
fn a_second_country_needs_no_code() {
    for (town, home, other) in [("Berlin", "DE", "FR"), ("Lyon", "FR", "BR")] {
        let mut world = played(&FEW, town, "head");
        live(&mut world, 5);
        let (home, other) = (code(&world, home), code(&world, other));
        assert_eq!(world.state().affairs.desk.as_ref().map(|desk| desk.country), Some(home));
        world.with_affairs(|affairs, _, _| affairs.ties.change(home, other, 300));
        world.deal(&Move::Call { country: other.0 }).unwrap();
        world.deal(&Move::Visit { country: other.0, topic: 1, host: false }).unwrap();
        world.deal(&Move::Door { which: 1, value: 70 }).unwrap();
        world.deal(&Move::Plant { source: 2, power: 900 }).unwrap();
        let kinds = live(&mut world, 60);
        assert!(kinds.contains(&EventKind::VisitMade));
        let forces = &world.state().affairs.postures[home.index()].forces;
        assert!(forces.all() > 50_000 && !forces.bases.is_empty());
        assert!(world.verify().is_empty());
    }
}

#[test]
fn a_president_signs_presses_and_pays() {
    let mut world = played(&FEW, "Campos dos Goytacazes", "head");
    live(&mut world, 3);
    let (home, other, far) = (code(&world, "BR"), code(&world, "PY"), code(&world, "FR"));
    assert_eq!(world.deal(&Move::Call { country: home.0 }), Err(Refusal::Gone));
    world.with_affairs(|affairs, _, _| affairs.ties.change(home, other, 400));

    // A table with what both would give, and what nobody gives.
    world.deal(&Move::Table { country: other.0, kind: 1 }).unwrap();
    let table = world.state().affairs.desk.as_ref().unwrap().tables[0].clone();
    assert!(
        table.clauses.iter().any(|((_, giver), _)| *giver == 0)
            && table.clauses.iter().any(|((_, giver), _)| *giver == 1)
    );
    assert_eq!(world.deal(&Move::Clause { table: table.number, clause: 99, giver: 0, on: true }), Err(Refusal::Gone));
    for _ in 0..3 {
        let _ = world.deal(&Move::Offer { table: table.number });
    }
    let affairs = &world.state().affairs;
    let tables = &affairs.desk.as_ref().unwrap().tables;
    assert!(tables[0].state != 0 || tables[0].round > 1);
    assert_eq!(affairs.between(home, other).count(), usize::from(tables[0].state == 1));

    // Sanctions cost trust and trade, and are seen by both.
    let trust = world.state().affairs.ties.trust(home, far);
    world.deal(&Move::Sanction { country: far.0, embargo: false }).unwrap();
    assert_eq!(world.deal(&Move::Sanction { country: far.0, embargo: false }), Err(Refusal::Already));
    assert!(world.state().affairs.ties.trust(home, far) < trust);

    // Money given leaves one treasury and enters another.
    world.deal(&Move::Aid { country: other.0, size: 1 }).unwrap();
    live(&mut world, 40);
    assert!(world.verify().is_empty(), "{:?}", world.verify());
    let terms = world.state().economy.trade.terms[home.index() * world.geography().countries.len() + far.index()];
    assert!(terms < 100, "{terms}");

    world.deal(&Move::Service { level: 0 }).unwrap();
    world.deal(&Move::Energy { which: 1, value: 300 }).unwrap();
    assert_eq!(world.deal(&Move::Energy { which: 1, value: 3_000 }), Err(Refusal::OutOfLimits));
    // The same orders on the same days give the same world.
    let orders = world.state().orders.clone();
    let mut again = played(&FEW, "Campos dos Goytacazes", "head");
    live(&mut again, 3);
    again.with_affairs(|affairs, _, _| affairs.ties.change(home, other, 400));
    while again.today() < world.today() {
        again.repeat(&orders);
        again.advance();
    }
    again.repeat(&orders);
    assert_eq!(again.state().orders, orders);
    assert_eq!(again.state().affairs, world.state().affairs);
}

#[test]
fn who_does_not_govern_a_country_has_no_embassies() {
    let mut world = played(&FEW, "Campos dos Goytacazes", "mayor");
    live(&mut world, 2);
    let other = code(&world, "PY");
    assert_eq!(world.deal(&Move::Break { country: other.0 }), Err(Refusal::NotYourPower));
    assert!(world.state().affairs.desk.is_none());
}
