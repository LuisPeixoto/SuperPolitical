//! The side of a player: which shared worlds they know, which one they are in, and the one they host. The window and the server of the tests use it in
//! the same way. While somebody is in a shared world, every question of the interface goes there and not to the engine of this computer.

use std::net::{SocketAddr, TcpListener, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sp_session::Session;

use crate::{Host, Opening, http, secret};

/// The door of a world that is hosted from the game.
const PORT: u16 = 7_788;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Known {
    address: String,
    world: String,
    name: String,
    /// It is only here and never goes to the interface.
    token: String,
}

struct Hosting {
    host: Arc<Host>,
    address: SocketAddr,
    /// The game that is open to the others.
    game: String,
}

pub struct Table {
    /// The file with the worlds this player knows.
    file: PathBuf,
    now: Mutex<Option<Known>>,
    hosting: Mutex<Option<Hosting>>,
}

#[derive(Deserialize)]
#[serde(tag = "table", rename_all = "camelCase", deny_unknown_fields)]
enum Wish {
    Worlds,
    Hello {
        address: String,
    },
    Join {
        address: String,
        code: String,
        name: String,
        character: Value,
        #[serde(default)]
        role: u8,
    },
    Enter {
        address: String,
    },
    Leave,
    Forget {
        address: String,
    },
    Room,
    /// The text of something of the shelf.
    Shelf {
        number: u64,
    },
    Do {
        deed: Value,
    },
    Order {
        order: Value,
    },
    /// Opens the game of this computer to others. `near` is anybody of the same network, and not only this computer.
    Host {
        name: String,
        code: String,
        most: usize,
        me: String,
        near: bool,
    },
    Close,
}

fn hold<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An address as people write it: a name or numbers, and the usual door when none is said.
fn address(text: &str) -> Result<String, String> {
    let text = text.trim().trim_start_matches("http://").trim_end_matches('/');
    let right = !text.is_empty()
        && text.len() <= 120
        && text.chars().all(|one| one.is_ascii_alphanumeric() || matches!(one, '.' | ':' | '-' | '[' | ']'));
    if !right {
        return Err("Write an address such as 192.168.0.12:7788.".into());
    }
    let has_port =
        text.rsplit_once(':').is_some_and(|(before, port)| port.parse::<u16>().is_ok() && !before.is_empty());
    Ok(if has_port { text.into() } else { format!("{text}:{PORT}") })
}

fn value(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap_or(Value::Null)
}

impl Table {
    pub fn new(home: PathBuf) -> Self {
        Self { file: home.join("worlds.json"), now: Mutex::default(), hosting: Mutex::default() }
    }

    fn known(&self) -> Vec<Known> {
        std::fs::read(&self.file).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    fn keep(&self, all: &[Known]) -> Result<(), String> {
        let failed = |why: std::io::Error| format!("The list of worlds could not be saved: {why}.");
        if let Some(folder) = self.file.parent() {
            std::fs::create_dir_all(folder).map_err(failed)?;
        }
        let part = self.file.with_extension("part");
        std::fs::write(&part, serde_json::to_vec_pretty(all).map_err(|why| why.to_string())?).map_err(failed)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // The secrets are only for who owns them.
            std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o600)).map_err(failed)?;
        }
        std::fs::rename(&part, &self.file).map_err(failed)
    }

    /// Whether the questions go to another computer.
    pub fn is_away(&self) -> bool {
        hold(&self.now).is_some()
    }

    /// A question of the interface, to the engine here or to the shared world.
    pub fn engine(&self, session: &Arc<Session>, name: &str, arguments: Value) -> Result<Vec<u8>, String> {
        let now = hold(&self.now).clone();
        let Some(now) = now else { return session.ask(name, arguments).map(sp_session::Answer::into_bytes) };
        let body = arguments.to_string();
        self.send(&now, &format!("/ask/{name}"), body.as_bytes())
    }

    fn send(&self, to: &Known, path: &str, body: &[u8]) -> Result<Vec<u8>, String> {
        match http::ask(&to.address, path, &to.token, body)? {
            (200, body) => Ok(body),
            (_, why) => Err(String::from_utf8_lossy(&why[..why.len().min(400)]).into_owned()),
        }
    }

    /// Something the player does about shared worlds.
    pub fn wish(&self, session: &Arc<Session>, wish: Value) -> Result<Value, String> {
        let wish: Wish = serde_json::from_value(wish).map_err(|why| format!("This was not understood: {why}."))?;
        match wish {
            Wish::Worlds => Ok(self.worlds()),
            Wish::Hello { address: text } => {
                let address = address(&text)?;
                let mut told = value(&self.send(&stranger(&address), "/hello", b"{}")?);
                told["address"] = json!(address);
                Ok(told)
            }
            Wish::Join { address: text, code, name, character, role } => {
                let address = address(&text)?;
                let hello = value(&self.send(&stranger(&address), "/hello", b"{}")?);
                if hello["contract"] != json!(sp_session::CONTRACT) {
                    return Err("version".into());
                }
                let body = json!({ "code": code, "name": name, "character": character, "role": role }).to_string();
                let told = value(&self.send(&stranger(&address), "/join", body.as_bytes())?);
                let one = Known {
                    address: address.clone(),
                    world: hello["world"].as_str().unwrap_or_default().into(),
                    name: told["name"].as_str().unwrap_or(&name).into(),
                    token: told["token"].as_str().ok_or("The world answered something else.")?.into(),
                };
                let mut all = self.known();
                all.retain(|old| old.address != address);
                all.push(one.clone());
                self.keep(&all)?;
                *hold(&self.now) = Some(one);
                Ok(json!({}))
            }
            Wish::Enter { address } => {
                let one =
                    self.known().into_iter().find(|one| one.address == address).ok_or("You are not in this world.")?;
                // Whoever was sent away hears it now, and not in the middle of a screen.
                self.send(&one, "/room", b"{}")?;
                *hold(&self.now) = Some(one);
                Ok(json!({}))
            }
            Wish::Leave => {
                *hold(&self.now) = None;
                Ok(json!({}))
            }
            Wish::Forget { address } => {
                let mut all = self.known();
                all.retain(|one| one.address != address);
                self.keep(&all)?;
                hold(&self.now).take_if(|one| one.address == address);
                Ok(json!({}))
            }
            Wish::Room => Ok(value(&self.send(&self.here()?, "/room", b"{}")?)),
            Wish::Do { deed } => Ok(value(&self.send(&self.here()?, "/do", deed.to_string().as_bytes())?)),
            Wish::Shelf { number } => {
                let text = self.send(&self.here()?, &format!("/shelf/{number}"), b"{}")?;
                Ok(json!(String::from_utf8(text).map_err(|_| "The world answered something else.")?))
            }
            Wish::Order { order } => Ok(value(&self.send(&self.here()?, "/order", order.to_string().as_bytes())?)),
            Wish::Host { name, code, most, me, near } => self.host(session, name, code, most, me, near),
            Wish::Close => {
                if let Some(hosting) = hold(&self.hosting).take() {
                    hosting.host.stop(hosting.address);
                    let own = hosting.address.port();
                    hold(&self.now).take_if(|one| one.address == format!("127.0.0.1:{own}"));
                }
                Ok(json!({}))
            }
        }
    }

    fn here(&self) -> Result<Known, String> {
        hold(&self.now).clone().ok_or_else(|| "You are not in a shared world.".into())
    }

    fn worlds(&self) -> Value {
        let now = hold(&self.now).as_ref().map(|one| one.address.clone());
        let hosting = hold(&self.hosting).as_ref().map(|one| {
            json!({ "address": format!("127.0.0.1:{}", one.address.port()), "port": one.address.port(), "near": !one.address.ip().is_loopback(), "game": one.game, "here": addresses() })
        });
        let all: Vec<Value> = self
            .known()
            .iter()
            .map(|one| json!({ "address": one.address, "world": one.world, "name": one.name }))
            .collect();
        json!({ "now": now, "all": all, "hosting": hosting })
    }

    fn host(
        &self,
        session: &Arc<Session>,
        name: String,
        code: String,
        most: usize,
        me: String,
        near: bool,
    ) -> Result<Value, String> {
        if hold(&self.hosting).is_some() {
            return Err("A world is already open here.".into());
        }
        if !crate::room::is_name(&me) {
            return Err("name".into());
        }
        let pulse = value(&session.ask("pulse", json!({}))?.into_bytes());
        let id = pulse["id"].as_str().ok_or("Open a game first.")?.to_owned();
        let admin = secret()?;
        let file = self.file.with_file_name("games").join(format!("{id}.room.json"));
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder).map_err(|why| why.to_string())?;
        }
        let opening = Opening { name: name.clone(), code, admin: admin.clone(), most, host: me.clone() };
        let host = Host::new(session.clone(), file, opening)?;
        let ip = if near { std::net::Ipv4Addr::UNSPECIFIED } else { std::net::Ipv4Addr::LOCALHOST };
        // When the usual door is taken, any other one will do.
        let listener = TcpListener::bind((ip, PORT))
            .or_else(|_| TcpListener::bind((ip, 0)))
            .map_err(|why| format!("The world could not be opened: {why}."))?;
        let address = host.serve(listener)?;
        let own = Known { address: format!("127.0.0.1:{}", address.port()), world: name, name: me, token: admin };
        *hold(&self.hosting) = Some(Hosting { host, address, game: id });
        // Who hosts enters by the same door as everybody.
        *hold(&self.now) = Some(own);
        Ok(self.worlds())
    }

    /// The last thing before the window closes.
    pub fn rest(&self) {
        *hold(&self.now) = None;
        if let Some(hosting) = hold(&self.hosting).take() {
            hosting.host.stop(hosting.address);
        }
    }
}

fn stranger(address: &str) -> Known {
    Known { address: address.into(), world: String::new(), name: String::new(), token: String::new() }
}

/// How this computer is called inside of its network, to tell the others. It asks nobody: it only looks at which way out the system would use.
fn addresses() -> Vec<String> {
    let find = || -> Option<String> {
        let probe = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
        // Nothing is sent: connecting only chooses the network.
        probe.connect(("192.0.2.1", 9).to_socket_addrs().ok()?.next()?).ok()?;
        Some(probe.local_addr().ok()?.ip().to_string())
    };
    find().into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_read_as_people_write_them() {
        assert_eq!(address(" http://192.168.0.12/ ").unwrap(), "192.168.0.12:7788");
        assert_eq!(address("mundo.exemplo.com:9000").unwrap(), "mundo.exemplo.com:9000");
        for wrong in ["", "a b", "x\r\nHost: y", "http://a/b", "user@host"] {
            assert!(address(wrong).is_err(), "{wrong:?}");
        }
    }
}
