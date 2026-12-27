//! Diplomacy, defence and energy as the screens receive them. Alone in this file, as the other tests with a whole world.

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

fn deal(game: &Arc<Session>, step: Value) -> Value {
    ask(game, "deal", step)
}

/// One number of the map for each country.
fn layer(game: &Arc<Session>, name: &str, about: Option<u32>) -> Vec<f32> {
    match game.ask("layer", json!({ "layer": name, "level": "country", "about": about })) {
        Ok(Answer::Numbers(bytes)) => bytes.as_chunks::<4>().0.iter().map(|bytes| f32::from_le_bytes(*bytes)).collect(),
        _ => panic!("{name} is not a layer"),
    }
}

#[test]
fn a_president_deals_with_the_world() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    let invented = ask(&game, "invent", json!({ "country": BRAZIL, "number": 7, "female": true }));
    let player = json!({ "given": "Marina", "family": "Couto", "female": true, "birth": day("1980-04-02"), "town": 9467,
        "traits": invented["traits"], "mortal": true, "office": "head" });
    ask(&game, "create", json!({ "seed": "world", "start": day("2026-02-01"), "player": player }));
    live(&game, "month");
    let here = json!({ "country": BRAZIL });

    let relations = ask(&game, "relations", here.clone());
    let countries = relations["countries"].as_array().unwrap();
    assert!(countries.len() > 180, "{}", countries.len());
    assert_eq!(relations["leaders"].as_array().unwrap().len(), 10);
    assert_eq!(relations["desk"]["ambassadors"].as_array().unwrap().len(), 12);
    let friend =
        countries.iter().max_by(|a, b| a["trust"].as_f64().unwrap().total_cmp(&b["trust"].as_f64().unwrap())).unwrap();
    let friend = friend["place"]["id"].as_u64().unwrap();

    assert!(deal(&game, json!({ "world": "call", "country": friend }))["event"].is_u64());
    assert_eq!(deal(&game, json!({ "world": "call", "country": friend }))["refused"], "already");
    assert!(deal(&game, json!({ "world": "table", "country": friend, "kind": 1 }))["event"].is_u64());
    let talks = ask(&game, "negotiation", here.clone());
    let table = &talks["table"];
    assert!(
        table["clauses"].as_array().unwrap().len() >= 6 && (1..=97).contains(&table["chance"].as_i64().unwrap()),
        "{table}"
    );
    let clause = &table["clauses"][0];
    let on = json!({ "world": "clause", "table": table["number"], "clause": clause["clause"], "giver": clause["giver"], "on": false });
    assert!(deal(&game, on)["event"].is_u64());
    let tie = ask(&game, "tie", json!({ "country": BRAZIL, "other": friend }));
    assert_eq!(tie["other"]["id"], json!(friend));

    for bloc in 1..=10 {
        let organization = ask(&game, "organizations", json!({ "country": BRAZIL, "bloc": bloc }));
        assert_eq!(organization["list"].as_array().unwrap().len(), 10);
        assert!(organization["members"].as_array().unwrap().len() >= 5, "{bloc}");
    }
    assert!(deal(&game, json!({ "world": "motion", "bloc": 1, "kind": 5 }))["event"].is_u64());
    let un = ask(&game, "organizations", json!({ "country": BRAZIL, "bloc": 1 }));
    assert_eq!(un["motion"]["open"], json!(true));
    let votes: i64 = un["motion"]["votes"].as_array().unwrap().iter().map(|votes| votes.as_i64().unwrap()).sum();
    assert_eq!(votes, un["motion"]["stands"].as_array().unwrap().len() as i64);

    let forces = ask(&game, "forces", here.clone());
    assert!(forces["active"][0].as_i64().unwrap() > 200_000 && forces["bases"].as_array().unwrap().len() > 6);
    let split = &forces["split"];
    let whole: f64 = ["wages", "use", "equipment"].iter().map(|part| split[part].as_f64().unwrap()).sum();
    assert!((whole - 100.0).abs() < 0.2, "{split}");

    let energy = ask(&game, "energy", here.clone());
    let mix: f64 = energy["mix"].as_array().unwrap().iter().map(|share| share.as_f64().unwrap()).sum();
    assert!((mix - 100.0).abs() < 1.0 && energy["known"] == json!(true));
    assert!(energy["resources"].as_array().unwrap().len() >= 8 && energy["projects"].as_array().unwrap().len() >= 2);
    let project = &energy["projects"][0];
    assert!(
        deal(&game, json!({ "world": "plant", "source": project["source"], "power": project["power"] }))["event"]
            .is_u64()
    );

    assert!(deal(&game, json!({ "world": "door", "which": 1, "value": 80 }))["event"].is_u64());
    let migration = ask(&game, "migration", here.clone());
    assert_eq!(migration["policy"]["doors"], json!([50, 80, 50, 50]));
    assert!(ask(&game, "trade", here.clone())["deals"]["tables"].as_array().unwrap().len() == 1);

    for name in ["military", "diplomatic", "trade", "energy", "environment", "safety", "logistics"] {
        let values = layer(&game, name, Some(BRAZIL));
        assert!(values.iter().filter(|value| **value >= 0.0).count() > 180, "{name}");
    }
    let trust = layer(&game, "diplomatic", Some(BRAZIL));
    assert!((trust[friend as usize] - tie["trust"].as_f64().unwrap() as f32).abs() < 12.0);
    for kind in ["military", "diplomatic", "business", "environmental", "infrastructure"] {
        let report = ask(&game, "report", json!({ "kind": kind, "country": BRAZIL }));
        assert!(report["ranking"].as_array().unwrap().len() == 6, "{kind}");
    }
    live(&game, "year");
    let world = ask(&game, "conflicts", json!({ "country": BRAZIL }));
    assert!(world["list"].is_array() && world["missions"].is_array());
    let shown = &world["shown"];
    if shown.is_object() {
        assert!(!world["story"].as_array().unwrap().is_empty());
        assert!(shown["chain"].as_array().unwrap().len() >= world["story"].as_array().unwrap().len());
    }
    let fight = ask(&game, "conflict", here);
    assert!(fight["conflict"].is_null() || fight["conflict"]["dead"].is_i64());
    assert!(ask(&game, "changes", json!({}))["members"].as_array().unwrap().len() == 10);
    let news = ask(&game, "events", json!({ "limit": 20, "only": ["diplomacy", "conflicts"] }));
    assert!(news.as_array().unwrap().iter().any(|event| event["country"].is_object()), "{news}");
    assert_eq!(ask(&game, "check", json!({}))["faults"], json!([]));
}
