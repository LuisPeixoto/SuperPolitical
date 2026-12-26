//! Courts, press, network, lobby and intelligence as the screens ask for them. Alone in this file, as the other tests with a whole world.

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
fn a_president_answers_courts_press_and_groups() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    let invented = ask(&game, "invent", json!({ "country": BRAZIL, "number": 7, "female": true }));
    let player = json!({ "given": "Marina", "family": "Couto", "female": true, "birth": day("1978-04-02"), "town": 9467,
        "traits": invented["traits"], "mortal": true, "office": "head" });
    ask(&game, "create", json!({ "seed": "courts", "start": day("2027-02-01"), "player": player }));
    for _ in 0..3 {
        live(&game, "month");
    }
    let of = json!({ "country": BRAZIL });
    let justice = ask(&game, "justice", of.clone());
    assert!(justice["courts"]["judges"].as_array().unwrap().len() >= 6);
    let house = &justice["impeachment"]["houses"][0];
    let votes: i64 = house["votes"].as_array().unwrap().iter().map(|one| one.as_i64().unwrap()).sum();
    assert_eq!(votes, house["members"].as_i64().unwrap());

    let media = ask(&game, "media", of.clone());
    assert_eq!(media["outlets"].as_array().unwrap().len(), 5);
    // A journalist who digs says where, and never who or what.
    assert!(!media.to_string().contains("\"act\""));

    let expected = ask(&game, "postPreview", json!({ "kind": 0, "tone": 0, "about": 2 }));
    assert_eq!(expected["moods"].as_array().unwrap().len(), 8);
    let post = json!({ "watch": "post", "kind": 0, "tone": 0, "about": 2, "days": 0 });
    assert!(ask(&game, "measure", post)["event"].is_u64());
    let network = ask(&game, "network", json!({}));
    assert!(network["posts"][0]["event"].is_u64() && network["followers"].as_i64().unwrap() > 0);
    assert!(!network["chats"].as_array().unwrap().is_empty());

    let lobby = ask(&game, "lobby", of.clone());
    assert_eq!((lobby["groups"].as_array().unwrap().len(), &lobby["clean"]), (10, &json!(true)));
    assert!(ask(&game, "measure", json!({ "watch": "receive", "group": 1 }))["event"].is_u64());
    assert_eq!(ask(&game, "measure", json!({ "watch": "receive", "group": 1 }))["refused"], "already");

    assert!(ask(&game, "agencies", of.clone())["agencies"].as_array().unwrap().len() > 20);
    let spies = ask(&game, "intelligence", of.clone());
    assert!(spies["service"]["director"]["name"].is_string());
    let plan = ask(&game, "plan", json!({ "target": 0, "goal": 1 }));
    assert!((6..=92).contains(&plan["chance"].as_i64().unwrap()));

    // Somebody else's country has courts and press too, and no secrets on the screen.
    let other = ask(&game, "intelligence", json!({ "country": 76 }));
    assert_eq!((&other["service"], &other["mine"]), (&Value::Null, &json!(false)));
    live(&game, "year");
    assert_eq!(ask(&game, "check", json!({}))["faults"], json!([]));
}
