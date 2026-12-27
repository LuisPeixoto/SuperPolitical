//! The scenes, as they are written in `data/story`. A scene is data and never code: who is there, what is said, what can be answered and what each
//! answer does. Everything is checked when the book opens, so a mistake in a text is found by the tests and not by a player.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// The same words in each language of the game. Between braces go names and what changes with them: `{rival}`, `{rival:ele|ela}`, `{city}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Texts {
    pub pt: String,
    pub en: String,
}

/// The parts of a day, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Slot {
    Morning,
    Afternoon,
    Evening,
}

impl Slot {
    pub const ALL: [Self; 3] = [Self::Morning, Self::Afternoon, Self::Evening];
}

/// How a face looks while it speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mood {
    #[default]
    Calm,
    Smile,
    Laugh,
    Angry,
    Hurt,
    Tired,
    Curious,
    Afraid,
    Cold,
    /// A smile that is only of the mouth.
    False,
}

/// What has to be true. Everything that is written must hold.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct When {
    /// Offices, by their name in the rules, or `none` for who has no office.
    pub office: Vec<String>,
    /// Marks that somebody left before.
    pub marks: Vec<String>,
    pub not: Vec<String>,
    /// At least this much trust of somebody of the scene, and at most.
    pub trust: BTreeMap<String, i64>,
    pub distrust: BTreeMap<String, i64>,
    /// At least this well known, from 0 to 3.
    pub known: BTreeMap<String, u8>,
    /// What somebody really wants or hides, by its name in `circle`.
    pub wants: BTreeMap<String, String>,
    pub hides: BTreeMap<String, String>,
    /// At least this much respect, fear, or favours owed to the player. Below zero, what the player owes.
    pub respect: BTreeMap<String, i64>,
    pub scared: BTreeMap<String, i64>,
    pub owes: BTreeMap<String, i64>,
    pub owing: BTreeMap<String, i64>,
    /// How somebody is: `bold`, `honest`, `warm`, `careful`, `charming` or `loyal`.
    pub temper: BTreeMap<String, String>,
    /// Who somebody is for the player, one of these.
    pub is: BTreeMap<String, Vec<String>>,
    /// At least and at most this much support of a group.
    pub group: BTreeMap<String, i64>,
    pub against: BTreeMap<String, i64>,
    /// At most this many answers were given in this scene.
    pub turns: Option<usize>,
    pub tired: Option<i64>,
    pub rested: Option<i64>,
    /// Days since the life of the player began.
    pub after: i32,
    pub before: Option<i32>,
    pub tense: Option<i64>,
    pub quiet: Option<i64>,
    pub fame: Option<i64>,
    /// Countries by their code. Empty is any.
    pub country: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Role {
    /// The name they have in the texts of this scene.
    #[serde(rename = "as")]
    pub name: String,
    /// Who they are for the player: `aide`, `rival`, `child`... A name that is new makes somebody new, who stays in the life of the player.
    pub key: String,
    /// The scene can go on without them.
    #[serde(default)]
    pub optional: bool,
    /// For somebody new.
    #[serde(default)]
    pub age: Option<(u32, u32)>,
    #[serde(default)]
    pub female: Option<bool>,
    #[serde(default)]
    pub title: Option<Texts>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Line {
    /// Somebody of the scene. Nobody is what is seen or heard.
    #[serde(default)]
    pub who: Option<String>,
    #[serde(default)]
    pub mood: Mood,
    pub pt: String,
    pub en: String,
    #[serde(default, rename = "if")]
    pub when: When,
}

/// What an answer does. The world hears only what goes to the record.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "do", deny_unknown_fields, rename_all = "camelCase")]
pub enum Effect {
    Trust {
        who: String,
        by: i16,
    },
    Respect {
        who: String,
        by: i16,
    },
    Fear {
        who: String,
        by: i16,
    },
    /// What they owe the player. Below zero, the player owes them.
    Owe {
        who: String,
        by: i16,
    },
    /// The player understands them better.
    Know {
        who: String,
    },
    /// Two people of the scene get closer or farther from each other.
    Tie {
        a: String,
        b: String,
        by: i16,
    },
    /// Political strength, out of 100.
    Strength {
        by: i64,
    },
    /// How known and liked the player is where they live, in thousandths.
    Fame {
        by: i64,
    },
    /// Own money, in thousandths of a yearly wage of the country.
    Money {
        by: i64,
    },
    Tired {
        by: i64,
    },
    /// Peace with oneself.
    Peace {
        by: i64,
    },
    Family {
        by: i64,
    },
    Tension {
        by: i64,
    },
    Mark {
        name: String,
    },
    Unmark {
        name: String,
    },
    /// Something that comes back, with the same people.
    Later {
        scene: String,
        days: (i32, i32),
    },
    Promise {
        who: String,
        key: String,
        days: i32,
        pt: String,
        en: String,
    },
    Keep {
        key: String,
    },
    Break {
        key: String,
    },
    /// What a group of people thinks of the player.
    Group {
        who: String,
        by: i16,
    },
    /// Something the player defends in public: 1 is for and -1 is against. Who says the opposite later is remembered for it.
    Stance {
        topic: String,
        side: i16,
    },
    /// People of the party who change sides, out of a hundred.
    Delegates {
        by: i16,
    },
    /// How much the target of the plot of the player hears.
    Heard {
        by: i16,
    },
    /// Something more is known of what somebody plans.
    Clue {
        who: String,
    },
    /// Illness gets better or worse, out of a thousand.
    Health {
        by: i16,
    },
    /// How much people talk about what the player did, out of a hundred.
    Heat {
        by: i16,
    },
    /// Whatever stopped on the desk of the first person of the scene moves again.
    Unstick {},
    /// What the country says of who governs it, in thousandths.
    Head {
        by: i64,
    },
    /// A line that is crossed once, and changes what can be done after.
    Cross {
        line: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Choice {
    pub pt: String,
    pub en: String,
    /// What the player can feel about it. Never how likely it is to work.
    #[serde(default)]
    pub hint: Option<Texts>,
    #[serde(default, rename = "if")]
    pub when: When,
    #[serde(default, rename = "do")]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub reply: Vec<Line>,
    /// The part of the scene that comes next. Without one, the scene is over.
    #[serde(default)]
    pub then: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beat {
    pub lines: Vec<Line>,
    pub choices: Vec<Choice>,
}

/// What happens when the player is somewhere else.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Missed {
    pub pt: String,
    pub en: String,
    #[serde(default, rename = "do")]
    pub effects: Vec<Effect>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Scene {
    pub id: String,
    pub slot: Slot,
    /// Where it happens, by the name of the picture.
    pub set: String,
    pub title: Texts,
    /// One sentence for the plan of the day.
    pub teaser: Texts,
    /// What is said at the end of the day before, when it is known to come.
    #[serde(default)]
    pub hook: Option<Texts>,
    #[serde(default)]
    pub when: When,
    #[serde(default)]
    pub cast: Vec<Role>,
    /// How often it is chosen when it can happen. Zero is only when something calls it.
    #[serde(default)]
    pub weight: u32,
    /// Days until it can happen again. Without it, once in a life.
    #[serde(default)]
    pub again: Option<i32>,
    /// How much it pulls: 0 a rest, 1 daily life, 2 something that matters and 3 a turning point.
    #[serde(default)]
    pub pull: u8,
    pub beats: BTreeMap<String, Beat>,
    #[serde(default)]
    pub missed: Option<Missed>,
}

pub const START: &str = "start";
/// The key of a role that is filled by who the player chose.
pub const ANYBODY: &str = "*";

pub struct Book {
    pub(crate) scenes: Vec<Scene>,
}

/// The files of the book, in the order they are read.
const FILES: [(&str, &str); 11] = [
    ("callings", include_str!("../../../data/story/callings.json")),
    ("day", include_str!("../../../data/story/day.json")),
    ("home", include_str!("../../../data/story/home.json")),
    ("calls", include_str!("../../../data/story/calls.json")),
    ("crisis", include_str!("../../../data/story/crisis.json")),
    ("road", include_str!("../../../data/story/road.json")),
    ("talk", include_str!("../../../data/story/talk.json")),
    ("palace", include_str!("../../../data/story/palace.json")),
    ("power", include_str!("../../../data/story/power.json")),
    ("small", include_str!("../../../data/story/small.json")),
    ("world", include_str!("../../../data/story/world.json")),
];

/// Pictures the interface can draw.
pub const SETS: [&str; 18] = [
    "elevator", "bus", "office", "car", "gate", "home", "kitchen", "street", "plenary", "school", "hospital", "square",
    "door", "phone", "party", "letter", "yard", "palace",
];

/// Roles that are there from the first day, when the life of the player has them.
/// Who judges the player apart from the others.
pub const GROUPS: [&str; 8] = ["workers", "business", "faith", "youth", "elders", "servants", "police", "press"];

/// What can be defended or fought in public.
pub const TOPICS: [&str; 8] = ["taxes", "strike", "police", "works", "forest", "schools", "press", "party"];

pub const CIRCLE: [&str; 12] = [
    "partner",
    "child",
    "mother",
    "father",
    "aide",
    "chief",
    "rival",
    "reporter",
    "boss",
    "neighbour",
    "donor",
    "head",
];

/// Marks that the world leaves, and not a scene.
pub const OF_THE_WORLD: [&str; 15] = [
    "won-vote",
    "lost-vote",
    "took-office",
    "fell",
    "in-crisis",
    "at-war",
    "war-over",
    "rationed",
    "fire-fell",
    "survived-scandal",
    "scarred-by-scandal",
    "broken-by-scandal",
    "paid-for-silence",
    "took-by-force",
    "coup-failed",
];

pub fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        let mut scenes = Vec::new();
        for (name, text) in FILES {
            match serde_json::from_str::<Vec<Scene>>(text) {
                Ok(list) => scenes.extend(list),
                // The files are part of the program, so this is a mistake of who wrote it, and the tests find it.
                Err(why) => unreachable!("data/story/{name}.json: {why}"),
            }
        }
        scenes.sort_by(|a, b| a.id.cmp(&b.id));
        Book { scenes }
    })
}

/// Every line that can be crossed once and for good.
pub fn lines() -> &'static BTreeSet<&'static str> {
    static LINES: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    LINES.get_or_init(|| {
        let choices = book().all().iter().flat_map(|scene| scene.beats.values()).flat_map(|beat| &beat.choices);
        let mut lines: BTreeSet<&str> = choices
            .flat_map(|choice| &choice.effects)
            .filter_map(|effect| if let Effect::Cross { line } = effect { Some(line.as_str()) } else { None })
            .collect();
        let paths = crate::matters::goals().iter().flat_map(|goal| &goal.paths);
        lines.extend(paths.filter_map(|path| path.cross.as_deref()));
        lines
    })
}

impl Book {
    pub(crate) fn own(&self, id: &str) -> Option<&Scene> {
        self.scenes.binary_search_by(|one| one.id.as_str().cmp(id)).ok().map(|at| &self.scenes[at])
    }

    /// A scene of the book, or of a pack that was added to it.
    pub fn scene(&self, id: &str) -> Option<&Scene> {
        self.own(id).or_else(|| crate::packs::elsewhere(id))
    }

    pub fn all(&self) -> &[Scene] {
        &self.scenes
    }

    /// Every mistake in the book, in words.
    pub fn faults(&self) -> Vec<String> {
        let mut faults = Vec::new();
        let mut marks_set: BTreeSet<String> = OF_THE_WORLD.iter().map(|&mark| mark.to_owned()).collect();
        let mut marks_asked = BTreeSet::new();
        for pair in self.scenes.windows(2).filter(|pair| pair[0].id == pair[1].id) {
            faults.push(format!("{}: written twice", pair[0].id));
        }
        for scene in &self.scenes {
            let mut say = |what: String| faults.push(format!("{}: {what}", scene.id));
            if !SETS.contains(&scene.set.as_str()) {
                say(format!("there is no picture \"{}\"", scene.set));
            }
            if !scene.beats.contains_key(START) {
                say("it has no start".into());
            }
            let cast: Vec<&str> = scene.cast.iter().map(|role| role.name.as_str()).collect();
            let known = |name: &str| cast.contains(&name);
            // Whoever is chosen by the player is written as a star.
            if scene.weight > 0 && scene.cast.iter().any(|role| role.key == ANYBODY) {
                say("it can come alone, and somebody has to be chosen for it".into());
            }
            let new = |role: &&Role| !CIRCLE.contains(&role.key.as_str()) && role.key != ANYBODY;
            for role in scene.cast.iter().filter(new) {
                if role.title.is_none() || role.age.is_none() {
                    say(format!("{} is somebody new and needs an age and a title", role.key));
                }
            }
            let mut words: Vec<(&str, usize)> =
                vec![(&scene.title.pt, 8), (&scene.title.en, 9), (&scene.teaser.pt, 18), (&scene.teaser.en, 20)];
            let mut whens = vec![&scene.when];
            let mut effects: Vec<&Effect> = scene.missed.iter().flat_map(|missed| &missed.effects).collect();
            let mut reached = BTreeSet::from([START]);
            for (name, beat) in &scene.beats {
                if beat.choices.len() < 2 || beat.choices.len() > 5 {
                    say(format!("{name} has {} answers", beat.choices.len()));
                }
                if beat.choices.iter().all(|choice| choice.when != When::default()) {
                    say(format!("{name} may leave the player with nothing to answer"));
                }
                let lines = beat.lines.iter().chain(beat.choices.iter().flat_map(|choice| &choice.reply));
                for line in lines {
                    if line.who.as_deref().is_some_and(|who| !known(who)) {
                        say(format!("{:?} speaks and is not there", line.who));
                    }
                    // Nobody reads a wall of text while somebody waits for an answer.
                    words.extend([(line.pt.as_str(), 28), (line.en.as_str(), 32)]);
                    whens.push(&line.when);
                }
                for choice in &beat.choices {
                    words.extend([(choice.pt.as_str(), 14), (choice.en.as_str(), 16)]);
                    if let Some(hint) = &choice.hint {
                        words.extend([(hint.pt.as_str(), 7), (hint.en.as_str(), 8)]);
                        if hint.pt.contains('%') {
                            say("a hint says a chance in numbers".into());
                        }
                    }
                    whens.push(&choice.when);
                    effects.extend(&choice.effects);
                    if let Some(then) = &choice.then {
                        reached.insert(then.as_str());
                        if !scene.beats.contains_key(then) {
                            say(format!("it goes to \"{then}\", which does not exist"));
                        }
                    }
                }
            }
            for name in scene.beats.keys().filter(|name| !reached.contains(name.as_str())) {
                say(format!("nothing leads to \"{name}\""));
            }
            for (text, most) in words {
                if text.trim().is_empty() {
                    say("a text is empty".into());
                }
                if text.split_whitespace().count() > most {
                    say(format!("more than {most} words: \"{text}\""));
                }
                for name in names_in(text) {
                    if !known(name) && !["me", "city", "region", "country", "office"].contains(&name) {
                        say(format!("\"{name}\" is not there: \"{text}\""));
                    }
                }
            }
            for when in whens {
                marks_asked.extend(when.marks.iter().chain(&when.not).map(|mark| (mark.clone(), scene.id.clone())));
                let numbers = [&when.trust, &when.distrust, &when.respect, &when.scared, &when.owes, &when.owing];
                let codes = [&when.wants, &when.hides, &when.temper];
                for (name, word) in codes.iter().flat_map(|map| map.iter()) {
                    if !crate::circle::is_word(word) {
                        say(format!("nobody can be \"{word}\" ({name})"));
                    }
                }
                for group in when.group.keys().chain(when.against.keys()) {
                    if !GROUPS.contains(&group.as_str()) {
                        say(format!("there is no group \"{group}\""));
                    }
                }
                let named = numbers.iter().flat_map(|map| map.keys()).chain(codes.iter().flat_map(|map| map.keys()));
                for name in named.chain(when.known.keys()).chain(when.is.keys()) {
                    if !known(name) {
                        say(format!("it asks about \"{name}\", who is not there"));
                    }
                }
            }
            for effect in effects {
                let people: Vec<&String> = match effect {
                    Effect::Trust { who, .. }
                    | Effect::Respect { who, .. }
                    | Effect::Fear { who, .. }
                    | Effect::Owe { who, .. }
                    | Effect::Know { who }
                    | Effect::Clue { who }
                    | Effect::Promise { who, .. } => vec![who],
                    Effect::Tie { a, b, .. } => vec![a, b],
                    _ => vec![],
                };
                for who in people.into_iter().filter(|who| !known(who)) {
                    say(format!("it changes \"{who}\", who is not there"));
                }
                match effect {
                    Effect::Mark { name } | Effect::Cross { line: name } => {
                        marks_set.insert(name.clone());
                    }
                    Effect::Keep { key } => {
                        marks_set.insert(format!("kept {key}"));
                    }
                    Effect::Promise { key, .. } => {
                        marks_set.extend([format!("broke {key}"), format!("kept {key}"), format!("promised {key}")]);
                    }
                    Effect::Group { who, .. } if !GROUPS.contains(&who.as_str()) => {
                        say(format!("there is no group \"{who}\""));
                    }
                    Effect::Stance { topic, side } => {
                        if !TOPICS.contains(&topic.as_str()) || side.abs() != 1 {
                            say(format!("\"{topic}\" is not something to defend"));
                        }
                    }
                    Effect::Later { scene: next, days } => {
                        if self.scene(next).is_none() {
                            say(format!("it calls \"{next}\", which does not exist"));
                        }
                        if days.0 < 0 || days.1 < days.0 {
                            say(format!("it calls \"{next}\" between {} and {} days", days.0, days.1));
                        }
                    }
                    _ => {}
                }
            }
        }
        for (mark, scene) in marks_asked.into_iter().filter(|(mark, _)| !marks_set.contains(mark)) {
            faults.push(format!("{scene}: nobody leaves the mark \"{mark}\""));
        }
        faults
    }
}

/// The names between braces of a text.
fn names_in(text: &str) -> impl Iterator<Item = &str> {
    text.split('{')
        .skip(1)
        .filter_map(|rest| rest.split('}').next())
        .map(|inside| inside.split([':', '.']).next().unwrap_or(inside))
}

/// Who somebody is in a text.
pub struct Named {
    pub given: String,
    pub family: String,
    pub female: bool,
}

/// Puts names in a text. `{rival}` is the first name, `{rival.full}` the whole one and `{rival:ele|ela}` what changes with who it is.
pub fn tell<'n>(
    text: &str,
    find: &dyn Fn(&str) -> Option<&'n Named>,
    places: &dyn Fn(&str) -> Option<String>,
) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(from) = rest.find('{') {
        let Some(to) = rest[from..].find('}') else { break };
        out.push_str(&rest[..from]);
        let inside = &rest[from + 1..from + to];
        rest = &rest[from + to + 1..];
        let (name, how) = inside.split_once([':', '.']).unwrap_or((inside, ""));
        match (find(name), places(name)) {
            (Some(who), _) if inside.contains(':') => {
                let (his, hers) = how.split_once('|').unwrap_or((how, how));
                out.push_str(if who.female { hers } else { his });
            }
            (Some(who), _) if how == "full" => {
                out.push_str(&who.given);
                out.push(' ');
                out.push_str(&who.family);
            }
            (Some(who), _) if how == "family" => out.push_str(&who.family),
            (Some(who), _) => out.push_str(&who.given),
            (None, Some(place)) => out.push_str(&place),
            // It stays in sight, so that a mistake is seen.
            (None, None) => {
                out.push('{');
                out.push_str(inside);
                out.push('}');
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_has_no_mistakes() {
        let faults = book().faults();
        assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
    }

    #[test]
    fn a_text_takes_the_names_and_the_gender_of_who_is_there() {
        let ana = Named { given: "Ana".into(), family: "Reis".into(), female: true };
        let find = |name: &str| (name == "rival").then_some(&ana);
        let places = |name: &str| (name == "city").then(|| "Campos".to_owned());
        let told = |text| tell(text, &find, &places);
        assert_eq!(told("{rival.full} saiu. {rival:Ele|Ela} volta a {city}."), "Ana Reis saiu. Ela volta a Campos.");
        assert_eq!(told("{rival} e {rival.family}"), "Ana e Reis");
        assert_eq!(told("{nobody} fica"), "{nobody} fica");
        assert_eq!(told("um { solto"), "um { solto");
    }
}
