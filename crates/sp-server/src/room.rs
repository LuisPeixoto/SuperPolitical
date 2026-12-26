//! Who is in a shared world, what they say to each other and what they agree on.

use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Who does not ask anything for this long is away, and their country goes on alone.
pub const AWAY: Duration = Duration::from_secs(150);
const LINES: usize = 200;
const LONGEST_LINE: usize = 280;
/// The slowest and the fastest a world can go, in seconds of our time for each day.
pub const PACES: [u32; 6] = [3_600, 1_200, 300, 60, 15, 4];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Member {
    pub name: String,
    /// The print of their secret. The secret itself is only with them.
    pub secret: String,
    pub seat: usize,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub banned: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Line {
    pub number: u64,
    pub seat: usize,
    /// The day of the world.
    pub day: i32,
    pub text: String,
}

/// Something that one person proposes to another one.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Offer {
    pub number: u64,
    pub from: usize,
    pub to: usize,
    pub treaty: u8,
    pub text: String,
    /// The day of the world it stops being valid.
    pub until: i32,
}

/// What is kept in a file beside the game.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Room {
    pub name: String,
    /// The print of the word that lets somebody in.
    pub code: String,
    pub admin: String,
    pub members: Vec<Member>,
    pub lines: VecDeque<Line>,
    pub offers: Vec<Offer>,
    /// The position in `PACES`.
    pub pace: usize,
    pub paused: bool,
    pub most: usize,
    pub next: u64,
    /// Copies of the game that this server made, the oldest first.
    #[serde(default)]
    pub copies: VecDeque<String>,
}

/// How often somebody can do something: a bucket that fills by itself.
#[derive(Clone, Copy, Debug)]
struct Bucket {
    left: f64,
    at: Instant,
}

impl Bucket {
    fn take(&mut self, now: Instant, each_second: f64, most: f64) -> bool {
        self.left = (self.left + now.duration_since(self.at).as_secs_f64() * each_second).min(most);
        self.at = now;
        let can = self.left >= 1.0;
        if can {
            self.left -= 1.0;
        }
        can
    }
}

/// What is only in the memory: who is here now, and who is asking too much.
#[derive(Default)]
pub struct Presence {
    seen: BTreeMap<usize, Instant>,
    asks: BTreeMap<usize, Bucket>,
    says: BTreeMap<usize, Bucket>,
    knocks: BTreeMap<std::net::IpAddr, Bucket>,
    /// What each one wants the pace to be.
    pub votes: BTreeMap<usize, usize>,
}

fn allow<K: Ord>(all: &mut BTreeMap<K, Bucket>, key: K, now: Instant, each_second: f64, most: f64) -> bool {
    all.entry(key).or_insert(Bucket { left: most, at: now }).take(now, each_second, most)
}

impl Presence {
    /// Somebody asked something. Too many questions in little time are refused.
    pub fn ask(&mut self, seat: usize, now: Instant) -> bool {
        self.seen.insert(seat, now);
        allow(&mut self.asks, seat, now, 40.0, 240.0)
    }

    pub fn say(&mut self, seat: usize, now: Instant) -> bool {
        allow(&mut self.says, seat, now, 0.5, 6.0)
    }

    /// Somebody without a secret, from an address. It is what a stranger would use to try words.
    pub fn knock(&mut self, from: std::net::IpAddr, now: Instant) -> bool {
        if self.knocks.len() > 10_000 {
            self.knocks.clear();
        }
        allow(&mut self.knocks, from, now, 0.1, 12.0)
    }

    pub fn is_here(&self, seat: usize, now: Instant) -> bool {
        self.seen.get(&seat).is_some_and(|&at| now.duration_since(at) < AWAY)
    }

    pub fn forget(&mut self, seat: usize) {
        self.seen.remove(&seat);
        self.votes.remove(&seat);
    }
}

pub fn print_of(secret: &str) -> String {
    Sha256::digest(secret.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Whether two prints are the same, in a time that does not say how much of them is.
pub fn same(one: &str, other: &str) -> bool {
    one.len() == other.len() && one.bytes().zip(other.bytes()).fold(0, |apart, (a, b)| apart | (a ^ b)) == 0
}

/// Plain words of a person: no marks that change how a line is read, and no more than a line has room for.
pub fn plain(text: &str, most: usize) -> Option<String> {
    let hidden = |one: char| {
        one.is_control()
            || matches!(one, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
    };
    let clean: String = text.chars().filter(|&one| !hidden(one)).collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    (!clean.is_empty() && clean.chars().count() <= most).then_some(clean)
}

/// A name that others see: letters, numbers and little more, so that nobody looks like somebody else with a space or a dot.
pub fn is_name(name: &str) -> bool {
    (3..=20).contains(&name.chars().count()) && name.chars().all(|one| one.is_alphanumeric() || one == '_')
}

impl Room {
    pub fn who(&self, token: &str) -> Option<usize> {
        let print = print_of(token);
        self.members.iter().position(|one| same(&one.secret, &print) && !one.banned)
    }

    pub fn is_admin(&self, token: &str) -> bool {
        same(&self.admin, &print_of(token))
    }

    pub fn is_taken(&self, name: &str) -> bool {
        self.members.iter().any(|one| one.name.to_lowercase() == name.to_lowercase())
    }

    pub fn say(&mut self, seat: usize, day: i32, text: &str) -> Option<u64> {
        let text = plain(text, LONGEST_LINE)?;
        self.next += 1;
        self.lines.push_back(Line { number: self.next, seat, day, text });
        while self.lines.len() > LINES {
            self.lines.pop_front();
        }
        Some(self.next)
    }

    pub fn propose(&mut self, from: usize, to: usize, treaty: u8, text: &str, day: i32) -> Option<u64> {
        let open = self.offers.iter().filter(|one| one.from == from).count();
        if from == to || self.members.get(to).is_none_or(|one| one.banned) || !(1..=5).contains(&treaty) || open >= 8 {
            return None;
        }
        let text = if text.trim().is_empty() { String::new() } else { plain(text, LONGEST_LINE)? };
        self.next += 1;
        self.offers.push(Offer { number: self.next, from, to, treaty, text, until: day + 60 });
        Some(self.next)
    }

    /// The pace that more than half of who is here wants, when there is one.
    pub fn chosen_pace(&self, votes: &BTreeMap<usize, usize>, here: usize) -> Option<usize> {
        (0..PACES.len())
            .find(|pace| votes.values().filter(|vote| *vote == pace).count() * 2 > here && *pace != self.pace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_names_have_nothing_hidden() {
        assert_eq!(plain("  olá \u{202e}mundo\n\n ", 280).as_deref(), Some("olá mundo"));
        assert_eq!((plain("\u{200b}", 280), plain(&"a".repeat(281), 280)), (None, None));
        assert!(is_name("ana_lagos") && is_name("Zoë1"));
        assert!(!is_name("ab") && !is_name("ana lagos") && !is_name("ana\u{200b}x") && !is_name("<script>"));
    }

    #[test]
    fn who_asks_too_much_waits() {
        let (mut here, now) = (Presence::default(), Instant::now());
        assert_eq!((0..400).filter(|_| here.ask(1, now)).count(), 240);
        assert!(here.ask(2, now), "one person does not take the turn of another");
        assert!(here.ask(1, now + Duration::from_secs(1)));
        assert_eq!((0..50).filter(|_| here.knock([10, 0, 0, 1].into(), now)).count(), 12);
        assert!(here.is_here(1, now) && !here.is_here(1, now + AWAY + Duration::from_secs(2)));
    }

    #[test]
    fn a_secret_is_not_kept_and_a_pace_needs_more_than_half() {
        let mut room = Room { pace: 1, ..Room::default() };
        let member = |name: &str, secret: &str| Member {
            name: name.into(),
            secret: print_of(secret),
            seat: 0,
            muted: false,
            banned: false,
        };
        room.members = vec![member("ana", "one"), member("bia", "two")];
        assert_eq!((room.who("one"), room.who("two"), room.who(""), room.who("three")), (Some(0), Some(1), None, None));
        assert!(!serde_json::to_string(&room).unwrap().contains("\"one\""));
        room.members[1].banned = true;
        assert_eq!(room.who("two"), None);
        assert!(room.is_taken("ANA"));
        let votes = BTreeMap::from([(0, 3), (1, 3), (2, 0)]);
        assert_eq!((room.chosen_pace(&votes, 3), room.chosen_pace(&votes, 4)), (Some(3), None));
    }
}
