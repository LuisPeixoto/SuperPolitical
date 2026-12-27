//! The days of who plays. The rest of the engine lives the world; this crate lives one person in it: who is around, what each of them wants, the
//! scenes of a morning, an afternoon and an evening, what was promised and what comes back years later.
//!
//! Nothing here is drawn by a coin and shown as a chance. A scene is chosen by what happened before, and an answer always does the same thing.

pub mod book;
pub mod circle;
pub mod stage;

use serde::{Deserialize, Serialize};
use sp_core::codec;
use sp_core::{Because, Date, EffectKind, Event, EventId, EventKind, News, PersonId, Place};
use sp_elections::Elections;
use sp_geo::Geography;
use sp_government::act::Me;
use sp_government::{Governments, Refusal, Scene as World};
use sp_lives::Lives;
use sp_people::People;

pub use circle::{Bond, Tie};
pub use stage::{Card, Due, Lived, Running};

/// The most people that are complete around somebody. The others are simple until they enter this life.
pub const MOST_PEOPLE: usize = 40;
/// What was lived is the memory of the game, and it is short in bytes. This is more than a whole life.
const MOST_LIVED: usize = 6_000;

/// How the player is inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inner {
    /// From 0 (rested) to 100.
    pub tired: i64,
    /// Peace with oneself, from 0 to 100. Acting against what one believes takes it.
    pub peace: i64,
}

codec!(Inner { tired, peace });

impl Default for Inner {
    fn default() -> Self {
        Self { tired: 20, peace: 70 }
    }
}

/// Something the player said they would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Promise {
    pub to: PersonId,
    pub key: String,
    pub pt: String,
    pub en: String,
    pub made: Date,
    pub due: Date,
    /// 0 waits, 1 was kept and 2 was broken.
    pub state: u8,
}

codec!(Promise { to, key, pt, en, made, due, state });

/// Something that happened once and that scenes remember.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub name: String,
    pub day: Date,
}

codec!(Mark { name, day });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Story {
    pub since: Date,
    pub event: EventId,
    /// Everybody who matters to the player, by when they arrived.
    pub circle: Vec<Bond>,
    pub ties: Vec<Tie>,
    /// What can be done today.
    pub cards: Vec<Card>,
    /// The part of the day that is being lived: 0, 1 and 2, and 3 when it is time to sleep.
    pub hour: u8,
    pub running: Option<Running>,
    /// What will come, with its day.
    pub due: Vec<Due>,
    pub lived: Vec<Lived>,
    pub promises: Vec<Promise>,
    pub marks: Vec<Mark>,
    pub inner: Inner,
    /// How tense these days are, from 0 to 100. It goes up with what matters and comes down alone.
    pub tension: i64,
    /// What was missed or came back since the last day the player looked, for the end of the day.
    pub told: Vec<Told>,
}

codec!(Story { since, event, circle, ties, cards, hour, running, due, lived, promises, marks, inner, tension, told });

/// A sentence for the end of the day, about something that happened without the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub scene: String,
    pub day: Date,
    pub cast: Vec<(String, PersonId)>,
}

codec!(Told { scene, day, cast });

/// Everything of the world that a scene can touch.
pub struct Hands<'a, 'w> {
    pub world: &'a mut World<'w>,
    pub lives: &'a mut Lives,
    pub elections: &'a mut Elections,
    pub governments: &'a mut Governments,
}

/// What the world does to a country knocks on the door of who governs a part of it.
fn crisis(kind: EventKind, office: Option<&str>) -> Option<&'static str> {
    let office = office?;
    let head = office == "head";
    let governs = head || office == "governor" || office == "mayor";
    match kind {
        EventKind::ProtestsBegan if head => Some("crisis-protest"),
        EventKind::RecessionBegan if head => Some("crisis-money"),
        EventKind::EpidemicBegan if governs => Some("crisis-epidemic"),
        EventKind::EnergyCrisis if governs => Some("crisis-dark"),
        EventKind::StrikeBegan if governs => Some("crisis-strike"),
        _ => None,
    }
}

/// What a scene looks at before it happens. Looking changes nothing.
#[derive(Clone, Copy)]
pub struct Sight<'a> {
    pub geography: &'a Geography,
    pub people: &'a People,
    pub me: Option<&'a Me>,
    pub day: Date,
}

impl Hands<'_, '_> {
    pub(crate) fn sight(&self) -> Sight<'_> {
        let world = &*self.world;
        Sight { geography: world.geography, people: world.people, me: self.governments.me.as_ref(), day: world.day }
    }
}

/// What the player does with their day.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tale", rename_all = "camelCase", deny_unknown_fields)]
pub enum Tale {
    /// Goes to a scene of this part of the day. The others of the same part go on without the player.
    Enter {
        card: usize,
    },
    Answer {
        choice: usize,
    },
    /// Lets this part of the day go.
    Pass,
}

impl Story {
    /// The first day of a life, with the people it already has.
    pub fn begin(hands: &mut Hands<'_, '_>, cause: EventId) -> Option<Self> {
        let player = hands.world.people.player()?.person;
        let mut story = Self {
            since: hands.world.day,
            event: cause,
            circle: Vec::new(),
            ties: Vec::new(),
            cards: Vec::new(),
            hour: 0,
            running: None,
            due: Vec::new(),
            lived: Vec::new(),
            promises: Vec::new(),
            marks: Vec::new(),
            inner: Inner::default(),
            tension: 20,
            told: Vec::new(),
        };
        story.meet(hands, player, cause);
        story.plan(hands);
        Some(story)
    }

    /// The world lived a day. What the player left open closes, and another day begins.
    pub fn day(&mut self, hands: &mut Hands<'_, '_>, news: &[(EventId, Event)]) {
        self.close(hands);
        self.age(hands);
        self.hear(hands, news);
        self.plan(hands);
    }

    /// What the world did to the player today enters their life the same night.
    fn hear(&mut self, hands: &mut Hands<'_, '_>, news: &[(EventId, Event)]) {
        let player = hands.world.people.player().map(|player| player.person);
        let day = hands.world.day;
        let office = hands.governments.me.as_ref().map(|me| me.office.clone());
        let home = player.map(|player| Place::Country(hands.world.people.country(player)));
        for (_, event) in news {
            let first = event.people.first().copied();
            match event.kind {
                EventKind::RaceDecided if first == player => {
                    self.mark("won-vote", day);
                    self.unmark("lost-vote");
                    self.call("victory-kitchen", day);
                }
                EventKind::RaceDecided if event.people.get(1).copied() == player => {
                    self.mark("lost-vote", day);
                    self.unmark("won-vote");
                }
                EventKind::TookOffice if first == player => self.mark("took-office", day),
                kind => {
                    if let Some(scene) = crisis(kind, office.as_deref()).filter(|_| home == Some(event.place))
                        && self.rested(scene, day)
                    {
                        self.call(scene, day);
                    }
                }
            }
        }
    }

    /// Something of the book that happens on a day.
    pub(crate) fn call(&mut self, scene: &str, on: Date) {
        if self.due.len() < 400 && !self.due.iter().any(|due| due.scene == scene) {
            self.due.push(Due { scene: scene.to_owned(), on, cast: Vec::new() });
        }
    }

    pub fn act(&mut self, hands: &mut Hands<'_, '_>, tale: &Tale) -> Result<EventId, Refusal> {
        match tale {
            Tale::Enter { card } => self.enter(hands, *card),
            Tale::Answer { choice } => self.answer(hands, *choice),
            Tale::Pass => self.pass(hands),
        }
    }

    pub fn has(&self, mark: &str) -> bool {
        self.marks.binary_search_by(|one| one.name.as_str().cmp(mark)).is_ok()
    }

    pub(crate) fn mark(&mut self, name: &str, day: Date) {
        if let Err(at) = self.marks.binary_search_by(|one| one.name.as_str().cmp(name)) {
            self.marks.insert(at, Mark { name: name.to_owned(), day });
        }
    }

    pub(crate) fn unmark(&mut self, name: &str) {
        self.marks.retain(|one| one.name != name);
    }

    /// Writes in the record of the world that a scene was lived.
    pub(crate) fn record(&self, hands: &mut Hands<'_, '_>, with: Option<PersonId>, choice: usize) -> EventId {
        let Some(player) = hands.world.people.player().map(|player| player.person) else { return self.event };
        let country = hands.world.people.country(player);
        let before = self.lived.last().map_or(self.event, |one| one.event);
        let mut news = News::of(EventKind::SceneLived, country)
            .because(Because::Event(before))
            .person(player)
            .with(EffectKind::Choice, choice as i64);
        if let Some(other) = with {
            news = news.person(other);
        }
        hands.world.write(news)
    }

    /// What comes from a file is checked before anything believes it.
    pub fn fits(&self, people: usize, today: Date, next: EventId) -> bool {
        let known = |person: PersonId| person.index() < people;
        let cast = |cast: &[(String, PersonId)]| cast.len() <= 12 && cast.iter().all(|(_, person)| known(*person));
        let sorted = self.marks.windows(2).all(|pair| pair[0].name < pair[1].name);
        self.event < next
            && self.since <= today
            && self.circle.len() <= MOST_PEOPLE
            && self.circle.iter().all(|bond| bond.fits(people))
            && self.ties.iter().all(|tie| known(tie.a) && known(tie.b) && (-100..=100).contains(&tie.close))
            && self.cards.len() <= 9
            && self.cards.iter().all(|card| cast(&card.cast))
            && self.hour <= 3
            && self.running.as_ref().is_none_or(|run| usize::from(run.card) < self.cards.len())
            && self.due.len() <= 400
            && self.due.iter().all(|due| cast(&due.cast))
            && self.lived.len() <= MOST_LIVED
            && self.lived.iter().all(|one| cast(&one.cast) && one.event < next)
            && self.promises.len() <= 400
            && self.promises.iter().all(|one| known(one.to) && one.state < 3)
            && sorted
            && (0..=100).contains(&self.inner.tired)
            && (0..=100).contains(&self.inner.peace)
            && (0..=100).contains(&self.tension)
            && self.told.len() <= 40
            && self.told.iter().all(|one| cast(&one.cast))
    }
}
