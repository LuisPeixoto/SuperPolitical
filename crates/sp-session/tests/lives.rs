//! A life with a family, a job, an end and somebody who goes on; and a free world. Alone in this file, as the other tests with a whole world.

use std::sync::Arc;

use serde_json::{Value, json};
use sp_session::{Answer, Session};

const BRAZIL: u32 = 30;

fn ask(session: &Arc<Session>, name: &str, arguments: Value) -> Value {
    match session.ask(name, arguments) {
        Ok(Answer::Json(value)) => value,
        Ok(Answer::Numbers(_)) => panic!("{name} answered numbers"),
        Err(why) => panic!("{name}: {why}"),
    }
}

fn day(text: &str) -> i32 {
    text.parse::<sp_core::Date>().unwrap().days()
}

fn live(game: &Arc<Session>, step: &str) {
    ask(game, "clock", json!({ "advance": step }));
    while ask(game, "pulse", json!({}))["advancing"] == json!(true) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn a_life_ends_and_another_goes_on() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    let invented = ask(&game, "invent", json!({ "country": BRAZIL, "number": 7, "female": true }));
    let player = json!({ "given": "Marina", "family": "Couto", "female": true, "birth": day("1974-04-02"), "town": 9467,
        "traits": invented["traits"], "mortal": true, "office": "mayor" });
    ask(&game, "create", json!({ "seed": "life", "start": day("2026-02-01"), "player": player }));
    live(&game, "month");
    let life = ask(&game, "life", json!({}));
    assert!((0..=100).contains(&life["energy"].as_i64().unwrap()));
    assert!(life["goals"].as_array().unwrap().iter().all(|one| (0..=100).contains(&one["done"].as_i64().unwrap())));
    let work = ask(&game, "work", json!({}));
    assert!(work["openings"].as_array().unwrap().len() >= 8, "{work}");
    let opening = work["openings"][0]["number"].clone();
    assert_eq!(ask(&game, "liveOn", json!({ "life": "apply", "opening": opening }))["refused"], "notNow");

    // Somebody of the same country, with what is known of them.
    let government = ask(&game, "government", json!({ "country": BRAZIL }));
    let minister = government["ministries"][0]["minister"]["id"].clone();
    let person = ask(&game, "person", json!({ "id": minister }));
    assert!(!person["known"]["facts"].as_array().unwrap().is_empty() && person["known"]["can"] == json!(true));
    let before = person["known"]["seen"].as_i64().unwrap();
    assert!(ask(&game, "liveOn", json!({ "life": "investigate", "person": minister }))["event"].is_u64());
    assert!(ask(&game, "person", json!({ "id": minister }))["known"]["seen"].as_i64().unwrap() > before);

    assert!(ask(&game, "liveOn", json!({ "life": "retire" }))["event"].is_u64());
    let legacy = ask(&game, "legacy", json!({}));
    assert_eq!(legacy["waiting"], json!(true));
    assert!((3..=98).contains(&legacy["past"]["score"].as_i64().unwrap()));
    let next = legacy["next"].as_array().unwrap();
    assert!(!next.is_empty());
    let person = next.last().unwrap()["person"]["id"].clone();
    assert!(ask(&game, "liveOn", json!({ "life": "goOn", "person": person }))["event"].is_u64());
    assert_eq!(ask(&game, "life", json!({}))["person"]["id"], person);
    live(&game, "month");
    assert_eq!(ask(&game, "check", json!({}))["faults"], json!([]));
    let old = ask(&game, "person", json!({ "id": legacy["past"]["person"]["id"] }));
    assert_eq!(old["name"], "Marina Couto");
}

#[test]
fn a_free_world_can_be_changed_and_undone() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    ask(&game, "create", json!({ "seed": "free", "start": day("2026-02-01"), "player": null, "free": true }));
    assert_eq!(ask(&game, "pulse", json!({}))["mode"], "sandbox");
    live(&game, "month");
    live(&game, "day");
    let before = ask(&game, "free", json!({ "country": BRAZIL }));
    assert_eq!((&before["changes"], &before["undo"]), (&json!(0), &json!(false)));
    let more = json!({ "country": BRAZIL, "tools": [{ "tool": "product", "country": BRAZIL, "percent": 60 }] });
    let after = ask(&game, "foresee", more);
    assert!(after["product"].as_f64().unwrap() < -10.0, "{after}");
    let money = json!({ "tool": "money", "country": BRAZIL, "millions": 1000 });
    // All of them or none: the second one is over the limit.
    let wrong = json!({ "tool": "product", "country": BRAZIL, "percent": 9000 });
    assert_eq!(ask(&game, "shape", json!({ "country": BRAZIL, "tools": [money, wrong] }))["refused"], "outOfLimits");
    assert_eq!(ask(&game, "free", json!({ "country": BRAZIL }))["changes"], json!(0));
    let idle = json!({ "tool": "idle", "country": BRAZIL, "value": 120 });
    assert!(ask(&game, "shape", json!({ "country": BRAZIL, "tools": [money, idle] }))["event"].is_u64());
    let changed = ask(&game, "free", json!({ "country": BRAZIL }));
    assert!(changed["created"].as_f64().unwrap() > 0.0 && changed["undo"] == json!(true));
    assert_eq!(ask(&game, "undo", json!({}))["undone"], json!(true));
    assert_eq!(ask(&game, "free", json!({ "country": BRAZIL }))["created"], json!(0.0));
    assert_eq!(ask(&game, "undo", json!({}))["undone"], json!(false));
    live(&game, "month");
    assert_eq!(ask(&game, "check", json!({}))["faults"], json!([]));
}
