//! Two people in one world, through the same door that everybody uses.

use std::net::TcpListener;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sp_server::room::{AWAY, print_of};
use sp_server::{Host, Opening, http};
use sp_session::Session;

const ADMIN: &str = "the-secret-of-the-admin";

struct World {
    host: Arc<Host>,
    session: Arc<Session>,
    address: String,
    folder: tempfile::TempDir,
}

fn ask(session: &Arc<Session>, name: &str, question: Value) -> Value {
    serde_json::from_slice(&session.ask(name, question).unwrap().into_bytes()).unwrap()
}

fn day(text: &str) -> i32 {
    text.parse::<sp_core::Date>().unwrap().days()
}

fn character(session: &Arc<Session>, country: u32, given: &str, office: Option<&str>) -> Value {
    let one = ask(session, "invent", json!({ "country": country, "number": 7, "female": true }));
    let towns = ask(session, "towns", json!({ "kind": "country", "id": country, "sort": "people", "limit": 1 }));
    let region = towns["rows"][0]["place"]["id"].clone();
    let towns = ask(session, "towns", json!({ "kind": "region", "id": region, "sort": "people", "limit": 1 }));
    json!({ "given": given, "family": "Prado", "female": true, "birth": day("1975-04-02"), "town": towns["rows"][0]["place"]["id"],
        "traits": one["traits"], "mortal": true, "office": office })
}

fn open() -> World {
    let folder = tempfile::tempdir().unwrap();
    let session = Arc::new(Session::new(folder.path().to_path_buf()));
    ask(&session, "create", json!({ "seed": "shared", "start": day("2027-01-10"), "player": null }));
    let opening = Opening {
        name: "Terça do poder".into(),
        code: "floresta-azul".into(),
        admin: ADMIN.into(),
        most: 3,
        host: "host".into(),
    };
    let host = Host::new(session.clone(), folder.path().join("room.json"), opening).unwrap();
    // The days pass only when the test asks for them.
    host.hear(&question("/order", ADMIN, &json!({ "do": "pause", "on": true })), [127, 0, 0, 1].into()).unwrap();
    let address = host.serve(TcpListener::bind("127.0.0.1:0").unwrap()).unwrap().to_string();
    World { host, session, address, folder }
}

fn question(path: &str, token: &str, body: &Value) -> http::Question {
    http::Question { path: path.into(), token: token.into(), body: body.to_string().into_bytes() }
}

impl World {
    fn send(&self, path: &str, token: &str, body: Value) -> (u16, Value) {
        let (status, body) = http::ask(&self.address, path, token, body.to_string().as_bytes()).unwrap();
        (status, serde_json::from_slice(&body).unwrap_or_else(|_| json!(String::from_utf8_lossy(&body))))
    }

    fn join(&self, name: &str, country: u32) -> String {
        let one = character(&self.session, country, name, Some("head"));
        let (status, told) = self.send("/join", "", json!({ "code": "floresta-azul", "name": name, "character": one }));
        assert_eq!(status, 200, "{told}");
        told["token"].as_str().unwrap().to_owned()
    }

    fn country(&self, code: &str) -> u32 {
        let (_, data) = self.send("/ask/data", "", json!({}));
        let _ = data;
        let all = ask(&self.session, "data", json!({}));
        all["countries"].as_array().unwrap().iter().position(|one| one["code"] == code).unwrap() as u32
    }
}

#[test]
fn two_people_play_talk_and_agree() {
    let world = open();
    let (brazil, india) = (world.country("BR"), world.country("IN"));
    let (status, hello) = world.send("/hello", "", json!({}));
    assert_eq!((status, &hello["world"], &hello["people"]), (200, &json!("Terça do poder"), &json!(1)));
    let (ana, ravi) = (world.join("ana_lagos", brazil), world.join("ravi_k", india));

    // Each one is somebody else in the same world.
    let me = |token: &str| world.send("/ask/person", token, json!({ "id": null })).1;
    assert_eq!((&me(&ana)["country"]["id"], &me(&ravi)["country"]["id"]), (&json!(brazil), &json!(india)));
    let (_, room) = world.send("/room", &ana, json!({}));
    let names: Vec<&str> = room["people"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["host", "ana_lagos", "ravi_k"]);
    assert_eq!(room["people"][1]["governs"], json!(brazil));

    // What one decides, the other one sees, and cannot undo.
    let plan = json!({ "custom": "campaign", "level": 91 });
    assert!(world.send("/ask/custom", &ana, plan.clone()).1["event"].is_u64());
    let seen = world.send("/ask/culture", &ravi, json!({ "country": brazil })).1;
    assert_eq!((&seen["tourism"]["campaign"], &seen["mine"]), (&json!(91), &json!(false)));

    // Words arrive clean, and a treaty needs both.
    assert_eq!(world.send("/do", &ravi, json!({ "do": "say", "text": " fecho o acordo\u{202e} \n hoje " })).0, 200);
    let (_, room) = world.send("/room", &ana, json!({}));
    assert_eq!(room["lines"][0]["text"], "fecho o acordo hoje");
    assert_eq!(world.send("/do", &ravi, json!({ "do": "propose", "to": 1, "treaty": 1, "text": "sem tarifa" })).0, 200);
    let (_, room) = world.send("/room", &ana, json!({}));
    let number = room["offers"][0]["number"].clone();
    // Who proposed cannot also accept.
    assert_eq!(world.send("/do", &ravi, json!({ "do": "answer", "number": number, "yes": true })).0, 404);
    assert_eq!(world.send("/do", &ana, json!({ "do": "answer", "number": number, "yes": true })), (200, json!({})));
    let tie = world.send("/ask/tie", &ana, json!({ "country": brazil, "other": india })).1;
    assert!(tie.to_string().contains("\"kind\":1"), "{tie}");

    // The pace changes when more than half of who is here wants it.
    assert_eq!(world.send("/do", &ana, json!({ "do": "pace", "pace": 5 })).0, 200);
    assert_eq!(world.send("/room", &ana, json!({})).1["pace"], json!(1));
    world.send("/do", &ravi, json!({ "do": "pace", "pace": 5 }));
    assert_eq!(world.send("/room", &ana, json!({})).1["pace"], json!(5));

    // Days pass with everybody away, and who comes back finds the same seat.
    world.host.see_who_is_here(Instant::now() + AWAY + Duration::from_secs(1));
    let (_, room) = world.send("/room", ADMIN, json!({}));
    assert_eq!(room["people"][2]["away"], json!(true));
    for _ in 0..40 {
        world.host.live().unwrap();
    }
    assert_eq!(world.send("/hello", "", json!({})).1["day"], json!(day("2027-01-10") + 40));
    assert_eq!(me(&ana)["country"]["id"], json!(brazil));

    // The server stops and opens again: the same people, the same world, and nobody's secret in the files.
    let print = world.session.with_world(|world| world.fingerprint()).unwrap();
    ask(&world.session, "save", json!({}));
    let id = ask(&world.session, "pulse", json!({}))["id"].clone();
    world.host.stop(world.address.parse().unwrap());
    ask(&world.session, "close", json!({}));
    let kept = std::fs::read_to_string(world.folder.path().join("room.json")).unwrap();
    assert!(!kept.contains(&ana) && kept.contains(&print_of(&ana)) && !kept.contains("floresta-azul"));
    let session = Arc::new(Session::new(world.folder.path().to_path_buf()));
    ask(&session, "open", json!({ "id": id }));
    assert_eq!(session.with_world(|world| world.fingerprint()).unwrap(), print);
    let opening = Opening {
        name: "Terça do poder".into(),
        code: "floresta-azul".into(),
        admin: "another-secret".into(),
        most: 3,
        host: "host".into(),
    };
    let again = Host::new(session, world.folder.path().join("room.json"), opening).unwrap();
    let answer = again.hear(&question("/room", &ravi, &json!({})), [127, 0, 0, 1].into()).unwrap();
    assert!(String::from_utf8(answer).unwrap().contains("ravi_k"));
}

#[test]
fn a_stranger_and_a_bad_guest_are_refused() {
    let world = open();
    let brazil = world.country("BR");
    let one = character(&world.session, brazil, "Ana", Some("head"));
    let join = |code: &str, name: &str| json!({ "code": code, "name": name, "character": one });
    // Without the word, without a secret, or with a name that hides something.
    assert_eq!(world.send("/ask/pulse", "", json!({})).0, 401);
    assert_eq!(world.send("/ask/pulse", "not-a-secret", json!({})).0, 401);
    assert_eq!(world.send("/join", "", join("floresta", "ana")).0, 403);
    assert_eq!(world.send("/join", "", join("floresta-azul", "a b")).0, 400);
    assert_eq!(world.send("/join", "", join("floresta-azul", "host")), (409, json!("taken")));
    let ana = world.join("ana_lagos", brazil);
    let bia = world.join("bia_rio", world.country("PT"));
    // It is full now.
    assert_eq!(world.send("/join", "", join("floresta-azul", "caio")), (409, json!("full")));

    // What belongs to who hosts is not for guests, whatever it is called.
    for name in ["shape", "clock", "create", "delete", "save", "../ask/clock", "past", ""] {
        let (status, _) = world.send(&format!("/ask/{name}"), &ana, json!({}));
        assert!(matches!(status, 403 | 404), "{name}: {status}");
    }
    assert_eq!(world.send("/order", &ana, json!({ "do": "ban", "member": 2, "on": true })).0, 403);
    assert_eq!(world.send("/do", &ana, json!({ "do": "say", "text": "\u{200b}\u{200b}" })).0, 400);
    assert_eq!(world.send("/do", &ana, json!({ "do": "dance" })).0, 400);
    // An action of another office is refused by the same rules of a game alone.
    let refused = world.send("/ask/act", &bia, json!({ "act": "nothing" }));
    assert_eq!(refused.0, 400);

    // Whoever hosts can quiet somebody, erase a line and close the door to them.
    world.send("/do", &bia, json!({ "do": "say", "text": "compre aqui" }));
    let line = world.send("/room", &ana, json!({})).1["lines"][0]["number"].clone();
    assert_eq!(world.send("/order", ADMIN, json!({ "do": "erase", "line": line })).0, 200);
    assert_eq!(world.send("/order", ADMIN, json!({ "do": "mute", "member": 2, "on": true })).0, 200);
    assert_eq!(world.send("/do", &bia, json!({ "do": "say", "text": "oi" })), (403, json!("muted")));
    assert_eq!(world.send("/room", &ana, json!({})).1["lines"], json!([]));
    assert_eq!(world.send("/order", ADMIN, json!({ "do": "ban", "member": 2, "on": true })).0, 200);
    assert_eq!(world.send("/room", &bia, json!({})).0, 401);
    // Nobody closes the door to who hosts.
    assert_eq!(world.send("/order", ADMIN, json!({ "do": "ban", "member": 0, "on": true })).0, 400);

    // Trying words again and again ends in a wall.
    let tries: Vec<u16> = (0..30).map(|_| world.send("/join", "", join("nada", "caio")).0).collect();
    assert!(tries.contains(&429), "{tries:?}");

    // What is not a question does not stop the server.
    use std::io::{Read, Write};
    for bytes in [
        &b"GET / HTTP/1.1\r\n\r\n"[..],
        b"POST /hello HTTP/1.1\r\nContent-Length: 99999999\r\n\r\n",
        b"\x00\xff\xfe",
        &[b'a'; 20_000],
    ] {
        let mut stream = std::net::TcpStream::connect(&world.address).unwrap();
        let _ = stream.write_all(bytes);
        let _ = stream.shutdown(std::net::Shutdown::Write);
        let mut answer = Vec::new();
        let _ = stream.read_to_end(&mut answer);
    }
    assert_eq!(world.send("/room", &ana, json!({})).0, 200);

    // A copy is another game of the same folder, and only the last ones are kept.
    let games = || ask(&world.session, "games", json!({})).as_array().unwrap().len();
    let before = games();
    for _ in 0..9 {
        assert_eq!(world.send("/order", ADMIN, json!({ "do": "copy" })).0, 200);
    }
    assert_eq!(games(), before + 7);
}

#[test]
fn friends_have_roles_secrets_and_a_shelf() {
    let world = open();
    let (ana, bia) = (world.join("ana", world.country("BR")), world.join("bia", world.country("US")));
    let deed = |token: &str, body: Value| world.send("/do", token, body);
    assert_eq!(deed(&ana, json!({ "do": "role", "role": 3 })).0, 200);
    assert_eq!(deed(&ana, json!({ "do": "role", "role": 9 })).0, 400);
    assert_eq!(deed(&bia, json!({ "do": "key", "key": "AbC123+/=" })).0, 200);
    let me = world.send("/room", &bia, json!({})).1["me"].as_u64().unwrap();
    assert_eq!(deed(&ana, json!({ "do": "whisper", "to": me, "sealed": "c2VjcmV0" })).0, 200);
    let seen = world.send("/room", &bia, json!({})).1;
    assert_eq!(seen["notes"][0]["sealed"], "c2VjcmV0");
    // Who hosts is somebody else: nothing between two people is in their answer.
    assert_eq!(world.send("/room", ADMIN, json!({})).1["notes"], json!([]));

    let text =
        json!({ "format": 1, "name": "Rio seco", "seed": "a", "start": "2026-01-01", "base": "today" }).to_string();
    assert_eq!(deed(&ana, json!({ "do": "show", "text": text })).0, 200);
    assert_eq!(deed(&ana, json!({ "do": "show", "text": "{}" })).0, 400);
    let number = world.send("/room", &bia, json!({})).1["shelf"][0]["number"].as_u64().unwrap();
    assert_eq!(deed(&bia, json!({ "do": "like", "number": number, "on": true })).0, 200);
    assert_eq!(deed(&ana, json!({ "do": "like", "number": number, "on": true })).0, 404, "nobody likes their own");
    assert_eq!(world.send("/room", &ana, json!({})).1["shelf"][0]["likes"], 1);
    assert_eq!(world.send(&format!("/shelf/{number}"), &bia, json!({})).1["name"], "Rio seco");
    for token in [bia.as_str(), ADMIN] {
        assert_eq!(deed(token, json!({ "do": "report", "number": number })).0, 200);
    }
    assert_eq!(world.send(&format!("/shelf/{number}"), &bia, json!({})).0, 200, "two are not enough");
}
