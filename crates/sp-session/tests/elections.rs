//! A campaign, a vote and everything the screens of politics receive. Alone in this file, as the other tests with a whole world.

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

fn step(game: &Arc<Session>, step: Value) -> Value {
    ask(game, "step", step)
}

#[test]
fn a_head_asks_for_votes_again() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    let start = day("2026-02-01");
    let invented = ask(&game, "invent", json!({ "country": BRAZIL, "number": 7, "female": true }));
    let player = json!({ "given": "Marina", "family": "Couto", "female": true, "birth": day("1980-04-02"), "town": 9467,
        "traits": invented["traits"], "mortal": true, "office": "head" });
    ask(&game, "create", json!({ "seed": "vote", "start": start, "player": player }));

    let career = ask(&game, "career", json!({}));
    assert_eq!(career["ladder"].as_array().unwrap().len(), 7);
    let head = &career["ladder"][0];
    assert_eq!((&head["now"], &head["refused"]), (&json!(true), &json!(null)), "{head}");
    assert_eq!(career["ladder"][1]["id"], "governor");

    // Before anybody runs, people already have an opinion.
    for by in ["income", "age", "school", "region", "work"] {
        let electorate = ask(&game, "electorate", json!({ "country": BRAZIL, "by": by }));
        assert_eq!(electorate["real"], json!(false));
        assert!(electorate["voters"].as_i64().unwrap() > 130_000_000);
        assert!(electorate["rows"].as_array().unwrap().len() >= 2, "{by}");
        assert_eq!(electorate["shown"][0]["person"]["you"], json!(true));
        assert!(electorate["voter"]["income"].as_f64().unwrap() > 0.0);
    }

    assert!(step(&game, json!({ "do": "run", "office": "head" }))["event"].is_u64());
    assert_eq!(step(&game, json!({ "do": "run", "office": "head" }))["refused"], "already");
    assert!(step(&game, json!({ "do": "slogan", "text": "Um país que cabe todo mundo" }))["event"].is_u64());
    assert!(step(&game, json!({ "do": "promise", "at": 1, "on": true }))["event"].is_u64());
    step(&game, json!({ "do": "names", "role": 0 }));
    let campaign = ask(&game, "campaign", json!({}));
    let person = campaign["names"][0]["person"]["id"].clone();
    assert!(step(&game, json!({ "do": "hire", "role": 0, "person": person }))["event"].is_u64());
    assert!(campaign["regions"].as_array().unwrap().len() == 27 && campaign["debates"].as_array().unwrap().len() == 3);
    assert!(step(&game, json!({ "do": "poll" }))["event"].is_u64());
    assert!(step(&game, json!({ "do": "press" }))["event"].is_u64());
    assert!(step(&game, json!({ "do": "reply", "choice": 0 }))["event"].is_u64());
    for _ in 0..9 {
        live(&game, "month");
    }
    // The first Sunday of October has passed.
    let vote = ask(&game, "vote", json!({ "country": BRAZIL }));
    let race = &vote["race"];
    assert!(race["you"].is_u64() && !race["rounds"].as_array().unwrap().is_empty(), "{race}");
    let round = &race["rounds"][0];
    assert_eq!(round["regions"].as_array().unwrap().len(), 27);
    assert_eq!(round["counted"], json!(5570));
    assert!(round["line"].as_array().unwrap().len() >= 10);
    let shares: f64 = round["shares"].as_array().unwrap().iter().map(|share| share.as_f64().unwrap()).sum();
    assert!((shares - 100.0).abs() < 0.1, "{shares}");
    assert!(race["polls"].as_array().unwrap().len() >= 8);
    live(&game, "month");
    live(&game, "month");
    live(&game, "month");
    let career = ask(&game, "career", json!({}));
    let office = ask(&game, "office", json!({}));
    let won = ask(&game, "vote", json!({ "country": BRAZIL }))["race"]["yours"].clone();
    assert_eq!(office["office"] == json!("head"), won == json!(true), "{}", career["held"]);
    if won == json!(false) {
        assert_eq!(career["fall"]["seen"], json!(false));
    }

    let movements = ask(&game, "movements", json!({ "country": BRAZIL }));
    assert_eq!(movements["causes"].as_array().unwrap().len(), 12);
    for kind in ["economic", "fiscal", "political", "electoral", "demographic", "social"] {
        let report = ask(&game, "report", json!({ "kind": kind, "country": BRAZIL, "others": [101, 146] }));
        assert_eq!(report["ranking"].as_array().unwrap().len(), 6, "{kind}");
        assert!(report["lines"][0]["values"].as_array().unwrap().len() > 8);
        assert!((-1.0..=1.0).contains(&report["pair"]["together"].as_f64().unwrap()));
    }
    ask(&game, "close", json!({}));
}
