//! Games on disk, whole and damaged.

use std::fs;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use sp_core::codec::Fingerprint;
use sp_core::{Date, EventId, EventKind, Place, Seed};
use sp_engine::World;
use sp_geo::{Geography, package};
use sp_save::{Game, Rules, SaveError};

const RULES: Rules<'static> = Rules { countries: Some("PT,UY"), forward: false };

static DATA: LazyLock<(Arc<Geography>, Fingerprint)> = LazyLock::new(|| {
    let bytes = fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, fingerprint) = package::read(&bytes).unwrap();
    (Arc::new(geography.keep(&["PT", "UY"])), fingerprint)
});

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

fn create(path: &Path) -> (Game, World) {
    let mut world = World::new(DATA.0.clone(), DATA.1, Seed::new(1), date("2026-01-01"), None);
    let game = Game::create(path, &mut world, DATA.0.clone(), DATA.1, RULES, "about").unwrap();
    (game, world)
}

fn open(path: &Path) -> Result<(Game, World), SaveError> {
    Game::open(path, |countries| {
        assert_eq!(countries, Some("PT,UY"));
        (DATA.0.clone(), DATA.1)
    })
}

/// Lives until a day, saving on the first of each month.
fn live(game: &mut Game, world: &mut World, until: Date) {
    while world.today() < until {
        world.advance();
        if world.today().is_due(sp_core::Cadence::Monthly) {
            game.write(&world.take_unsaved(), "about").unwrap();
        }
    }
}

#[test]
fn a_game_goes_on_from_where_it_was_saved() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.world");
    let (mut game, mut world) = create(&path);
    live(&mut game, &mut world, date("2028-03-01"));
    drop(game);
    let (mut game, mut again) = open(&path).unwrap();
    assert_eq!((again.today(), again.fingerprint()), (world.today(), world.fingerprint()));
    live(&mut game, &mut again, date("2029-01-01"));
    while world.today() < again.today() {
        world.advance();
    }
    assert_eq!(world.fingerprint(), again.fingerprint());
    assert_eq!(game.verify().unwrap(), Vec::<String>::new());
}

#[test]
fn any_day_can_be_seen_again_and_few_copies_are_kept() {
    let folder = tempfile::tempdir().unwrap();
    let (mut game, mut world) = create(&folder.path().join("a.world"));
    live(&mut game, &mut world, date("2027-05-17"));
    let expected = world.fingerprint();
    live(&mut game, &mut world, date("2032-04-01"));
    assert_eq!(game.at(date("2027-05-17")).unwrap().fingerprint(), expected);
    let copies: Vec<String> = game.copies().unwrap().iter().map(Date::to_string).collect();
    assert_eq!(copies, ["2026-01-01", "2028-01-01", "2031-01-01", "2032-03-01", "2032-04-01"]);
    for never in ["2025-12-31", "2032-04-02"] {
        assert!(matches!(game.at(date(never)), Err(SaveError::NotLivedYet(_))));
    }
}

#[test]
fn the_record_answers_who_where_and_why() {
    let folder = tempfile::tempdir().unwrap();
    let (mut game, mut world) = create(&folder.path().join("a.world"));
    live(&mut game, &mut world, date("2030-04-01"));
    let uruguay = Place::Country(world.geography().country_by_code("UY").unwrap());
    let (head, ..) = world.state().offices.holder(world.geography(), uruguay).unwrap();
    let events = game.events_of(head, 10).unwrap();
    let took = events.iter().find(|(_, event)| event.kind == EventKind::TookOffice).unwrap();
    assert_eq!((took.1.day, took.1.place), (date("2030-03-01"), uruguay));
    let cause = game.event(took.1.causes[0]).unwrap().unwrap();
    assert_eq!((cause.kind, cause.day), (EventKind::ElectionHeld, date("2029-10-28")));
    assert!(game.events_at(uruguay, 100).unwrap().iter().any(|(id, _)| *id == took.1.causes[0]));
}

#[test]
fn a_damaged_copy_costs_one_month_and_not_the_game() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.world");
    let (mut game, mut world) = create(&path);
    live(&mut game, &mut world, date("2026-06-01"));
    drop(game);
    let disk = rusqlite::Connection::open(&path).unwrap();
    disk.execute("UPDATE copies SET state = zeroblob(length(state)) WHERE day = (SELECT max(day) FROM copies)", [])
        .unwrap();
    drop(disk);
    let (mut game, mut again) = open(&path).unwrap();
    assert_eq!(again.today(), date("2026-05-01"));
    live(&mut game, &mut again, date("2026-06-01"));
    assert_eq!(again.fingerprint(), world.fingerprint());
    assert_eq!(game.verify().unwrap(), Vec::<String>::new());
}

#[test]
fn what_is_not_a_game_is_refused_with_a_reason() {
    let folder = tempfile::tempdir().unwrap();
    let text = folder.path().join("text.world");
    fs::write(&text, "this is a letter to my grandmother, long enough to be taken for something else").unwrap();
    assert!(matches!(open(&text), Err(SaveError::NotAGame)));
    let other = folder.path().join("other.world");
    rusqlite::Connection::open(&other).unwrap().execute_batch("CREATE TABLE a (b)").unwrap();
    assert!(matches!(open(&other), Err(SaveError::NotAGame)));

    let path = folder.path().join("a.world");
    let (game, _) = create(&path);
    assert!(matches!(open(&path), Err(SaveError::InUse)));
    assert!(matches!(Game::delete(&path), Err(SaveError::InUse)) && path.exists());
    assert!(matches!(Game::delete(&other), Err(SaveError::NotAGame)) && other.exists());
    drop(game);
    assert!(matches!(
        Game::create(
            &path,
            &mut World::new(DATA.0.clone(), DATA.1, Seed::new(1), date("2026-01-01"), None),
            DATA.0.clone(),
            DATA.1,
            RULES,
            "",
        ),
        Err(SaveError::AlreadyExists)
    ));
    rusqlite::Connection::open(&path).unwrap().pragma_update(None, "user_version", 9).unwrap();
    assert!(matches!(open(&path), Err(SaveError::OtherFormat(9))));
}

#[test]
fn the_record_is_read_while_a_save_waits_for_the_disk() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.world");
    let (mut game, mut world) = create(&path);
    let record = game.reader().unwrap();
    let before = record.count_events().unwrap();
    // Somebody holds the pen, as a save does until the disk answers.
    let mut pen = rusqlite::Connection::open(&path).unwrap();
    let slow = pen.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).unwrap();
    slow.execute("DELETE FROM events", []).unwrap();
    assert_eq!(record.count_events().unwrap(), before);
    slow.rollback().unwrap();
    drop(pen);

    live(&mut game, &mut world, date("2027-03-01"));
    assert!(game.count_events().unwrap() > before, "something happened in a year");
    assert_eq!(record.count_events().unwrap(), game.count_events().unwrap(), "what was saved is seen at once");
    drop((record, game));
    let left: Vec<_> = fs::read_dir(folder.path()).unwrap().map(|file| file.unwrap().file_name()).collect();
    assert_eq!(left, ["a.world"], "a closed game is one file");
    Game::delete(&path).unwrap();
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn another_game_can_start_from_a_past_day_and_the_first_stays() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.world");
    let (mut game, mut world) = create(&path);
    live(&mut game, &mut world, date("2028-01-01"));
    let other = folder.path().join("b.world");
    game.branch(&other, date("2027-03-10"), "again").unwrap();
    let glance = Game::glance(&other).unwrap();
    assert_eq!((glance.day, glance.about.as_str(), glance.seed), (date("2027-03-10"), "again", Seed::new(1)));
    let (mut second, mut again) = open(&other).unwrap();
    live(&mut second, &mut again, date("2028-01-01"));
    assert_eq!(again.fingerprint(), world.fingerprint());
    assert_eq!(second.verify().unwrap(), Vec::<String>::new());
    assert_eq!(game.verify().unwrap(), Vec::<String>::new());
    let latest = second.events_of_countries(EventId(u64::MAX >> 1), 3).unwrap();
    assert!(latest.len() == 3 && latest.windows(2).all(|pair| pair[0].0 > pair[1].0));
}

/// A real game of version 0.3.0, two years old, written by that version.
#[test]
fn a_game_of_the_version_before_opens_and_goes_on() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.world");
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/game-0.3.0.world"), &path).unwrap();
    let glance = Game::glance(&path).unwrap();
    assert!(glance.old && glance.day == date("2028-01-01"));

    let (mut game, mut world) = open(&path).unwrap();
    assert_eq!((world.today(), world.start()), (date("2028-01-01"), date("2026-01-01")));
    assert_eq!(world.verify(), Vec::<String>::new());
    assert!(game.count_events().unwrap() >= 23, "what happened is still in the record");
    let portugal = world.geography().country_by_code("PT").unwrap();
    assert!(world.state().economy.nations[portugal.index()].months[0] > 0, "it has an economy now");
    live(&mut game, &mut world, date("2029-01-01"));
    assert_eq!(game.verify().unwrap(), Vec::<String>::new());
    drop(game);
    let (game, again) = open(&path).unwrap();
    assert_eq!(again.fingerprint(), world.fingerprint());
    assert!(matches!(game.at(date("2027-01-01")), Err(SaveError::NotLivedYet(_))), "other rules made those days");
    drop(game);
    assert!(!Game::glance(&path).unwrap().old);

    // Going back is possible: the old file is beside the new one, as it was.
    let kept = folder.path().join("old.world-0.3.0");
    let before = rusqlite::Connection::open(&kept).unwrap();
    assert_eq!(before.pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0)).unwrap(), 2);
}

/// A mayor of version 1.0.0, three months in office. Nothing of their life is lost, and their days begin to be told.
#[test]
fn a_game_of_version_1_0_opens_and_gets_days_to_live() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.world");
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/game-1.0.0.world"), &path).unwrap();
    assert!(Game::glance(&path).unwrap().old);
    let (mut game, mut world) = open(&path).unwrap();
    assert_eq!(world.today(), date("2026-04-01"));
    assert_eq!(world.verify(), Vec::<String>::new());
    let office = |world: &World| world.state().governments.me.as_ref().map(|me| me.office.clone());
    assert_eq!(office(&world).as_deref(), Some("mayor"));
    assert!(world.state().story.is_none());
    world.advance();
    assert!(world.state().story.is_some(), "the story of who was already playing begins on the next day");
    live(&mut game, &mut world, date("2026-06-01"));
    assert_eq!(game.verify().unwrap(), Vec::<String>::new());
    drop(game);
    let (_, again) = open(&path).unwrap();
    assert_eq!(again.fingerprint(), world.fingerprint());
    assert!(!Game::glance(&path).unwrap().old && folder.path().join("old.world-1.0.0").exists());
}
