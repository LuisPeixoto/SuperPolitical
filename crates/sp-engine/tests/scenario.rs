//! Worlds that somebody prepared, and worlds of other days (MOD-05, MOD-06).

use std::sync::{Arc, LazyLock};

use sp_core::codec::Fingerprint;
use sp_core::{Seed, Topic};
use sp_engine::World;
use sp_engine::scenario::Scenario;
use sp_engine::statistics::Series;
use sp_geo::past::past_years;
use sp_geo::{Field, Geography, package};

static ALL: LazyLock<(Arc<Geography>, Fingerprint)> = LazyLock::new(|| {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    (Arc::new(geography), print)
});

fn live(world: &mut World, days: i32) {
    for _ in 0..days {
        world.advance();
        world.forget_events();
    }
}

#[test]
fn the_world_of_each_past_year_lives() {
    let today = ALL.0.total(0..ALL.0.municipalities.names.len(), Field::Population);
    let mut before = 0;
    for year in past_years() {
        let then = Arc::new(ALL.0.as_of(year));
        assert_eq!(then.check(), Ok(()), "{}", year.id);
        let people = then.total(0..then.municipalities.names.len(), Field::Population);
        assert!(people > before && people < today, "{}: {people} people", year.id);
        before = people;
        let mut world = World::new(then.clone(), ALL.1, Seed::new(5), year.start.parse().unwrap(), None);
        world.begin_in_the_past(year);
        assert_eq!(world.verify(), Vec::<String>::new(), "{}", year.id);
        let brazil = then.country_by_code("BR").unwrap();
        let idle = world.state().economy.nations[brazil.index()].idle();
        live(&mut world, 365 * 3 + 40);
        assert_eq!(world.verify(), Vec::<String>::new(), "{} three years later", year.id);
        let nation = &world.state().economy.nations[brazil.index()];
        let grew = world.state().statistics.ago(Series::Product, brazil, 0) * 100
            / world.state().statistics.ago(Series::Product, brazil, 36).max(1);
        println!(
            "{}: {} million people, idle {} then {}, product {grew}%, inflation {}, approval {}, conflicts {}",
            year.id,
            people / 1_000_000,
            idle / 1000,
            nation.idle() / 1000,
            nation.inflation() / 1000,
            world.state().society.climates[brazil.index()].approval / 1000,
            world.state().affairs.conflicts.len(),
        );
        assert!((75..160).contains(&grew), "{}: {grew}%", year.id);
        let copy = World::restore(then, ALL.1, &world.snapshot()).unwrap();
        assert_eq!(copy.fingerprint(), world.fingerprint());
    }
}

const UNION: &str = r#"{
  "format": 1, "name": "South America united", "story": "Eleven countries, one market.", "author": "Marina", "seed": "UNION",
  "start": "2040-01-01", "base": "today",
  "changes": [
    { "change": "bloc", "country": "CL", "bloc": 4, "joins": true },
    { "change": "regime", "country": "UY", "regime": 1 },
    { "change": "border", "region": "BR/Acre", "country": "BO" },
    { "change": "trust", "one": "AR", "other": "BR", "value": 950 },
    { "change": "head", "country": "BR", "given": "Nair", "family": "Couto", "female": true, "age": 61 },
    { "change": "party", "country": "BR", "at": 0, "liked": 410 },
    { "change": "price", "product": 1, "percent": 150 }
  ],
  "goals": [
    { "kind": "bloc", "country": "CL", "bloc": 4, "years": 1, "main": true },
    { "kind": "inflation", "country": "BR", "value": 3000, "below": true, "years": 0 },
    { "kind": "peace", "country": "PY", "years": 90 }
  ]
}"#;

#[test]
fn a_scenario_changes_the_world_and_its_goals_are_followed() {
    let scenario = Scenario::read(UNION).unwrap();
    assert_eq!(scenario.problems(&ALL.0), Vec::new());
    let mut world = World::new(ALL.0.clone(), ALL.1, Seed::new(8), scenario.start().unwrap(), None);
    assert_eq!(world.begin_scenario(&scenario), Vec::new());
    let geography = world.geography();
    let id = |code: &str| geography.country_by_code(code).unwrap();
    let state = world.state();
    let head = state.offices.holder(geography, sp_core::Place::Country(id("BR"))).unwrap().0;
    assert_eq!(state.people.name(geography, head), "Nair Couto");
    assert_eq!(state.governments.nations[id("BR").index()].parliament.parties[0].liked, 410_000);
    assert!(state.affairs.bloc(4).unwrap().members.contains(&id("CL")));
    assert_eq!(state.affairs.ties.trust(id("AR"), id("BR")), 950);
    let acre = geography.regions_of(id("BR")).find(|&at| geography.regions[at].name == "Acre").unwrap();
    assert_eq!(state.affairs.control(acre).unwrap().by, Some(id("BO")));
    assert!(state.free.is_none() && state.orders.is_empty(), "who prepares a world does not play in it");
    assert_eq!(world.verify(), Vec::<String>::new());

    live(&mut world, 365 + 70);
    let aims = &world.state().quest.as_ref().unwrap().aims;
    assert!(aims[0].done.is_some() && aims[1].done.is_some() && aims[2].done.is_none(), "{aims:?}");
    let copy = World::restore(ALL.0.clone(), ALL.1, &world.snapshot()).unwrap();
    assert_eq!(copy.state().quest, world.state().quest);
    assert_ne!(world.state().memory.of(None, Topic::Nature), sp_core::EventId(u64::MAX));
}

#[test]
fn a_scenario_of_a_stranger_can_only_say_what_it_changes() {
    let small = |changes: &str, goals: &str| {
        format!(
            r#"{{"format":1,"name":"x","seed":"y","start":"2030-01-01","base":"today","changes":[{changes}],"goals":[{goals}]}}"#
        )
    };
    // What is not a scenario is refused before anything is touched.
    for text in [
        String::new(),
        "{}".into(),
        small(r#"{"change":"run","command":"rm"}"#, ""),
        small(r#"{"change":"price","product":1,"percent":100,"file":"/etc/passwd"}"#, ""),
        small("", "").replace("\"format\":1", "\"format\":2"),
        small("", "").replace("\"x\"", &format!("\"{}\"", "x".repeat(61))),
        small(&vec![r#"{"change":"price","product":1,"percent":100}"#; 401].join(","), ""),
        "[".repeat(100_000),
        " ".repeat(300 * 1024),
    ] {
        assert!(Scenario::read(&text).is_err(), "{}", &text[..text.len().min(80)]);
    }
    // What points to nothing, or asks for too much, is said one by one, and the rest of the world is as it was.
    let wrong = Scenario::read(&small(
        r#"{"change":"border","region":"BR/Atlantis","country":"BO"},{"change":"product","country":"BR","percent":100000},
           {"change":"head","country":"BR","given":"","family":"x","female":true,"age":40},{"change":"war","one":"XX","other":"BR"},
           {"change":"law","country":"BR","law":9999,"values":[1]},{"change":"party","country":"BR","at":250,"liked":10}"#,
        r#"{"kind":"idle","value":1,"years":1},{"kind":"bloc","country":"BR","bloc":77,"years":1}"#,
    ))
    .unwrap();
    let mut world = World::new(ALL.0.clone(), ALL.1, Seed::new(8), wrong.start().unwrap(), None);
    let problems = world.begin_scenario(&wrong);
    let mut found: Vec<_> = problems.iter().map(|one| (one.change, one.goal, one.what)).collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [
            (None, Some(0), "goal"),
            (None, Some(1), "goal"),
            (Some(0), None, "region"),
            (Some(1), None, "limits"),
            (Some(2), None, "person"),
            (Some(3), None, "country"),
            (Some(4), None, "refused"),
            (Some(5), None, "refused"),
        ]
    );
    assert_eq!(world.verify(), Vec::<String>::new());
}
