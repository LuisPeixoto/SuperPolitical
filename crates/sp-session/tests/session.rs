//! The questions the interface asks, in the order a player would cause them, with the whole world.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sp_session::{Answer, Session};

fn session(home: &Path) -> Arc<Session> {
    Arc::new(Session::new(home.to_path_buf()))
}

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

fn observer(session: &Arc<Session>) -> Value {
    ask(session, "create", json!({ "seed": "test", "start": day("2026-01-01"), "player": null }))
}

/// Waits until the clock stops.
fn wait(session: &Arc<Session>) -> Value {
    let begin = Instant::now();
    loop {
        let pulse = ask(session, "pulse", json!({}));
        if pulse["advancing"] == json!(false) && pulse["speed"] == json!(0) {
            return pulse;
        }
        assert!(begin.elapsed() < Duration::from_secs(120), "the clock never stopped: {pulse}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn town(session: &Arc<Session>, text: &str) -> u64 {
    ask(session, "search", json!({ "text": text, "limit": 1 }))["towns"]["rows"][0]["id"].as_u64().unwrap()
}

#[test]
fn a_game_is_created_lived_closed_and_opened_again() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    let id = observer(&game)["id"].as_str().unwrap().to_string();
    ask(&game, "clock", json!({ "advance": "year" }));
    assert_eq!(wait(&game)["day"], json!(day("2027-01-01")));
    ask(&game, "clock", json!({ "advance": "day" }));
    wait(&game);
    ask(&game, "close", json!({}));
    assert!(game.ask("place", json!({ "kind": "country", "id": 0 })).is_err(), "there is no game open");

    let again = session(folder.path());
    let games = ask(&again, "games", json!({}));
    assert_eq!(
        (games[0]["id"].as_str(), games[0]["day"].as_i64()),
        (Some(id.as_str()), Some(i64::from(day("2027-01-02"))))
    );
    assert_eq!(games[0]["about"]["mode"], "observer");
    ask(&again, "open", json!({ "id": id }));
    assert_eq!(ask(&again, "check", json!({}))["faults"], json!([]));
}

/// A game of 0.3.0 says so in the list before anybody opens it (NF-12). What happens when it opens is tested where games are saved.
#[test]
fn a_game_of_the_version_before_is_listed() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/../sp-save/tests/fixtures/game-0.3.0.world");
    std::fs::copy(fixture, folder.path().join("game-1.world")).unwrap();
    std::fs::copy(fixture, folder.path().join("game-1.world-0.3.0")).unwrap();
    let listed = ask(&game, "games", json!({}));
    assert_eq!(listed.as_array().unwrap().len(), 1, "the old file that is kept is not another game");
    assert_eq!((&listed[0]["old"], &listed[0]["problem"]), (&json!(true), &Value::Null));
    assert_eq!(listed[0]["day"], json!(day("2028-01-01")));
}

/// Closing the window in the middle of a year must not change what happens later.
#[test]
fn a_game_closed_in_the_middle_of_an_advance_goes_on_as_if_it_had_not() {
    let told = |game: &Arc<Session>| {
        let events = ask(game, "events", json!({ "limit": 500 }));
        let towns = ask(game, "towns", json!({ "sort": "people", "limit": 200 }));
        (events, towns, ask(game, "series", json!({ "country": null })))
    };
    let (one, two) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let calm = session(one.path());
    observer(&calm);
    ask(&calm, "clock", json!({ "advance": "year" }));
    wait(&calm);

    let hurried = session(two.path());
    let id = observer(&hurried)["id"].clone();
    ask(&hurried, "clock", json!({ "speed": 1000 }));
    while ask(&hurried, "pulse", json!({}))["day"].as_i64() < Some(i64::from(day("2026-05-10"))) {
        std::thread::sleep(Duration::from_millis(2));
    }
    ask(&hurried, "close", json!({}));
    drop(hurried);

    let again = session(two.path());
    let opened = ask(&again, "open", json!({ "id": id }))["day"].as_i64().unwrap();
    assert!((i64::from(day("2026-05-10"))..i64::from(day("2026-12-31"))).contains(&opened), "it opened in {opened}");
    for _ in opened..i64::from(day("2027-01-01")) {
        ask(&again, "clock", json!({ "advance": "day" }));
        wait(&again);
    }
    assert_eq!(ask(&again, "check", json!({}))["faults"], json!([]));
    assert!(told(&calm) == told(&again), "the interrupted game is another one");
}

#[test]
fn from_the_planet_to_campos_with_the_origin_of_each_value() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    observer(&game);
    let campos = ask(&game, "place", json!({ "kind": "town", "id": town(&game, "campos dos goytacazes") }));
    assert_eq!(
        (campos["place"]["name"].as_str(), campos["people"]["total"].as_u64()),
        (Some("Campos dos Goytacazes"), Some(483_540))
    );
    assert_eq!(campos["figures"]["population"]["origin"]["confidence"], "official");
    assert_eq!(campos["figures"]["companies"]["origin"]["confidence"], "generated");
    assert_eq!(
        (campos["region"]["name"].as_str(), campos["country"]["name"].as_str()),
        (Some("Rio de Janeiro"), Some("Brazil"))
    );
    assert!(campos["leader"]["person"]["name"].is_string() && campos["above"].as_array().unwrap().len() == 2);
    let region = campos["region"]["id"].clone();
    let towns = ask(&game, "towns", json!({ "kind": "region", "id": region, "limit": 3 }));
    assert_eq!(
        (towns["count"].as_u64(), towns["rows"][0]["place"]["name"].as_str()),
        (Some(92), Some("Rio de Janeiro"))
    );
    let person = ask(&game, "person", json!({ "id": campos["leader"]["person"]["id"] }));
    assert_eq!(person["office"]["place"], campos["place"]);
    assert!(person["relations"].as_array().unwrap().iter().any(|one| one["kind"] == "above"));
}

#[test]
fn the_player_exists_and_time_stops_at_what_matters() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    observer(&game);
    let home = town(&game, "campos dos goytacazes");
    let brazil = ask(&game, "search", json!({ "text": "brasil", "limit": 1 }))["countries"]["rows"][0]["id"].clone();
    let invented = ask(&game, "invent", json!({ "country": brazil, "number": 7, "female": true }));
    let player = json!({
        "given": "Marina", "family": "Couto", "female": true, "birth": day("1996-04-02"), "town": home, "traits": invented["traits"], "mortal": true,
    });
    let start = day("2026-01-01");
    let mut young = player.clone();
    young["birth"] = json!(day("2015-01-01"));
    assert!(game.ask("create", json!({ "seed": "a", "start": start, "player": young })).is_err());
    ask(&game, "create", json!({ "seed": "a", "start": start, "player": player }));
    let me = ask(&game, "person", json!({}));
    assert_eq!(
        (me["name"].as_str(), me["you"].as_bool(), me["age"].as_i64()),
        (Some("Marina Couto"), Some(true), Some(29))
    );
    assert_eq!(me["home"]["name"], "Campos dos Goytacazes");

    ask(&game, "clock", json!({ "stops": { "elections": true, "country": brazil } }));
    ask(&game, "clock", json!({ "advance": "year" }));
    let stopped = wait(&game);
    assert_eq!(stopped["day"], json!(day("2026-10-04")), "the first Sunday of October");
    let chain = ask(&game, "event", json!({ "id": stopped["stoppedBy"] }));
    assert_eq!(
        (chain[0]["place"]["name"].as_str(), chain.as_array().unwrap().last().unwrap()["kind"].as_u64()),
        (Some("Brazil"), Some(1))
    );
}

#[test]
fn the_past_opens_and_another_game_starts_there() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    let id = observer(&game)["id"].clone();
    ask(&game, "clock", json!({ "advance": "year" }));
    wait(&game);
    ask(&game, "clock", json!({ "advance": "month" }));
    wait(&game);
    assert_eq!(ask(&game, "past", json!({ "day": day("2026-06-15") })), json!(day("2026-06-15")));
    assert_eq!(
        ask(&game, "place", json!({ "kind": "country", "id": 0, "past": true }))["day"],
        json!(day("2026-06-15"))
    );
    assert_eq!(
        ask(&game, "place", json!({ "kind": "country", "id": 0 }))["day"],
        json!(day("2027-02-01")),
        "today goes on"
    );
    let compared = ask(&game, "compare", json!({ "day": day("2026-06-15") }));
    assert!(compared["newLeaders"].as_u64().unwrap() > 0);
    assert!(game.ask("past", json!({ "day": day("2040-01-01") })).is_err());
    ask(&game, "past", json!({ "day": null }));

    let other = ask(&game, "branch", json!({ "id": id, "day": day("2026-06-15") }));
    ask(&game, "open", json!({ "id": other }));
    assert_eq!(ask(&game, "pulse", json!({}))["day"], json!(day("2026-06-15")));
    ask(&game, "delete", json!({ "id": other }));
    assert_eq!(ask(&game, "games", json!({})).as_array().unwrap().len(), 1);
    for name in ["../secret", "", "a/b", "game-1"] {
        assert!(game.ask("delete", json!({ "id": name })).is_err(), "{name:?}");
    }
}

#[test]
fn a_city_is_found_inside_a_country_and_a_refusal_says_how_much_is_missing() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    observer(&game);
    let campos = town(&game, "Campos dos Goytacazes");
    let place = ask(&game, "place", json!({ "kind": "town", "id": campos }));
    let (country, region) = (place["country"]["id"].clone(), place["region"]["id"].clone());
    let cities = |question: Value| ask(&game, "cities", question)["rows"].as_array().unwrap().clone();
    let largest = cities(json!({ "text": "", "limit": 5, "country": country }));
    assert_eq!(largest.len(), 5, "a country offers its largest cities before anything is written");
    assert!(largest.iter().all(|one| one["country"] == country));
    let near = cities(json!({ "text": "campos", "limit": 5, "region": region }));
    assert_eq!(near[0]["id"], json!(campos));
    assert!(cities(json!({ "text": "", "limit": 5 })).is_empty(), "the whole world is not a list");
    assert!(game.ask("cities", json!({ "text": "", "limit": 5, "country": 100_000 })).is_err());
    // Nobody in office has no strength at all, and the answer says so in numbers.
    let no = ask(&game, "act", json!({ "do": "mediate", "body": 1 }));
    assert_eq!((&no["refused"], &no["has"]), (&json!("noOffice"), &json!(0)));
    assert!(no["needs"].as_i64().unwrap() > 0);
}

/// Somebody opens a day, goes to one place, answers until it ends and reads what stayed.
#[test]
fn a_day_is_lived_from_the_screen() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    observer(&game);
    assert_eq!(ask(&game, "story", json!({})), Value::Null, "who only looks at the world has no day of their own");
    assert_eq!(ask(&game, "tale", json!({ "tale": "pass" }))["refused"], json!("gone"));
    let home = town(&game, "Campos dos Goytacazes");
    let country = ask(&game, "place", json!({ "kind": "town", "id": home }))["country"]["id"].clone();
    let invented = ask(&game, "invent", json!({ "country": country, "number": 7, "female": true }));
    let player = json!({ "given": "Marina", "family": "Couto", "female": true, "birth": day("1982-03-03"), "town": home,
        "traits": invented["traits"], "mortal": true, "office": "councillor" });
    ask(&game, "create", json!({ "seed": "day", "start": day("2026-01-01"), "player": player }));
    ask(
        &game,
        "clock",
        json!({ "stops": { "elections": false, "leaders": false, "deaths": false, "crises": false, "mine": false, "scenes": true, "country": null } }),
    );
    ask(&game, "clock", json!({ "advance": "month" }));
    let pulse = wait(&game);
    assert_eq!(pulse["scene"], json!(true), "the time stops when there is something to live: {pulse}");
    let story = ask(&game, "story", json!({}));
    let first = &story["cards"][0];
    assert!(first["title"]["pt"].as_str().unwrap().len() > 3 && !first["title"]["pt"].as_str().unwrap().contains('{'));
    ask(&game, "tale", json!({ "tale": "enter", "card": 0 }));
    for _ in 0..20 {
        let now = ask(&game, "story", json!({}))["now"].clone();
        if now.is_null() {
            break;
        }
        assert!(!now["lines"].as_array().unwrap().is_empty() && !now["choices"].as_array().unwrap().is_empty());
        let words = serde_json::to_string(&now).unwrap();
        assert!(!words.contains("{me") && !words.contains("{aide"), "a name was not written: {words}");
        ask(&game, "tale", json!({ "tale": "answer", "choice": now["choices"][0]["at"] }));
    }
    let story = ask(&game, "story", json!({}));
    assert_eq!(story["lived"].as_array().unwrap().len(), 1);
    assert!(!story["last"].is_null());
}

#[test]
fn a_wrong_question_is_explained() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    observer(&game);
    for (name, arguments) in [
        ("nothing", json!({})),
        ("place", json!({ "kind": "planet", "id": 1 })),
        ("place", json!({ "kind": "town", "id": 9_999_999 })),
        ("person", json!({ "id": 9_999_999 })),
        ("event", json!({ "id": 99_999_999 })),
        ("towns", json!({ "kind": "country", "id": 5000, "limit": 1 })),
        ("series", json!({ "country": 5000 })),
        ("clock", json!({ "advance": "century" })),
    ] {
        assert!(game.ask(name, arguments.clone()).is_err(), "{name} {arguments}");
    }
    assert!(ask(&game, "person", json!({ "id": 0 }))["name"].is_string());
    assert!(ask(&game, "search", json!({ "text": "", "limit": 5 }))["towns"]["rows"].as_array().unwrap().is_empty());
}

/// Every screen of the economy and of the society, for a large country, a small one and one where nobody lives.
#[test]
fn the_screens_of_phase_four_are_answered_with_numbers_that_agree() {
    let folder = tempfile::tempdir().unwrap();
    let game = session(folder.path());
    observer(&game);
    ask(&game, "clock", json!({ "advance": "year" }));
    wait(&game);
    let country = |code: &str| {
        let data = ask(&game, "data", json!({}));
        data["countries"].as_array().unwrap().iter().position(|c| c["code"] == code).unwrap()
    };
    let near =
        |a: &Value, b: f64| assert!((a.as_f64().unwrap() - b).abs() <= b.abs() / 1000.0 + 1e-6, "{a} is not {b}");
    let sum =
        |values: &Value, key: &str| values.as_array().unwrap().iter().map(|v| v[key].as_f64().unwrap()).sum::<f64>();
    for code in ["BR", "TV", "DE"] {
        let of = json!({ "country": country(code) });
        let economy = ask(&game, "economy", of.clone());
        assert_eq!(
            economy["indicators"].as_object().unwrap().len(),
            20,
            "the 19 of the idea, with nominal and real production apart"
        );
        near(&json!(sum(&economy["sectors"], "share")), 100.0);
        let budget = ask(&game, "budget", of.clone());
        near(&json!(sum(&budget["taxes"], "amount")), budget["revenue"].as_f64().unwrap());
        let paid = sum(&budget["areas"], "own")
            + budget["mandatory"].as_object().unwrap().values().map(|v| v.as_f64().unwrap()).sum::<f64>();
        near(&json!(paid), budget["spending"].as_f64().unwrap());
        let trade = ask(&game, "trade", of.clone());
        assert!(trade["partners"].as_array().unwrap().iter().all(|p| p["place"]["id"] != of["country"]));
        let bank = ask(&game, "bank", of.clone());
        near(
            &json!(bank["parts"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).sum::<f64>()),
            bank["inflation"].as_f64().unwrap(),
        );
        let society = ask(&game, "society", of.clone());
        assert_eq!(society["groups"].as_array().unwrap().len(), 8);
        near(&json!(sum(&ask(&game, "safety", of.clone())["causes"], "weight")), 100.0);
        ask(&game, "services", of.clone());
        ask(&game, "companies", of.clone());
        let moves = ask(&game, "migration", of.clone());
        assert!(moves["from"].as_array().unwrap().len() > 3 || code == "TV");
        for name in [
            "product",
            "each",
            "growth",
            "inflation",
            "idle",
            "policy",
            "dollar",
            "debt",
            "deficit",
            "balance",
            "income",
            "confidence",
            "approval",
            "poverty",
            "inequality",
            "life",
            "babies",
            "literacy",
            "schooling",
            "hunger",
            "sanitation",
            "health",
            "development",
            "homicides",
            "people",
        ] {
            let told = ask(&game, "indicator", json!({ "name": name, "country": of["country"] }));
            assert!(told["value"].is_number() && told["origin"]["confidence"].is_string(), "{code} {name}: {told}");
            assert_eq!(told["line"].as_array().unwrap().len(), 13);
        }
        let summary = ask(&game, "summary", of.clone());
        near(&summary["inflation"]["value"], economy["indicators"]["inflation"]["value"].as_f64().unwrap());
    }
    assert!(game.ask("economy", json!({ "country": country("AQ") })).is_err(), "nobody works in Antarctica");

    // The states together are the country.
    let brazil = country("BR");
    let whole = ask(&game, "place", json!({ "kind": "country", "id": brazil }));
    let states = ask(&game, "towns", json!({ "kind": "country", "id": brazil, "limit": 100 }));
    near(&json!(sum(&states["rows"], "gdp")), whole["figures"]["gdp"]["value"].as_f64().unwrap());
    near(&json!(sum(&states["rows"], "people")), whole["people"]["total"].as_f64().unwrap());
    for layer in [
        "economy",
        "social",
        "infrastructure",
        "poverty",
        "inequality",
        "idle",
        "mood",
        "housing",
        "health",
        "education",
        "violence",
        "moves",
    ] {
        let Ok(Answer::Numbers(bytes)) = game.ask("layer", json!({ "layer": layer, "level": "region" })) else {
            panic!("{layer}")
        };
        assert_eq!(bytes.len(), 3826 * 4, "{layer}");
        let values: Vec<f32> = bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
        assert!(values.iter().all(|value| value.is_finite()), "{layer}");
    }
}
