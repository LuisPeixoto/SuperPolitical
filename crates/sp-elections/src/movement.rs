//! People who organize for a cause (SOC-05, PER-11). What is missing makes a movement grow, an answer calms it, and one that nobody hears for a long
//! time can become a strike or turn violent.

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, ONE, Topic, scale, toward};
use sp_government::{Governments, Scene, View};
use sp_society::Service;

use crate::rules::{Cause, election_rules};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stage {
    /// People meet and talk.
    Grows,
    /// It fills the streets.
    Streets,
    /// It stops work.
    Strike,
    /// Part of it believes only in force.
    Radical,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movement {
    pub number: u32,
    pub cause: u8,
    pub country: CountryId,
    /// Its own name, when a player created it.
    pub name: String,
    /// How strong it is in the streets, in thousandths.
    pub strength: i64,
    pub people: i64,
    /// A `Stage`.
    pub stage: u8,
    pub since: Date,
    /// The last time it was in the news.
    pub shown: Date,
    /// How much it likes the player, in thousandths.
    pub bond: i64,
    pub led: bool,
    pub event: EventId,
}

codec!(Movement { number, cause, country, name, strength, people, stage, since, shown, bond, led, event });

/// How much the world gives a cause reasons to exist, from 0 to 100.
pub fn reason(scene: &View<'_>, country: CountryId, cause: &Cause) -> i64 {
    let climate = &scene.society.climates[country.index()];
    let nation = &scene.economy.nations[country.index()];
    let offer = |service: Service| (640 - i64::from(climate.average.offer[service.index()])) / 5;
    let anger = (500 - climate.mood[cause.crowd()]) / 5;
    let force = match cause.force.as_str() {
        "health" => offer(Service::Health),
        "education" => offer(Service::Education),
        "transport" => offer(Service::Transport),
        "water" => offer(Service::Water),
        "housing" => offer(Service::Housing),
        "safety" => offer(Service::Safety),
        "prices" => (nation.inflation() - 40_000) / 1_200,
        "jobs" => (nation.idle() - 60_000) / 1_500,
        "taxes" => 22 + nation.deficit().signum() * 6,
        _ => (520 - climate.trust) / 4,
    };
    (force.clamp(0, 70) + anger.clamp(-20, 40) + 12).clamp(0, 100)
}

/// A month of every movement. The country of the player has more of them, because somebody is looking.
pub fn month(
    scene: &mut Scene<'_>,
    governments: &mut Governments,
    list: &mut Vec<Movement>,
    next: &mut u32,
    home: Option<CountryId>,
) {
    let rules = election_rules();
    for country in scene.lived() {
        let mine = list.iter().filter(|one| one.country == country).count();
        let most = if home == Some(country) { 6 } else { 1 };
        let mut random = scene.random(stream::MOVEMENTS, country.0);
        if mine >= most || !random.chance(if home == Some(country) { 45 } else { 6 }, 100) {
            continue;
        }
        let Some(cause) = random.pick(&rules.causes) else { continue };
        let strong = reason(&scene.view(), country, cause);
        if strong < 24 || list.iter().any(|one| one.country == country && one.cause == cause.number) {
            continue;
        }
        begin(scene, list, next, country, cause, strong * 3, String::new(), 400);
    }
    let mut faded = Vec::new();
    for (at, movement) in list.iter_mut().enumerate() {
        let one = movement.clone();
        let Some(cause) = rules.cause(one.cause) else { continue };
        let mut random = scene.random(stream::MOVEMENTS, one.number | 1 << 30);
        let goal = reason(&scene.view(), one.country, cause) * 9 + if one.led { 160 } else { 0 };
        let luck = i64::from(random.below(61)) - 30;
        let trust = scene.society.climates[one.country.index()].trust;
        let strength = (toward(one.strength, goal, 9) + luck).clamp(0, 1000);
        let crowd = scene.society.climates[one.country.index()].sizes[cause.crowd()];
        let stage = match strength {
            780.. if trust < 330 && !one.led => Stage::Radical,
            760.. => Stage::Strike,
            520.. => Stage::Streets,
            _ => Stage::Grows,
        };
        movement.strength = strength;
        movement.people = scale(crowd, strength * strength / 1000, 26_000).max(200);
        movement.stage = stage as u8;
        if stage as u8 > Stage::Grows as u8 && scene.day.days() - movement.shown.days() > 150 {
            movement.shown = scene.day;
            let people = movement.people / 6;
            let event = march(scene, one.country, cause, people, one.event);
            movement.event = event;
            let government = &mut governments.nations[one.country.index()];
            government.said[cause.crowd()] = (government.said[cause.crowd()] - 14).max(-150);
            government.trust -= if stage == Stage::Radical { 12 } else { 3 };
        }
        if strength < 90 {
            faded.push(at);
        }
    }
    for at in faded.into_iter().rev() {
        let one = list.remove(at);
        end(scene, &one);
    }
    list.retain(|one| rules.cause(one.cause).is_some());
}

#[expect(clippy::too_many_arguments, reason = "a movement is born with all of it")]
pub fn begin(
    scene: &mut Scene<'_>,
    list: &mut Vec<Movement>,
    next: &mut u32,
    country: CountryId,
    cause: &Cause,
    strength: i64,
    name: String,
    bond: i64,
) -> EventId {
    let topic = topic_of(cause);
    let event = scene.write(
        News::of(EventKind::MovementBegan, country)
            .because(Because::Of(topic))
            .because(Because::Of(Topic::Mood))
            .with(EffectKind::Cause, cause.number.into()),
    );
    let crowd = scene.society.climates[country.index()].sizes[cause.crowd()];
    list.push(Movement {
        number: *next,
        cause: cause.number,
        country,
        name,
        strength,
        people: scale(crowd, strength * strength / 1000, 26_000).max(200),
        stage: Stage::Grows as u8,
        since: scene.day,
        shown: scene.day,
        bond,
        led: false,
        event,
    });
    *next += 1;
    event
}

/// A day in the streets.
pub fn march(scene: &mut Scene<'_>, country: CountryId, cause: &Cause, people: i64, why: EventId) -> EventId {
    scene.write(
        News::of(EventKind::MovementMarched, country)
            .because(Because::Event(why))
            .because(Because::Of(topic_of(cause)))
            .about(Topic::Mood)
            .with(EffectKind::Cause, cause.number.into())
            .with(EffectKind::People, people),
    )
}

fn end(scene: &mut Scene<'_>, one: &Movement) {
    scene.write(
        News::of(EventKind::MovementFaded, one.country)
            .because(Because::Event(one.event))
            .with(EffectKind::Cause, one.cause.into()),
    );
}

/// A law that answers a movement takes away its reason.
pub fn answered(list: &mut [Movement], country: CountryId, law: &str) {
    for one in list.iter_mut().filter(|one| one.country == country) {
        if election_rules().cause(one.cause).is_some_and(|cause| cause.law == law) {
            one.strength = one.strength * 45 / 100;
        }
    }
}

fn topic_of(cause: &Cause) -> Topic {
    match cause.force.as_str() {
        "health" => Topic::Health,
        "safety" => Topic::Crime,
        "prices" => Topic::Prices,
        "jobs" => Topic::Jobs,
        "taxes" => Topic::Budget,
        "trust" => Topic::Government,
        _ => Topic::Works,
    }
}

/// How close the ideas of somebody are to a cause, in thousandths.
pub fn closeness(cause: &Cause, beliefs: &[u8]) -> i64 {
    let far = (i64::from(beliefs[0]) - 50 - cause.economy).abs() + (i64::from(beliefs[1]) - 50 - cause.customs).abs();
    (900 - far * 7).clamp(60, 950)
}

pub fn fits(one: &Movement, countries: usize, today: Date, next: EventId) -> bool {
    one.country.index() < countries
        && election_rules().cause(one.cause).is_some()
        && (0..=1000).contains(&one.strength)
        && (0..=1000).contains(&one.bond)
        && one.name.chars().count() <= 40
        && one.since <= today
        && one.event < next
        && one.people >= 0
        && one.people < ONE * 10_000
}
