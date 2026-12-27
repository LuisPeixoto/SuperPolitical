//! A few real countries, for years, from outside.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use sp_core::codec::Fingerprint;
use sp_core::{EventId, EventKind, MunicipalityId, PersonId, Place, Seed};
use sp_engine::{Series, World, WorldError};
use sp_geo::{Geography, package};
use sp_people::{NewPlayer, Sex, traits};

static DATA: LazyLock<(Arc<Geography>, Fingerprint)> = LazyLock::new(|| {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, fingerprint) = package::read(&bytes).unwrap();
    // A big one, one with elections every two years, a monarchy, one with a week of 921 people and one where nobody lives.
    (Arc::new(geography.keep(&["AQ", "AR", "PT", "SA", "UY", "VA"])), fingerprint)
});

fn world(seed: u64) -> World {
    World::new(DATA.0.clone(), DATA.1, Seed::new(seed), "2026-01-01".parse().unwrap(), None)
}

/// Somebody born in Portugal, 38 years old.
fn player(mortal: bool) -> NewPlayer {
    let geography = &DATA.0;
    let home = MunicipalityId::from_index(geography.municipalities_of(geography.country_by_code("PT").unwrap()).start);
    let culture = &geography.cultures[0];
    let traits = traits::of(Seed::new(1), PersonId(0), Sex::Female, culture);
    let birth = "1987-05-04".parse().unwrap();
    NewPlayer {
        given: " Marina ".into(),
        family: "Couto".into(),
        sex: Sex::Female,
        birth,
        home,
        traits,
        mortal,
        office: None,
    }
}

fn run(world: &mut World, days: u32) {
    (0..days).for_each(|_| world.advance());
}

#[test]
fn six_years_close_every_total_and_every_event_has_a_cause() {
    let mut world = world(1);
    run(&mut world, 6 * 365);
    assert_eq!(world.verify(), Vec::<String>::new());
    let events: Vec<_> = world.log().iter().collect();
    assert!(
        events
            .iter()
            .all(|(id, event)| event.kind == EventKind::WorldBegan || event.causes.iter().all(|cause| cause < id))
    );
    let mut kinds: BTreeMap<u16, usize> = BTreeMap::new();
    events.iter().for_each(|(_, event)| *kinds.entry(event.kind as u16).or_default() += 1);
    assert!((1..=6).all(|kind| kinds.contains_key(&kind)), "people vote, govern and die: {kinds:?}");
    let economy = [EventKind::RateDecided, EventKind::BudgetApproved, EventKind::RatingChanged];
    assert!(economy.iter().all(|&kind| kinds.contains_key(&(kind as u16))), "governments and banks decide: {kinds:?}");
}

#[test]
fn each_country_votes_on_its_own_day() {
    let mut world = world(2);
    run(&mut world, 3 * 365);
    let geography = world.geography();
    let days = |code: &str| -> Vec<String> {
        let place = Place::Country(geography.country_by_code(code).unwrap());
        world
            .log()
            .iter()
            .filter(|(_, e)| e.kind == EventKind::ElectionHeld && e.place == place)
            .map(|(_, e)| e.day.to_string())
            .collect()
    };
    assert_eq!(
        days("AR"),
        ["2027-10-24"; 4],
        "head, parliament, provinces and municipalities on the fourth Sunday of October"
    );
    assert_eq!(days("SA"), Vec::<String>::new());
    assert_eq!(days("AQ"), Vec::<String>::new(), "nobody lives there");
}

#[test]
fn whoever_governs_can_be_explained_back_to_the_first_day() {
    let mut world = world(3);
    run(&mut world, 5 * 365);
    let argentina = world.geography().country_by_code("AR").unwrap();
    let (head, since, _) = world.state().offices.holder(world.geography(), Place::Country(argentina)).unwrap();
    assert!(since >= "2027-12-10".parse().unwrap() && world.state().people.is_alive(head));
    let events: Vec<_> = world.log().iter().map(|(_, event)| event).collect();
    let mut at = events.iter().rposition(|e| e.kind == EventKind::TookOffice && e.people == [head]).unwrap();
    let mut chain = vec![events[at].kind];
    while let Some(cause) = events[at].causes.first() {
        at = cause.0 as usize;
        chain.push(events[at].kind);
    }
    assert_eq!(chain.last(), Some(&EventKind::WorldBegan), "{chain:?}");
}

#[test]
fn the_result_does_not_depend_on_threads_and_depends_on_the_seed() {
    let with = |threads, seed| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let mut world = world(seed);
            run(&mut world, 800);
            world.fingerprint()
        })
    };
    let one = with(1, 9);
    assert_eq!(one, with(2, 9));
    assert_eq!(one, with(16, 9));
    assert_ne!(one, with(2, 10));
}

#[test]
fn a_copy_goes_on_exactly_as_the_original() {
    let mut original = world(4);
    run(&mut original, 500);
    let mut copy = World::restore(DATA.0.clone(), DATA.1, &original.snapshot()).unwrap();
    assert_eq!(copy.fingerprint(), original.fingerprint());
    run(&mut original, 500);
    run(&mut copy, 500);
    assert_eq!(copy.fingerprint(), original.fingerprint());
    assert!(copy.log().next() > EventId(0) && copy.log().next() == original.log().next());
}

#[test]
fn a_bad_copy_is_refused_and_never_crashes() {
    let good = world(5).snapshot();
    let open = |bytes: &[u8]| World::restore(DATA.0.clone(), DATA.1, bytes).map(|_| ());
    assert_eq!(World::restore(DATA.0.clone(), Fingerprint([0; 32]), &good).map(|_| ()), Err(WorldError::OtherPackage));
    for part in 0..64 {
        assert!(open(&good[..good.len() * part / 64]).is_err());
    }
    // One byte changed in many places: it is refused, or it opens and lives a year without stopping the program.
    let mut accepted = 0;
    for part in 0..400 {
        let mut bad = good.clone();
        let at = good.len() * part / 400;
        bad[at] ^= 0xff;
        if let Ok(mut world) = World::restore(DATA.0.clone(), DATA.1, &bad) {
            accepted += 1;
            if part % 10 == 0 {
                run(&mut world, 365);
            }
        }
    }
    assert!((1..400).contains(&accepted), "{accepted} of 400 changed copies opened");
    let whole =
        sp_geo::package::read(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap())
            .unwrap()
            .0;
    assert_eq!(
        World::restore(Arc::new(whole), DATA.1, &good).map(|_| ()),
        Err(WorldError::Inconsistent("its population"))
    );
}

#[test]
fn the_player_lives_in_the_same_world_as_everyone() {
    let day = "2026-01-01".parse().unwrap();
    assert_eq!(player(true).fault(&DATA.0, day), None);
    assert!(NewPlayer { given: "  ".into(), ..player(true) }.fault(&DATA.0, day).is_some());
    assert!(NewPlayer { birth: "2015-01-01".parse().unwrap(), ..player(true) }.fault(&DATA.0, day).is_some());
    let begin = |mortal| World::new(DATA.0.clone(), DATA.1, Seed::new(1), day, Some(player(mortal)));
    let mut world = begin(false);
    let me = world.state().people.player().unwrap().person;
    assert_eq!(world.state().people.name(world.geography(), me), "Marina Couto");
    run(&mut world, 90 * 365);
    assert!(world.state().people.is_alive(me), "she chose not to die");
    let mut world = begin(true);
    run(&mut world, 90 * 365);
    assert!(!world.state().people.is_alive(me), "nobody lives 128 years");
    let copy = World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).unwrap();
    assert_eq!(copy.state().people.player(), world.state().people.player());
}

#[test]
fn each_month_is_written_down() {
    let mut world = world(6);
    run(&mut world, 365);
    let (statistics, geography) = (&world.state().statistics, world.geography());
    assert_eq!(statistics.months().len(), 13);
    let portugal = geography.country_by_code("PT").unwrap();
    let people = statistics.of(Series::People, Some(portugal));
    let of = |series| statistics.of(series, Some(portugal));
    let (births, deaths) = (of(Series::Births), of(Series::Deaths));
    let (arrived, left) = (of(Series::Arrived), of(Series::Left));
    assert!(
        (0..13).all(|month| people[0] + births[month] + arrived[month] == people[month] + deaths[month] + left[month])
    );
    assert_eq!(
        *statistics.of(Series::People, None).last().unwrap(),
        geography.country_ids().map(|id| *statistics.of(Series::People, Some(id)).last().unwrap()).sum::<i64>()
    );
}

#[test]
fn a_month_of_a_country_is_made_of_what_everybody_did() {
    let mut world = world(7);
    run(&mut world, 3 * 365);
    let geography = world.geography();
    let economy = &world.state().economy;
    for id in geography.country_ids().filter(|id| economy.nations[id.index()].active) {
        let nation = &economy.nations[id.index()];
        let name = &geography.country(id).name;
        assert!(nation.is_right(), "{name}");
        // The jobs of the economy are people of the municipalities.
        let at_work = world.state().population.at_work(geography.municipalities_of(id)) as i64;
        assert!(
            at_work.abs_diff(nation.employed) < 5_000 + nation.employed as u64 / 50,
            "{name}: {at_work} at work, {} jobs",
            nation.employed
        );
        let towns: i64 = economy.outputs_of(geography, world.links(), id).iter().flatten().sum();
        assert_eq!(towns, nation.months[0], "{name}: its towns make what it makes");
        let place = world.social(id, geography.municipalities_of(id));
        assert!(
            (40_000..95_000).contains(&place.life) && place.poverty < 950_000 && place.literacy <= 999_000,
            "{name}: {place:?}"
        );
    }
}
