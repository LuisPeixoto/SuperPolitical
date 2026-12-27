//! How long the screens wait. It is alone in this file because Cargo runs one file at a time: beside the other tests, each with a world that
//! uses every core, it would measure the queue and not the game.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sp_session::{Answer, Session};

fn ask(session: &Arc<Session>, name: &str, arguments: Value) -> Value {
    match session.ask(name, arguments) {
        Ok(Answer::Json(value)) => value,
        Ok(Answer::Numbers(_)) => panic!("{name} answered numbers"),
        Err(why) => panic!("{name}: {why}"),
    }
}

/// NF-02 and NF-03: the screens are answered while the world lives as fast as it can.
#[test]
fn a_panel_opens_in_less_than_150_ms_while_the_years_pass() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    let start = "2026-01-01".parse::<sp_core::Date>().unwrap().days();
    ask(&game, "create", json!({ "seed": "test", "start": start, "player": null }));
    let found = ask(&game, "search", json!({ "text": "campos dos goytacazes", "limit": 1 }));
    let campos = found["towns"]["rows"][0]["id"].as_u64().unwrap();
    ask(&game, "clock", json!({ "speed": 1000 }));
    // A shared computer stops for a moment when somebody else needs it. A slow game is slow every time.
    let (slowest, slowest_events) = (0..3)
        .map(|_| waits(&game, campos))
        .find(|(panel, events)| *panel < PANEL && *events < EVENTS)
        .unwrap_or_else(|| waits(&game, campos));
    assert!(
        ask(&game, "pulse", json!({}))["day"].as_i64().unwrap() > i64::from(start + 31),
        "the days passed meanwhile"
    );
    println!("slowest panel: {slowest:?}, slowest events: {slowest_events:?}");
    assert!(slowest < PANEL, "the slowest panel took {slowest:?}");
    assert!(slowest_events < EVENTS, "the slowest events took {slowest_events:?}");
}

const PANEL: Duration = Duration::from_millis(150);
const EVENTS: Duration = Duration::from_secs(1);

/// The longest that a panel and the latest events took, in sixty of each.
fn waits(game: &Arc<Session>, campos: u64) -> (Duration, Duration) {
    let (mut slowest, mut slowest_events) = (Duration::ZERO, Duration::ZERO);
    for round in 0..60 {
        let begin = Instant::now();
        ask(game, "place", json!({ "kind": "town", "id": campos + round }));
        slowest = slowest.max(begin.elapsed());
        // The events are read beside the saves, which come one after another at this speed. A slow disk still counts.
        let begin = Instant::now();
        ask(game, "events", json!({ "limit": 5 }));
        slowest_events = slowest_events.max(begin.elapsed());
        std::thread::sleep(Duration::from_millis(20));
    }
    (slowest, slowest_events)
}

/// A colour for each of a hundred thousand towns. What is of a whole country is worked out once, and not once for each of its towns.
#[test]
fn a_layer_of_every_town_is_drawn_soon() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    let start = "2026-01-01".parse::<sp_core::Date>().unwrap().days();
    ask(&game, "create", json!({ "seed": "test", "start": start, "player": null }));
    for layer in ["poverty", "safety", "areas"] {
        let begin = Instant::now();
        let answer =
            game.ask("layer", json!({ "layer": layer, "level": "town", "about": null, "past": false })).unwrap();
        let took = begin.elapsed();
        assert!(matches!(answer, Answer::Numbers(_)));
        println!("{layer}: {took:?}");
        assert!(took < Duration::from_secs(2), "{layer} took {took:?}");
    }
}
