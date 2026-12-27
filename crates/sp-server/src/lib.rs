//! One world for several people (MOD-07). It is the same engine of a game alone, without a window: every question and every action goes through the same
//! rules, with the life of who asks in the place of who plays. Whoever is away for long leaves their country to the world.
//!
//! There are no passwords. A word lets people in, and each one gets a secret that only they keep: here is only its print. What two people write to
//! each other is sealed in their computers and this server cannot read it. Everything else is not encrypted, so a server on the internet needs a tunnel in front of it (docs/hosting-guide.md).

pub mod http;
pub mod room;
pub mod table;

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::Place;
use sp_engine::seats::{MOST_SEATS, Pact};
use sp_session::Session;

use room::{Member, PACES, Presence, ROLES, Room, is_name, print_of};

/// What somebody in a shared world can ask of the engine. What is not here belongs to who hosts the world, or would make everybody wait.
const OPEN: &[&str] = &[
    "contract",
    "data",
    "map",
    "places",
    "town",
    "cities",
    "names",
    "layer",
    "invent",
    "pulse",
    "place",
    "towns",
    "compare",
    "person",
    "events",
    "event",
    "series",
    "summary",
    "economy",
    "budget",
    "bank",
    "trade",
    "companies",
    "society",
    "services",
    "safety",
    "migration",
    "indicator",
    "rules",
    "government",
    "bill",
    "preview",
    "works",
    "office",
    "locals",
    "decisions",
    "month",
    "act",
    "report",
    "electionRules",
    "vote",
    "electorate",
    "career",
    "campaign",
    "movements",
    "step",
    "worldRules",
    "relations",
    "tie",
    "negotiation",
    "organizations",
    "forces",
    "conflicts",
    "conflict",
    "energy",
    "changes",
    "workRules",
    "life",
    "work",
    "legacy",
    "liveOn",
    "story",
    "circle",
    "bond",
    "doors",
    "matters",
    "street",
    "charter",
    "rule",
    "biography",
    "calling",
    "back",
    "warroom",
    "command",
    "planet",
    "decideFar",
    "public",
    "rehearse",
    "ages",
    "supply",
    "families",
    "provide",
    "plots",
    "account",
    "tale",
    "institutionRules",
    "justice",
    "media",
    "network",
    "postPreview",
    "lobby",
    "agencies",
    "intelligence",
    "plan",
    "measure",
    "horizonRules",
    "science",
    "environment",
    "outbreak",
    "market",
    "asset",
    "firm",
    "posting",
    "advisers",
    "advise",
    "askAdviser",
    "culture",
    "custom",
    "planAhead",
    "venture",
    "deal",
    "search",
    "quest",
    "pastDays",
];
/// More connections than this at once are not answered.
const MOST_CONNECTIONS: usize = 96;
const COPIES: usize = 7;

pub struct Host {
    session: Arc<Session>,
    /// Where the room is kept, beside the game.
    file: PathBuf,
    room: Mutex<Room>,
    here: Mutex<Presence>,
    busy: AtomicUsize,
    closing: AtomicBool,
}

/// How a world is opened to others.
pub struct Opening {
    pub name: String,
    /// The word that lets people in.
    pub code: String,
    pub admin: String,
    pub most: usize,
    /// How whoever hosts is called, when they play too.
    pub host: String,
}

fn hold<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A secret that nobody can guess.
pub fn secret() -> Result<String, String> {
    let mut bytes = [0; 24];
    getrandom::fill(&mut bytes).map_err(|why| format!("This system has no luck to give: {why}."))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Join {
    code: String,
    name: String,
    character: Value,
    #[serde(default)]
    role: u8,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase", deny_unknown_fields)]
enum Deed {
    Say {
        text: String,
    },
    Pace {
        pace: usize,
    },
    Propose {
        to: usize,
        treaty: u8,
        text: String,
    },
    Answer {
        number: u64,
        yes: bool,
    },
    Role {
        role: u8,
    },
    Key {
        key: String,
    },
    Whisper {
        to: usize,
        sealed: String,
    },
    /// Leaves a scenario on the shelf, with its whole text.
    Show {
        text: String,
    },
    Like {
        number: u64,
        on: bool,
    },
    Report {
        number: u64,
    },
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase", deny_unknown_fields)]
enum Order {
    Mute {
        member: usize,
        on: bool,
    },
    Ban {
        member: usize,
        on: bool,
    },
    Erase {
        line: u64,
    },
    Pause {
        on: bool,
    },
    Pace {
        pace: usize,
    },
    Copy,
    Code {
        code: String,
    },
    /// Takes something off the shelf, or lets it stay after it was reported.
    Shelf {
        number: u64,
        stays: bool,
    },
}

type Reply = Result<Vec<u8>, (u16, String)>;

fn refuse<T>(status: u16, why: &str) -> Result<T, (u16, String)> {
    Err((status, why.into()))
}

fn told(value: &Value) -> Reply {
    Ok(value.to_string().into_bytes())
}

fn parsed<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, (u16, String)> {
    serde_json::from_slice(body).map_err(|why| (400, format!("This was not understood: {why}.")))
}

impl Host {
    /// Opens the game that a session already has. A world that was open before keeps its people.
    pub fn new(session: Arc<Session>, file: PathBuf, opening: Opening) -> Result<Arc<Self>, String> {
        let name = room::plain(&opening.name, 40).ok_or("Give the world a name.")?;
        if opening.code.chars().count() < 6 {
            return Err("The word that lets people in needs at least six letters.".into());
        }
        let kept = match std::fs::read(&file) {
            Ok(bytes) => {
                serde_json::from_slice(&bytes).map_err(|why| format!("The list of people is damaged: {why}."))?
            }
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Room { pace: 1, ..Room::default() },
            Err(why) => return Err(format!("The list of people could not be read: {why}.")),
        };
        let host = opening.host;
        session.with_world(|world| world.share(&host))?;
        let mut room = Room {
            name,
            code: print_of(&opening.code),
            admin: print_of(&opening.admin),
            most: opening.most.clamp(1, MOST_SEATS),
            ..kept
        };
        if room.members.is_empty() {
            // The first seat is of whoever hosts. Their secret is the one of the administrator.
            room.members.push(Member {
                name: host,
                secret: room.admin.clone(),
                seat: 0,
                muted: false,
                banned: false,
                role: 0,
                key: String::new(),
            });
        } else {
            room.members[0].secret.clone_from(&room.admin);
        }
        let seats = session.with_world(|world| world.seen().len())?;
        if room.members.iter().any(|one| one.seat >= seats) {
            return Err("The list of people is not the one of this game.".into());
        }
        let host = Arc::new(Self {
            session,
            file,
            room: Mutex::new(room),
            here: Mutex::default(),
            busy: AtomicUsize::new(0),
            closing: AtomicBool::new(false),
        });
        host.keep()?;
        Ok(host)
    }

    fn keep(&self) -> Result<(), String> {
        // The room stays held until the file is in its place: two people who do something at once would write over the same part.
        let room = hold(&self.room);
        let text = serde_json::to_vec_pretty(&*room).map_err(|why| why.to_string())?;
        let part = self.file.with_extension("part");
        std::fs::write(&part, text)
            .and_then(|()| std::fs::rename(&part, &self.file))
            .map_err(|why| format!("The list of people could not be saved: {why}."))
    }

    /// Answers whoever comes until it is told to stop. The address says where it listens.
    pub fn serve(self: &Arc<Self>, listener: TcpListener) -> Result<SocketAddr, String> {
        let address = listener.local_addr().map_err(|why| why.to_string())?;
        let host = self.clone();
        let doors = move || {
            for stream in listener.incoming().flatten() {
                if host.closing.load(Ordering::Relaxed) {
                    return;
                }
                if host.busy.fetch_add(1, Ordering::Relaxed) >= MOST_CONNECTIONS {
                    host.busy.fetch_sub(1, Ordering::Relaxed);
                    continue;
                }
                let one = host.clone();
                let began = std::thread::Builder::new().name("guest".into()).spawn(move || {
                    one.meet(&stream);
                    one.busy.fetch_sub(1, Ordering::Relaxed);
                });
                if began.is_err() {
                    host.busy.fetch_sub(1, Ordering::Relaxed);
                }
            }
        };
        std::thread::Builder::new().name("doors".into()).spawn(doors).map_err(|why| why.to_string())?;
        let host = self.clone();
        std::thread::Builder::new().name("time".into()).spawn(move || host.pass()).map_err(|why| why.to_string())?;
        Ok(address)
    }

    pub fn stop(&self, address: SocketAddr) {
        self.closing.store(true, Ordering::Relaxed);
        // The door is waiting for somebody: this is who comes.
        let _ =
            TcpStream::connect_timeout(&SocketAddr::new([127, 0, 0, 1].into(), address.port()), Duration::from_secs(1));
        let _ = self.keep();
    }

    fn meet(self: &Arc<Self>, stream: &TcpStream) {
        let Some(question) = http::read(stream) else { return };
        let from = stream.peer_addr().map_or([0, 0, 0, 0].into(), |address| address.ip());
        match self.hear(&question, from) {
            Ok(body) => http::answer(stream, 200, &body),
            Err((status, why)) => http::answer(stream, status, why.as_bytes()),
        }
    }

    pub fn hear(self: &Arc<Self>, question: &http::Question, from: std::net::IpAddr) -> Reply {
        let now = Instant::now();
        let member = hold(&self.room).who(&question.token);
        let Some(member) = member else {
            // Whoever has no secret can only knock, and not many times.
            if !hold(&self.here).knock(from, now) {
                return refuse(429, "Too many tries. Wait a little.");
            }
            return match question.path.as_str() {
                "/hello" => self.hello(),
                "/join" => self.join(parsed(&question.body)?),
                _ => refuse(401, "Enter the world first."),
            };
        };
        // Whoever hosts can only make their own computer wait.
        if !hold(&self.here).ask(member, now) && member != 0 {
            return refuse(429, "Too many questions. Wait a little.");
        }
        let seat = hold(&self.room).members[member].seat;
        if let Some(name) = question.path.strip_prefix("/ask/") {
            if !OPEN.contains(&name) {
                return refuse(403, "This belongs to who hosts the world.");
            }
            let arguments = if question.body.is_empty() { json!({}) } else { parsed(&question.body)? };
            let answer = self.session.ask_as(seat, name, arguments).map_err(|why| (400, why))?.into_bytes();
            return if name == "pulse" { self.pulse(seat, &answer) } else { Ok(answer) };
        }
        if let Some(number) = question.path.strip_prefix("/shelf/").and_then(|number| number.parse::<u64>().ok()) {
            let room = hold(&self.room);
            let shown = room.shelf.iter().find(|one| one.number == number && (!one.hidden() || member == 0));
            return shown.map_or_else(|| refuse(404, "gone"), |one| Ok(one.text.clone().into_bytes()));
        }
        match question.path.as_str() {
            "/hello" => self.hello(),
            "/room" => self.look(member, now),
            "/do" => self.act(member, parsed(&question.body)?, now),
            "/order" => {
                if !hold(&self.room).is_admin(&question.token) {
                    return refuse(403, "This belongs to who hosts the world.");
                }
                self.order(parsed(&question.body)?)
            }
            _ => refuse(404, "There is nothing here."),
        }
    }

    /// The pulse of the world as a guest needs it: the time is of everybody, and nobody moves it alone.
    fn pulse(&self, seat: usize, answer: &[u8]) -> Reply {
        let mut pulse: Value = serde_json::from_slice(answer).map_err(|why| (500, why.to_string()))?;
        let plays = self.session.with_world(|world| world.seen().get(seat).is_some_and(|one| one.person.is_some()));
        let room = hold(&self.room);
        pulse["mode"] = json!(if plays.unwrap_or(false) { "career" } else { "observer" });
        pulse["shared"] = json!({ "world": room.name, "seconds": PACES[room.pace], "paused": room.paused });
        (pulse["speed"], pulse["advancing"], pulse["stoppedBy"]) = (json!(0), json!(false), Value::Null);
        told(&pulse)
    }

    fn day(&self) -> i32 {
        self.session.with_world(|world| world.today().days()).unwrap_or_default()
    }

    /// What anybody can know of a world before entering.
    fn hello(&self) -> Reply {
        let day = self.day();
        let room = hold(&self.room);
        told(
            &json!({ "world": room.name, "day": day, "people": room.members.iter().filter(|one| !one.banned).count(), "most": room.most, "contract": sp_session::CONTRACT, "seconds": PACES[room.pace], "paused": room.paused }),
        )
    }

    fn join(&self, join: Join) -> Reply {
        {
            let room = hold(&self.room);
            if !room::same(&room.code, &print_of(&join.code)) {
                return refuse(403, "This is not the word of this world.");
            }
            if !is_name(&join.name) {
                return refuse(400, "name");
            }
            if room.is_taken(&join.name) {
                return refuse(409, "taken");
            }
            if room.members.iter().filter(|one| !one.banned).count() >= room.most {
                return refuse(409, "full");
            }
        }
        let secret = secret().map_err(|why| (500, why))?;
        let seat = self.session.welcome(&join.name, join.character).map_err(|why| (409, why))?;
        let mut room = hold(&self.room);
        // Somebody could have taken the name while the world made room for this one.
        let name = if room.is_taken(&join.name) { format!("{}_{seat}", join.name) } else { join.name };
        room.members.push(Member {
            name: name.clone(),
            secret: print_of(&secret),
            seat,
            muted: false,
            banned: false,
            role: join.role.min(ROLES - 1),
            key: String::new(),
        });
        drop(room);
        // Who arrives is not something that can be lived again from an older save.
        self.session.ask("save", json!({})).map_err(|why| (500, why))?;
        self.keep().map_err(|why| (500, why))?;
        told(&json!({ "token": secret, "seat": seat, "name": name }))
    }

    /// The people, the talk and the proposals, as one of them sees them.
    fn look(&self, member: usize, now: Instant) -> Reply {
        let seen = self.session.with_world(|world| {
            let geography = world.geography();
            let all: Vec<Value> = world
                .seen()
                .into_iter()
                .map(|one| {
                    let place = one.office.as_ref().and_then(|(_, place)| match *place {
                        Place::Country(id) => Some((geography.country(id).name.clone(), geography.country(id).name_pt.clone())),
                        Place::Region(id) => Some((geography.regions[id.index()].name.clone(), geography.regions[id.index()].name.clone())),
                        Place::Municipality(id) => {
                            let name = geography.municipalities.names[id.index()].clone();
                            Some((name.clone(), name))
                        }
                        _ => None,
                    });
                    json!({
                        "person": one.person.map(|person| sp_session::card_of(world, person)), "office": one.office.as_ref().map(|(office, _)| office),
                        "place": place.map(|(name, name_pt)| json!({ "name": name, "namePt": name_pt })), "country": one.country.map(|country| country.0),
                        "governs": one.office.as_ref().and_then(|(_, place)| match *place { Place::Country(id) => Some(id.0), _ => None }), "away": one.away,
                    })
                })
                .collect();
            (world.today().days(), all)
        });
        let (day, seats) = seen.map_err(|why| (500, why))?;
        let here = hold(&self.here);
        let room = hold(&self.room);
        let people: Vec<Value> = room
            .members
            .iter()
            .enumerate()
            .filter(|(_, one)| !one.banned)
            .map(|(at, one)| {
                let mut line = seats.get(one.seat).cloned().unwrap_or(json!({}));
                line["member"] = json!(at);
                line["name"] = json!(one.name);
                line["here"] = json!(here.is_here(at, now));
                line["muted"] = json!(one.muted);
                line["role"] = json!(one.role);
                line["key"] = json!(one.key);
                line
            })
            .collect();
        let present = (0..room.members.len()).filter(|&at| here.is_here(at, now)).count();
        let mut votes = vec![0; PACES.len()];
        here.votes.values().for_each(|&pace| votes[pace] += 1);
        told(&json!({
            "world": room.name, "day": day, "me": member, "host": member == 0, "people": people, "most": room.most, "paused": room.paused,
            "pace": room.pace, "paces": PACES, "votes": votes, "mine": here.votes.get(&member), "here": present,
            "notes": room.notes.iter().filter(|one| one.from == member || one.to == member).collect::<Vec<_>>(),
            "shelf": room.shelf.iter().filter(|one| !one.hidden() || member == 0 || one.by == member).map(|one| json!({
                "number": one.number, "by": one.by, "name": one.name, "story": one.story, "scenes": one.scenes, "likes": one.likes.len(), "liked": one.likes.contains(&member),
                "reported": one.reports.contains(&member), "hidden": one.hidden(), "reports": if member == 0 { one.reports.len() } else { 0 },
            })).collect::<Vec<_>>(),
            "lines": room.lines, "offers": room.offers.iter().filter(|one| one.from == member || one.to == member).collect::<Vec<_>>(),
        }))
    }

    fn act(&self, member: usize, deed: Deed, now: Instant) -> Reply {
        let day = self.day();
        match deed {
            Deed::Say { text } => {
                if !hold(&self.here).say(member, now) {
                    return refuse(429, "slow");
                }
                let mut room = hold(&self.room);
                if room.members[member].muted {
                    return refuse(403, "muted");
                }
                if room.say(member, day, &text).is_none() {
                    return refuse(400, "text");
                }
            }
            Deed::Pace { pace } => {
                if pace >= PACES.len() {
                    return refuse(400, "pace");
                }
                let mut here = hold(&self.here);
                here.votes.insert(member, pace);
                let mut room = hold(&self.room);
                let present: Vec<usize> = (0..room.members.len()).filter(|&at| here.is_here(at, now)).collect();
                here.votes.retain(|at, _| present.contains(at));
                if let Some(chosen) = room.chosen_pace(&here.votes, present.len()) {
                    room.pace = chosen;
                    here.votes.clear();
                }
            }
            Deed::Propose { to, treaty, text } => {
                let mut room = hold(&self.room);
                if room.members[member].muted && !text.trim().is_empty() {
                    return refuse(403, "muted");
                }
                if room.propose(member, to, treaty, &text, day).is_none() {
                    return refuse(400, "offer");
                }
            }
            Deed::Role { role } => {
                if role >= ROLES {
                    return refuse(400, "role");
                }
                hold(&self.room).members[member].role = role;
            }
            Deed::Key { key } => {
                if !hold(&self.room).set_key(member, &key) {
                    return refuse(400, "text");
                }
            }
            Deed::Whisper { to, sealed } => {
                if !hold(&self.here).say(member, now) {
                    return refuse(429, "slow");
                }
                let mut room = hold(&self.room);
                if room.members[member].muted {
                    return refuse(403, "muted");
                }
                if room.whisper(member, to, day, &sealed).is_none() {
                    return refuse(400, "text");
                }
            }
            Deed::Show { text } => {
                // It is read here as any file of a stranger, so that nobody downloads what is not a scenario.
                let one = sp_engine::scenario::Scenario::read(&text).map_err(|why| (400, why))?;
                if let Some(fault) = one.scene_faults().first() {
                    return refuse(400, fault);
                }
                let mut room = hold(&self.room);
                if room.members[member].muted {
                    return refuse(403, "muted");
                }
                if room.show(member, &one.name, &one.story, one.scenes.len(), &text).is_none() {
                    return refuse(400, "shelf");
                }
            }
            Deed::Like { number, on } => {
                let mut room = hold(&self.room);
                let Some(one) = room.shelf.iter_mut().find(|one| one.number == number && one.by != member) else {
                    return refuse(404, "gone");
                };
                if on {
                    one.likes.insert(member)
                } else {
                    one.likes.remove(&member)
                };
            }
            Deed::Report { number } => {
                let mut room = hold(&self.room);
                let Some(one) = room.shelf.iter_mut().find(|one| one.number == number && one.by != member) else {
                    return refuse(404, "gone");
                };
                one.reports.insert(member);
            }
            Deed::Answer { number, yes } => return self.settle(member, number, yes),
        }
        self.keep().map_err(|why| (500, why))?;
        told(&json!({}))
    }

    /// Somebody accepts or refuses. A treaty is signed by the engine only after both said yes.
    fn settle(&self, member: usize, number: u64, yes: bool) -> Reply {
        let mut room = hold(&self.room);
        let own = |one: &room::Offer| one.number == number && (one.to == member || (one.from == member && !yes));
        let Some(at) = room.offers.iter().position(own) else { return refuse(404, "gone") };
        let offer = room.offers.remove(at);
        let (from, to) = (room.members[offer.from].seat, room.members[offer.to].seat);
        drop(room);
        let answer = if yes {
            self.session
                .with_world(|world| {
                    let with = world.seen().get(from).and_then(|one| match one.office.as_ref()?.1 {
                        Place::Country(country) => Some(country.0),
                        _ => None,
                    });
                    world.sit(to);
                    let done = with.map(|with| world.agree(&Pact::Sign { treaty: offer.treaty, with }));
                    world.sit(0);
                    done
                })
                .map_err(|why| (500, why))?
        } else {
            Some(Ok(sp_core::EventId(0)))
        };
        self.keep().map_err(|why| (500, why))?;
        match answer {
            Some(Ok(_)) => told(&json!({})),
            Some(Err(why)) => told(&json!({ "refused": why })),
            None => told(&json!({ "refused": "notYourPower" })),
        }
    }

    fn order(&self, order: Order) -> Reply {
        let mut room = hold(&self.room);
        let known = |room: &Room, member: usize| member > 0 && member < room.members.len();
        match order {
            Order::Mute { member, on } if known(&room, member) => room.members[member].muted = on,
            Order::Ban { member, on } if known(&room, member) => {
                room.members[member].banned = on;
                room.offers.retain(|one| one.from != member && one.to != member);
                hold(&self.here).forget(member);
            }
            Order::Erase { line } => room.lines.retain(|one| one.number != line),
            Order::Pause { on } => room.paused = on,
            Order::Pace { pace } if pace < PACES.len() => room.pace = pace,
            Order::Copy => {
                drop(room);
                self.copy().map_err(|why| (500, why))?;
                return told(&json!({}));
            }
            Order::Shelf { number, stays } => {
                if stays {
                    if let Some(one) = room.shelf.iter_mut().find(|one| one.number == number) {
                        one.cleared = true;
                    }
                } else {
                    room.shelf.retain(|one| one.number != number);
                }
            }
            Order::Code { code } if code.chars().count() >= 6 => room.code = print_of(&code),
            _ => return refuse(400, "This order is not right."),
        }
        drop(room);
        self.keep().map_err(|why| (500, why))?;
        told(&json!({}))
    }

    /// Another file with the world as it is now. Only the last ones are kept, and only the ones this server made are deleted.
    pub fn copy(&self) -> Result<(), String> {
        let ask = |name: &str, arguments: Value| -> Result<Value, String> {
            let bytes = self.session.ask(name, arguments)?.into_bytes();
            serde_json::from_slice(&bytes).map_err(|why| why.to_string())
        };
        let open = ask("pulse", json!({}))?;
        let made = ask("branch", json!({ "id": open["id"] }))?;
        let mut old = Vec::new();
        {
            let mut room = hold(&self.room);
            room.copies.extend(made.as_str().map(str::to_owned));
            while room.copies.len() > COPIES {
                old.extend(room.copies.pop_front());
            }
        }
        for id in old {
            // A copy that somebody already took away is not a problem.
            let _ = ask("delete", json!({ "id": id }));
        }
        self.keep()
    }

    /// One day after another, at the pace of the room, whether somebody is here or not.
    fn pass(self: &Arc<Self>) {
        let mut last = Instant::now();
        let mut copied = Instant::now();
        while !self.closing.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(250));
            let now = Instant::now();
            self.see_who_is_here(now);
            let (pace, paused) = {
                let room = hold(&self.room);
                (Duration::from_secs(u64::from(PACES[room.pace])), room.paused)
            };
            if copied.elapsed() > Duration::from_secs(24 * 3_600) {
                copied = now;
                if let Err(why) = self.copy() {
                    eprintln!("The copy of today failed: {why}");
                }
            }
            if paused || last.elapsed() < pace {
                continue;
            }
            last = now;
            if let Err(why) = self.live() {
                eprintln!("The world could not live a day: {why}");
            }
        }
    }

    /// One day of the world.
    pub fn live(&self) -> Result<(), String> {
        let before = self.day();
        self.session.ask("clock", json!({ "advance": "day" }))?;
        for _ in 0..1_200 {
            if self.day() > before {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let day = self.day();
        hold(&self.room).offers.retain(|one| one.until >= day);
        Ok(())
    }

    /// Tells the world who is away.
    pub fn see_who_is_here(&self, now: Instant) {
        let absent: Vec<(usize, bool)> = {
            let (here, room) = (hold(&self.here), hold(&self.room));
            room.members.iter().enumerate().map(|(at, one)| (one.seat, one.banned || !here.is_here(at, now))).collect()
        };
        let _ = self.session.with_world(|world| {
            let now: Vec<bool> = world.seen().iter().map(|one| one.away).collect();
            for &(seat, away) in &absent {
                if now.get(seat).is_some_and(|&before| before != away) {
                    world.set_away(seat, away);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_belongs_to_the_host_is_not_open() {
        for name in [
            "create",
            "open",
            "close",
            "save",
            "delete",
            "branch",
            "clock",
            "shape",
            "undo",
            "free",
            "past",
            "games",
            "copies",
            "check",
            "saveScenario",
            "scenario",
            "scenarios",
            "beginForecast",
            "tryScenario",
        ] {
            assert!(!OPEN.contains(&name), "{name}");
        }
        let one = secret().unwrap();
        assert!(one.len() == 48 && one != secret().unwrap());
    }
}
