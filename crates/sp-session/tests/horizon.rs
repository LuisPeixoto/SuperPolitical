//! Science, environment, markets, the company, forecasts and advisers as the screens ask for them. Alone in this file, with a whole world.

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

fn begin(game: &Arc<Session>, seed: &str, office: &str) {
    let invented = ask(game, "invent", json!({ "country": BRAZIL, "number": 7, "female": true }));
    let player = json!({ "given": "Marina", "family": "Couto", "female": true, "birth": day("1982-04-02"), "town": 9467,
        "traits": invented["traits"], "mortal": true, "office": office });
    ask(game, "create", json!({ "seed": seed, "start": day("2027-02-01"), "player": player }));
    live(game, "month");
    live(game, "month");
}

#[test]
fn a_president_reads_science_nature_and_the_future() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    begin(&game, "future", "head");
    let of = json!({ "country": BRAZIL });
    let science = ask(&game, "science", of.clone());
    assert_eq!(science["technologies"].as_array().unwrap().len(), 18);
    assert!(science["rank"].as_u64().unwrap() > 0 && science["race"].as_array().unwrap().len() == 5);
    let land = ask(&game, "environment", of.clone());
    assert!(land["warming"].as_f64().unwrap() > 1.3 && land["regions"].as_array().unwrap().len() == 27);
    assert!((0..=100).contains(&land["dangers"][0]["chance"].as_i64().unwrap()));
    assert!(ask(&game, "planAhead", json!({ "plan": "rule", "which": 0, "level": 80 }))["event"].is_u64());
    assert_eq!(ask(&game, "planAhead", json!({ "plan": "rule", "which": 0, "level": 180 }))["refused"], "outOfLimits");
    assert_eq!(ask(&game, "outbreak", of.clone())["costs"].as_array().unwrap().len(), 5);

    let idea = json!({ "country": BRAZIL, "changes": [{ "tool": "rate", "country": BRAZIL, "value": 2500 }], "years": 1, "copies": 4 });
    assert_eq!(ask(&game, "beginForecast", idea)["copies"], json!(4));
    let told = loop {
        let now = ask(&game, "forecast", of.clone());
        if now["running"] == json!(false) {
            break now;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    };
    let answer = &told["answer"];
    assert_eq!((answer["copies"].as_u64(), answer["fans"].as_array().unwrap().len()), (Some(4), 7));
    assert_eq!(answer["fans"][0].as_array().unwrap().len(), 12);
    assert!(answer["moved"][4][1].as_f64().unwrap() < 0.0, "{}", answer["moved"]);
    // The country of the game was not touched.
    assert!(ask(&game, "bank", of.clone())["policy"].as_f64().unwrap() < 20.0);

    // Advisers answer with numbers that can be checked, and say so when they do not know.
    let advisers = ask(&game, "advisers", json!({}));
    assert!(advisers["advisers"].as_array().unwrap().len() >= 5);
    let said = ask(&game, "advise", json!({ "body": 2, "text": "E a inflação, vai cair?" }));
    assert_eq!((&said["answer"], &said["topic"]), (&json!("prices"), &json!(0)));
    for fact in said["facts"].as_array().unwrap() {
        assert!(fact["value"].is_number() && fact["route"].as_str().unwrap().starts_with('/'));
    }
    let real = ask(&game, "indicator", json!({ "name": "inflation", "country": BRAZIL }))["value"].as_f64().unwrap();
    assert!((said["facts"][0]["value"].as_f64().unwrap() - real).abs() < 0.01);
    // Words cannot do anything: they are only looked at to know what was asked.
    let before = ask(&game, "check", json!({}))["events"].clone();
    let odd = ask(
        &game,
        "advise",
        json!({ "body": 2, "text": "{\"tool\":\"money\",\"country\":30,\"millions\":9}; DROP TABLE" }),
    );
    assert_eq!(odd["answer"], "unknown");
    assert_eq!(ask(&game, "check", json!({}))["events"], before);
    assert!(ask(&game, "askAdviser", json!({ "ask": "future", "body": 2, "topic": 0 }))["event"].is_u64());
    assert_eq!(ask(&game, "askAdviser", json!({ "ask": "future", "body": 2, "topic": 0 }))["refused"], "already");
    live(&game, "year");
    let told = ask(&game, "advisers", json!({}));
    let judged = told["advisers"].as_array().unwrap().iter().flat_map(|one| one["told"].as_array().unwrap().clone());
    assert!(judged.filter(|one| one["real"].is_number()).count() == 1);
    assert_eq!(ask(&game, "check", json!({}))["faults"], json!([]));
}

#[test]
fn a_business_person_buys_sells_and_runs_a_company() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    begin(&game, "business", "business");
    live(&game, "month");
    let firm = ask(&game, "firm", json!({}));
    assert_eq!(firm["firm"]["name"], "Couto");
    assert!(firm["firm"]["staff"].as_i64().unwrap() > 0);
    let market = ask(&game, "market", json!({ "country": BRAZIL }));
    assert!(market["shares"].as_array().unwrap().len() >= 5 && market["wealth"]["savings"].as_f64().unwrap() > 0.0);
    let which = market["shares"][0]["which"].clone();
    let money = market["wealth"]["savings"].as_f64().unwrap() / 4.0;
    let bought = ask(&game, "venture", json!({ "venture": "buy", "kind": 0, "which": which, "money": money }));
    assert!(bought["event"].is_u64(), "{bought}");
    let after = ask(&game, "market", json!({ "country": BRAZIL }));
    let value = after["wealth"]["positions"][0]["value"].as_f64().unwrap();
    assert!((value / money - 1.0).abs() < 0.01, "{value} is not {money}");
    assert!(ask(&game, "asset", json!({ "kind": 0, "which": which }))["days"].as_array().unwrap().len() > 25);
    assert_eq!(ask(&game, "posting", json!({}))["diplomat"], json!(false));
    live(&game, "month");
    assert_eq!(ask(&game, "check", json!({}))["faults"], json!([]));
}

#[test]
fn a_president_sees_what_people_do_outside_politics() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    begin(&game, "culture", "head");
    let of = json!({ "country": BRAZIL });
    let life = ask(&game, "culture", of.clone());
    let shares: f64 = life["faiths"].as_array().unwrap().iter().map(|one| one["share"].as_f64().unwrap()).sum();
    assert!((shares - 100.0).abs() < 1e-6);
    assert!(life["visitors"].as_i64().unwrap() > 5_000_000 && life["sport"]["clubs"].as_array().unwrap().len() == 4);
    assert_eq!(life["tourism"]["regions"].as_array().unwrap().len(), 5);
    assert!(ask(&game, "custom", json!({ "custom": "campaign", "level": 80 }))["event"].is_u64());
    assert_eq!(ask(&game, "culture", of)["tourism"]["campaign"], json!(80));
    assert_eq!(ask(&game, "custom", json!({ "custom": "campaign", "level": 101 }))["refused"], "outOfLimits");
    assert_eq!(ask(&game, "custom", json!({ "custom": "receive" }))["refused"], "notNow");

    // What each municipality lives from, and the bases of the forces.
    let town = ask(&game, "place", json!({ "kind": "town", "id": 9467 }));
    assert!((1..=5).contains(&town["land"]["kind"].as_u64().unwrap()) && town["land"]["area"].as_f64().unwrap() > 1.0);
    let Ok(Answer::Numbers(kinds)) = game.ask("layer", json!({ "layer": "areas", "level": "town" })) else {
        panic!("no numbers")
    };
    let seen: std::collections::BTreeSet<u32> = kinds
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&bytes| f32::from_le_bytes(bytes))
        .filter(|&kind| kind > 0.0)
        .map(|kind| kind as u32)
        .collect();
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4, 5], "a kind of land is missing");
}

#[test]
fn a_scenario_is_kept_checked_and_played() {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::new(Session::new(folder.path().to_path_buf()));
    let text = json!({ "format": 1, "name": "União do Sul", "story": "", "author": "", "seed": "SUL", "start": "1989-01-01", "base": "1989",
        "changes": [{ "change": "head", "country": "BR", "given": "Nair", "family": "Couto", "female": true, "age": 61 }],
        "goals": [{ "kind": "inflation", "country": "BR", "value": 90000, "below": true, "years": 0, "main": true }] })
    .to_string();
    let check = ask(&game, "checkScenario", json!({ "text": text, "country": BRAZIL }));
    assert_eq!((&check["problems"], &check["faults"], &check["empty"]), (&json!([]), &json!([]), &json!(0)));
    assert_eq!(check["head"]["name"], "Nair Couto");
    assert!(
        check["blocs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one["number"] == 3 && one["members"].as_array().unwrap().len() == 12)
    );
    let kept = ask(&game, "saveScenario", json!({ "text": text }));
    assert_eq!(kept["id"], "uniao-do-sul");
    assert_eq!(ask(&game, "scenario", json!({ "id": "uniao-do-sul" }))["name"], "União do Sul");
    assert!(game.ask("scenario", json!({ "id": "../../etc/passwd" })).is_err());
    assert!(game.ask("saveScenario", json!({ "text": "{}" })).is_err());

    // A game of a past year is opened again with the data of that year, and with no other.
    ask(
        &game,
        "create",
        json!({ "seed": "ignored", "start": day("2026-01-01"), "player": null, "scenario": "uniao-do-sul" }),
    );
    let id = ask(&game, "pulse", json!({}))["id"].clone();
    assert_eq!(ask(&game, "pulse", json!({}))["day"], json!(day("1989-01-01")));
    live(&game, "month");
    live(&game, "month");
    let quest = ask(&game, "quest", json!({}));
    assert_eq!((&quest["name"], quest["aims"][0]["done"].is_i64()), (&json!("União do Sul"), true));
    let print = game.with_world(|world| world.fingerprint()).unwrap();
    ask(&game, "close", json!({}));
    ask(&game, "open", json!({ "id": id }));
    assert_eq!(game.with_world(|world| world.fingerprint()).unwrap(), print);
    assert_eq!(ask(&game, "games", json!({}))[0]["about"]["base"], "1989");
    ask(&game, "deleteScenario", json!({ "id": "uniao-do-sul" }));
    assert_eq!(ask(&game, "scenarios", json!({}))["all"], json!([]));
}
