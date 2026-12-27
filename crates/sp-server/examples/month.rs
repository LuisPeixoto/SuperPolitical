//! What thirty days of a shared world are, without waiting for them: at a day every twenty minutes, 2,160 days of a scenario with people who come and go.
//!
//!     cargo run --release -p sp-server --example month -- <empty folder> [days]

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sp_server::room::AWAY;
use sp_server::{Host, Opening, http};
use sp_session::Session;

const SCENE: &str = r#"{ "format": 1, "name": "Long run", "seed": "LONG", "start": "2030-01-01", "base": "today",
  "changes": [{ "change": "bloc", "country": "CL", "bloc": 4, "joins": true }, { "change": "border", "region": "BR/Acre", "country": "BO" }],
  "goals": [{ "kind": "bloc", "country": "CL", "bloc": 4, "years": 3, "main": true }] }"#;

fn main() {
    let mut words = std::env::args().skip(1);
    let folder = std::path::PathBuf::from(words.next().expect("say an empty folder"));
    let days: u32 = words.next().and_then(|word| word.parse().ok()).unwrap_or(2_160);
    let session = Arc::new(Session::new(folder.clone()));
    let ask = |name: &str, question: Value| -> Value {
        serde_json::from_slice(&session.ask(name, question).unwrap().into_bytes()).unwrap()
    };
    let scenario = ask("saveScenario", json!({ "text": SCENE }))["id"].clone();
    ask("create", json!({ "seed": "x", "start": 0, "player": null, "scenario": scenario }));
    let opening = Opening {
        name: "Long run".into(),
        code: "long-run".into(),
        admin: "admin".into(),
        most: 4,
        host: "host".into(),
    };
    let host = Host::new(session.clone(), folder.join("room.json"), opening).unwrap();
    let say = |path: &str, token: &str, body: Value| -> Result<Value, String> {
        let question = http::Question { path: path.into(), token: token.into(), body: body.to_string().into_bytes() };
        host.hear(&question, [127, 0, 0, 1].into())
            .map(|bytes| serde_json::from_slice(&bytes).unwrap_or_default())
            .map_err(|(status, why)| format!("{status}: {why}"))
    };
    let countries = ask("data", json!({}))["countries"].clone();
    let mut tokens = Vec::new();
    for (name, code) in [("ana_lagos", "NG"), ("ravi_k", "IN")] {
        let id = countries.as_array().unwrap().iter().position(|one| one["code"] == code).unwrap();
        let one = ask("invent", json!({ "country": id, "number": 3, "female": null }));
        let character = json!({ "given": one["given"], "family": one["family"], "female": one["female"], "birth": 4_000, "town": countries[id]["towns"][0],
            "traits": one["traits"], "mortal": true, "office": "head" });
        let told = say("/join", "", json!({ "code": "long-run", "name": name, "character": character })).unwrap();
        tokens.push((told["token"].as_str().unwrap().to_owned(), id));
    }
    let begin = Instant::now();
    let mut slowest = Duration::ZERO;
    let (mut asked, mut refused) = (0, 0);
    for day in 1..=days {
        let one = Instant::now();
        // Each one plays some weeks and disappears for others, as people do.
        let here: Vec<&(String, usize)> =
            tokens.iter().enumerate().filter(|(at, _)| (day / 40 + *at as u32) % 3 != 0).map(|(_, one)| one).collect();
        for (token, country) in &here {
            for (name, question) in [
                ("economy", json!({ "country": country })),
                ("culture", json!({ "country": country })),
                ("custom", json!({ "custom": "campaign", "level": day % 100 })),
            ] {
                asked += 1;
                refused += u32::from(say(&format!("/ask/{name}"), token, question).is_err());
            }
        }
        host.see_who_is_here(if here.is_empty() { Instant::now() + AWAY * 2 } else { Instant::now() });
        host.live().unwrap();
        if day % 72 == 0 {
            host.copy().unwrap();
        }
        slowest = slowest.max(one.elapsed());
    }
    let faults = session.with_world(|world| world.verify()).unwrap();
    let print = session.with_world(|world| world.fingerprint()).unwrap();
    let size: u64 = std::fs::read_dir(&folder)
        .unwrap()
        .flatten()
        .filter_map(|file| file.metadata().ok())
        .map(|file| file.len())
        .sum();
    println!(
        "{days} days in {:.0} s, slowest {:.0} ms with its questions. {asked} questions, {refused} refused. {} MB in the folder.",
        begin.elapsed().as_secs_f64(),
        slowest.as_secs_f64() * 1000.0,
        size / 1_000_000
    );
    println!("faults: {faults:?}, goals: {}", ask("quest", json!({}))["aims"][0]["done"]);
    println!("people: {}", say("/room", "admin", json!({})).unwrap()["people"].as_array().unwrap().len());
    println!("fingerprint {print}");
    assert!(faults.is_empty());
}
