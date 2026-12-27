//! The days of who plays. The rest of the engine lives the world; this crate lives one person in it: who is around, what each of them wants, the
//! scenes of a morning, an afternoon and an evening, what was promised and what comes back years later.
//!
//! Nothing here is drawn by a coin and shown as a chance. A scene is chosen by what happened before, and an answer always does the same thing.

pub mod access;
pub mod book;
pub mod callings;
pub mod circle;
pub mod families;
pub mod matters;
pub mod packs;
pub mod plans;
pub mod public;
pub mod stage;

use serde::{Deserialize, Serialize};
use sp_core::codec;
use sp_core::{Because, Date, EffectKind, Event, EventId, EventKind, News, PersonId, Place, Seed};
use sp_elections::Elections;
use sp_geo::Geography;
use sp_government::act::Me;
use sp_government::{Governments, Refusal, Scene as World};
use sp_lives::Lives;
use sp_people::People;

pub use access::Knock;
pub use circle::{Bond, Tie};
pub use matters::{Matter, Opening};
pub use plans::{Party, Plan, Plot};
pub use public::{Body, Scandal, Season, Words};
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
    /// What each group thinks of the player, from -100 to 100, in the order of `book::GROUPS`.
    pub groups: Vec<i16>,
    /// What the player defended in public, the last time for each thing.
    pub stances: Vec<Stance>,
    /// The doors the player knocked on.
    pub knocks: Vec<Knock>,
    /// What can be begun now, before somebody else does.
    pub openings: Vec<Opening>,
    pub matters: Vec<Matter>,
    /// What the people around the player are after.
    pub plans: Vec<Plan>,
    /// What the player is after, with others.
    pub plots: Vec<Plot>,
    pub party: Party,
    /// How the player usually answers, in the order of `plans::habit`.
    pub habits: Vec<u16>,
    /// Families of the town, followed for as long as this life lasts.
    pub families: Vec<families::Family>,
    pub scandals: Vec<Scandal>,
    pub body: Body,
    pub season: Option<Season>,
    /// The day of the last speech.
    pub spoke: Option<Date>,
    pub calling: Option<callings::Calling>,
    /// How hard this life is: 0 forgives, 1 is as it is, and 2 forgives nothing.
    pub hard: u8,
    /// Tags of the packs whose scenes can happen in this life.
    pub packs: Vec<String>,
}

codec!(Story {
    since,
    event,
    circle,
    ties,
    cards,
    hour,
    running,
    due,
    lived,
    promises,
    marks,
    inner,
    tension,
    told,
    groups,
    stances,
    knocks,
    openings,
    matters,
    plans,
    plots,
    party,
    habits,
    families,
    scandals,
    body,
    season,
    spoke,
    calling,
    hard,
    packs
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stance {
    pub topic: String,
    /// 1 is for and -1 is against.
    pub side: i16,
    pub day: Date,
    /// How many times the player changed sides.
    pub turned: u8,
}

codec!(Stance { topic, side, day, turned });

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
        EventKind::ShortageBegan if governs => Some("empty-shelf"),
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
    pub seed: Seed,
}

impl Hands<'_, '_> {
    pub(crate) fn sight(&self) -> Sight<'_> {
        let world = &*self.world;
        Sight {
            geography: world.geography,
            people: world.people,
            me: self.governments.me.as_ref(),
            day: world.day,
            seed: world.seed,
        }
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
    /// Spends this part of the day with somebody, in a scene made for whoever is chosen.
    Visit {
        scene: String,
        person: u32,
    },
    /// Asks to be received by somebody who does not have to do it.
    Knock {
        person: u32,
        way: u8,
    },
    /// Walks among people without saying who it is.
    Walk,
    /// Asks around about somebody.
    Look {
        person: u32,
    },
    /// Begins something by one of its paths.
    Begin {
        goal: String,
        path: String,
    },
    /// Helps something that is going slowly: 0 in person, 1 with strength and 2 with a favour.
    Push {
        goal: String,
        how: u8,
    },
    Drop {
        goal: String,
    },
    /// Tells somebody that the player knows what they are doing.
    Confront {
        person: u32,
    },
    /// Begins something against somebody, through an institution and with other people.
    Plot {
        target: u32,
        through: u8,
        with: Vec<u32>,
    },
    /// Does it, or calls it off.
    Strike {
        stop: bool,
    },
    /// What the player says about what is being said: 1 the truth, 2 it is a lie, 3 it was somebody else, 4 silence that is paid.
    Respond {
        how: u8,
    },
    Speech {
        theme: u8,
        promise: u8,
        enemy: u8,
        tone: u8,
    },
    /// How far from people the player lives.
    Protect {
        guard: u8,
    },
    /// Chooses what to do with this life: one of `callings::ways`.
    Live {
        way: u8,
    },
    /// Something of the trade: 0 of every day, 1 the weapon and 2 what keeps danger away.
    Craft {
        act: u8,
    },
    /// A start that was written before, on the first day.
    Open {
        start: u8,
    },
    Hard {
        level: u8,
    },
    /// Wins people inside of the party.
    Court {
        how: u8,
    },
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
            groups: vec![0; book::GROUPS.len()],
            stances: Vec::new(),
            knocks: Vec::new(),
            openings: Vec::new(),
            matters: Vec::new(),
            plans: Vec::new(),
            plots: Vec::new(),
            party: Party::new(hands.world.day),
            habits: vec![0; plans::habit::COUNT],
            families: Vec::new(),
            scandals: Vec::new(),
            body: Body::default(),
            season: None,
            spoke: None,
            calling: None,
            hard: 1,
            packs: Vec::new(),
        };
        story.meet(hands, player, cause);
        story.open_doors(hands);
        // The first thing in a life without an office is a knock on the gate, whatever the luck of the world is.
        if hands.governments.me.is_none() {
            story.call("first-night", hands.world.day);
        }
        story.plan(hands);
        Some(story)
    }

    /// The world lived a day. What the player left open closes, and another day begins.
    pub fn day(&mut self, hands: &mut Hands<'_, '_>, news: &[(EventId, Event)]) {
        self.close(hands);
        self.age(hands);
        self.hear(hands, news);
        self.open_doors(hands);
        self.work(hands);
        self.scheme(hands);
        self.be_seen(hands);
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
                EventKind::LawProposed if first == player && self.rested("law-rider", day) => {
                    self.call("law-rider", day.plus_days(9))
                }
                EventKind::LawRejected
                    if self.rested("law-lost", day) && home == Some(event.place) && office.is_some() =>
                {
                    self.call("law-lost", day.plus_days(1));
                }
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
            Tale::Visit { scene, person } => self.visit(hands, scene, PersonId(*person)),
            Tale::Knock { person, way } => self.knock(hands, PersonId(*person), *way),
            Tale::Walk => self.walk(hands),
            Tale::Look { person } => self.look(hands, PersonId(*person)),
            Tale::Begin { goal, path } => self.begin_matter(hands, goal, path),
            Tale::Push { goal, how } => self.push(hands, goal, *how),
            Tale::Confront { person } => self.confront(hands, PersonId(*person)),
            Tale::Plot { target, through, with } => self.plot(hands, PersonId(*target), *through, with),
            Tale::Strike { stop } => self.strike(hands, *stop),
            Tale::Respond { how } => self.respond(hands, *how),
            Tale::Speech { theme, promise, enemy, tone } => {
                self.speak(hands, Words { theme: *theme, promise: *promise, enemy: *enemy, tone: *tone })
            }
            Tale::Protect { guard } => self.protect(hands, *guard),
            Tale::Live { way } => self.live_as(hands, *way),
            Tale::Craft { act } => self.craft(hands, *act),
            Tale::Open { start } => self.open_with(hands, *start),
            Tale::Hard { level } => {
                if *level > 2 {
                    return Err(Refusal::OutOfLimits);
                }
                self.hard = *level;
                Ok(self.last_event())
            }
            Tale::Court { how } => self.court(hands, *how),
            Tale::Drop { goal } => self.drop_matter(hands, goal),
        }
    }

    /// The last thing that happened, for what has no event of its own.
    pub(crate) fn last_event(&self) -> EventId {
        self.lived.last().map_or(self.event, |one| one.event)
    }

    pub fn support(&self, group: &str) -> i64 {
        let at = book::GROUPS.iter().position(|one| *one == group);
        at.and_then(|at| self.groups.get(at)).map_or(0, |by| i64::from(*by))
    }

    pub(crate) fn sway(&mut self, group: &str, by: i16) {
        if let Some(one) = book::GROUPS.iter().position(|one| *one == group).and_then(|at| self.groups.get_mut(at)) {
            *one = (*one + by).clamp(-100, 100);
        }
    }

    /// Defends something in public. Changing sides is possible, and people keep what was said before.
    pub(crate) fn stand(&mut self, hands: &mut Hands<'_, '_>, topic: &str, side: i16, event: EventId) {
        let day = hands.world.day;
        let Some(at) = self.stances.iter().position(|one| one.topic == topic) else {
            self.stances.push(Stance { topic: topic.to_owned(), side, day, turned: 0 });
            return;
        };
        let one = &mut self.stances[at];
        let turned = one.side != side;
        (one.side, one.day) = (side, day);
        if turned {
            one.turned = one.turned.saturating_add(1);
            self.sway("press", -8);
            if let Some(reporter) = self.bond("reporter").map(|bond| bond.person) {
                self.change_trust(hands, reporter, -5, event);
            }
            self.mark("changed-sides", day);
            self.call("you-said", day.plus_days(2));
        }
    }

    /// An hour on the street with the collar up. It rests, and the ones who are not in the papers are heard.
    fn walk(&mut self, hands: &mut Hands<'_, '_>) -> Result<EventId, Refusal> {
        self.spend(hands)?;
        self.inner.tired = (self.inner.tired - 5).max(0);
        self.inner.peace = (self.inner.peace + 2).min(100);
        self.mark("walked", hands.world.day);
        Ok(self.last_event())
    }

    /// Finds out more about somebody. It takes strength, and who is asked about may hear of it.
    fn look(&mut self, hands: &mut Hands<'_, '_>, person: PersonId) -> Result<EventId, Refusal> {
        let known = self.bond_of(person).ok_or(Refusal::Gone)?.known;
        if known >= 3 {
            return Err(Refusal::Already);
        }
        access::pay(hands, 5 + i64::from(known) * 4)?;
        let day = hands.world.day;
        let mut random = hands.world.random(sp_core::random::stream::STORY, person.0 | 1 << 27);
        let heard = random.chance(20 + u32::from(known) * 15, 100);
        let event = self.last_event();
        if let Some(bond) = self.bond_mut(person) {
            bond.known += 1;
            bond.seen = day;
        }
        if heard {
            self.change_trust(hands, person, -7, event);
            self.mark("asked-around", day);
        }
        Ok(event)
    }

    pub fn has(&self, mark: &str) -> bool {
        self.marks.binary_search_by(|one| one.name.as_str().cmp(mark)).is_ok()
    }

    pub(crate) fn mark(&mut self, name: &str, day: Date) {
        if let Err(at) = self.marks.binary_search_by(|one| one.name.as_str().cmp(name)) {
            self.marks.insert(at, Mark { name: name.to_owned(), day });
        }
    }

    /// Something that is true now and was not before, or the other way round.
    pub fn state(&mut self, name: &str, on: bool, day: Date) {
        if on {
            self.mark(name, day);
        } else {
            self.marks.retain(|mark| mark.name != name);
        }
    }

    /// Something that the world did to the player, and that scenes remember.
    pub fn remember(&mut self, name: &str, day: Date) {
        self.mark(name, day);
        self.call(name, day.plus_days(1));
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
            && self.hard <= 2
            && self.packs.len() <= packs::MOST
            && self.packs.iter().all(|tag| packs::pack(tag).is_some())
            && self.calling.as_ref().is_none_or(callings::Calling::fits)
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
            && self.groups.len() == book::GROUPS.len()
            && self.groups.iter().all(|by| (-100..=100).contains(by))
            && self.stances.len() <= book::TOPICS.len()
            && self.knocks.len() <= access::MOST
            && self.knocks.iter().all(|one| known(one.who) && one.state < 4)
            && self.openings.len() <= 8
            && self.matters.len() <= matters::MOST
            && self.matters.iter().all(|one| known(one.keeper) && one.fits())
            && self.plans.len() <= plans::MOST
            && self.plans.iter().all(|one| one.fits(people))
            && self.plots.len() <= plans::MOST
            && self.plots.iter().all(|one| one.fits(people))
            && u32::from(self.party.mine) + u32::from(self.party.boss) + u32::from(self.party.rival) == 100
            && self.habits.len() == plans::habit::COUNT
            && self.families.len() <= families::MOST
            && self.families.iter().all(families::Family::fits)
            && self.scandals.len() <= public::MOST
            && self.scandals.iter().all(|one| one.fits(people))
            && (0..=1_000).contains(&self.body.health)
            && (0..=100).contains(&self.body.threat)
            && self.body.guard <= 2
            && self.body.ill <= 4
            && self.season.as_ref().is_none_or(|season| season.act <= 3 && season.since <= today)
            && self.told.len() <= 40
            && self.told.iter().all(|one| cast(&one.cast))
    }
}
