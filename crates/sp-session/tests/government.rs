//! What the screens of the government receive, and what the player can do from them. Alone in this file, as the other tests with a whole world.

use std::sync::Arc;

use serde_json::{Value, json};
use sp_session::{Answer, Session};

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
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn begin(folder: &std::path::Path, office: &str) -> (Arc<Session>, u64) {
    let game = Arc::new(Session::new(folder.to_path_buf()));
    let start = day("2026-01-01");
    let brazil = 30;
    let invented = ask(&game, "invent", json!({ "country": brazil, "number": 7, "female": true }));
    let player = json!({ "given": "Marina", "family": "Couto", "female": true, "birth": day("1980-04-02"), "town": 9467,
        "traits": invented["traits"], "mortal": true, "office": office });
    ask(&game, "create", json!({ "seed": "office", "start": start, "player": player }));
    (game, brazil)
}

#[test]
fn a_president_governs_from_the_screens() {
    let folder = tempfile::tempdir().unwrap();
    let (game, brazil) = begin(folder.path(), "head");
    let rules = ask(&game, "rules", json!({}));
    let law =
        |id: &str| rules["laws"].as_array().unwrap().iter().find(|law| law["id"] == id).unwrap()["number"].clone();
    let kind =
        |id: &str| rules["kinds"].as_array().unwrap().iter().find(|kind| kind["id"] == id).unwrap()["number"].clone();

    let cabinet = ask(&game, "government", json!({ "country": brazil }));
    assert_eq!((&cabinet["mine"], &cabinet["head"]["person"]["you"]), (&json!(true), &json!(true)));
    assert_eq!(cabinet["ministries"].as_array().unwrap().len(), 12);
    assert_eq!(cabinet["members"], json!([513, 81]));
    let seats: u64 =
        cabinet["parties"].as_array().unwrap().iter().map(|party| party["seats"][0].as_u64().unwrap()).sum();
    assert_eq!(seats, 513);

    let wanted = json!({ "law": law("minimum-wage"), "kind": kind("ordinary"), "values": [48_000], "country": brazil });
    let preview = ask(&game, "preview", wanted);
    assert_eq!(preview["votes"].as_array().unwrap().len(), 2);
    assert!(preview["cost"].as_f64().unwrap() > 0.0, "the state pays more: {}", preview["cost"]);
    assert_eq!(preview["groups"].as_array().unwrap().len(), 8);

    let done = ask(
        &game,
        "act",
        json!({ "do": "propose", "law": law("minimum-wage"), "kind": kind("ordinary"), "values": [48_000] }),
    );
    assert!(done["event"].is_u64(), "{done}");
    let refused = ask(
        &game,
        "act",
        json!({ "do": "propose", "law": law("student-pass"), "kind": kind("ordinary"), "values": [50_000] }),
    );
    assert_eq!(refused["refused"], "otherLevel");
    assert!(game.ask("act", json!({ "do": "fly" })).is_err());

    let bills = ask(&game, "government", json!({ "country": brazil }))["bills"].clone();
    let number =
        bills.as_array().unwrap().iter().find(|bill| bill["author"]["you"] == json!(true)).unwrap()["number"].clone();
    let bill = ask(&game, "bill", json!({ "number": number, "country": brazil }));
    let counted: u64 = bill["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| ["yes", "open", "no"].iter().map(|vote| row["count"][*vote].as_u64().unwrap()).sum::<u64>())
        .sum();
    assert_eq!((counted, bill["members"].as_u64()), (513, Some(513)));
    live(&game, "month");
    let works = ask(&game, "works", json!({ "country": brazil }));
    assert!(!works["works"].as_array().unwrap().is_empty());
    let month = ask(&game, "month", json!({}));
    assert_eq!(
        (month["from"].as_i64(), month["decided"].as_array().unwrap().len()),
        (Some(i64::from(day("2026-01-01"))), 1),
        "{month}"
    );
    assert_eq!(ask(&game, "decisions", json!({}))["decisions"].as_array().unwrap().len(), 1);
    assert_eq!(ask(&game, "check", json!({}))["faults"], json!([]));

    // The past is lived again with what was done in it.
    ask(&game, "past", json!({ "day": day("2026-01-20") }));
    ask(&game, "past", json!({ "day": null }));
}

#[test]
fn a_mayor_answers_the_city() {
    let folder = tempfile::tempdir().unwrap();
    let (game, _) = begin(folder.path(), "mayor");
    live(&game, "month");
    live(&game, "month");
    let office = ask(&game, "office", json!({}));
    assert_eq!((office["office"].as_str(), office["council"]["members"].as_u64()), (Some("mayor"), Some(25)));
    let asks = office["asks"].as_array().unwrap();
    assert!(!asks.is_empty(), "a city always asks for something");
    let answered = ask(&game, "act", json!({ "do": "answer", "ask": asks[0]["number"], "yes": true }));
    assert!(answered["event"].is_u64() || answered["refused"] == "noMoney", "{answered}");
    let hall = ask(&game, "locals", json!({ "kind": "town", "id": 9467 }));
    assert_eq!((hall["laws"].as_array().unwrap().len(), hall["choice"].as_array().unwrap().len()), (7, 8));
    let state = ask(&game, "locals", json!({ "kind": "region", "id": hall["region"] }));
    assert!(state["mayors"].as_array().unwrap().len() > 5);
    assert_eq!(ask(&game, "check", json!({}))["faults"], json!([]));
}
