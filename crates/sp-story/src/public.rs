//! What a life in public does to who lives it: scandals that begin with something that was really done, speeches that each part of the room hears in its own
//! way, a body that gets tired and ill, threats, and the season of each office.

use sp_core::random::stream;
use sp_core::{Date, EventId, PersonId, codec};
use sp_government::Refusal;

use crate::access::{pay, rank};
use crate::book::{GROUPS, TOPICS};
use crate::{Due, Hands, Story, Told};

pub const MOST: usize = 40;

/// The steps of a scandal.
pub mod step {
    pub const WHISPER: u8 = 0;
    pub const PAPER: u8 = 1;
    pub const INQUIRY: u8 = 2;
    pub const HEARING: u8 = 3;
    pub const OVER: u8 = 4;
}

/// What somebody says happened.
pub mod version {
    pub const TRUTH: u8 = 0;
    pub const SMALLER: u8 = 1;
    pub const LARGER: u8 = 2;
    pub const SOMEBODY_ELSE: u8 = 3;
    pub const COUNT: u8 = 4;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scandal {
    /// The line that was crossed. Nobody is accused of what they did not do, at least at the start.
    pub line: String,
    pub step: u8,
    /// How much people talk about it, out of 100.
    pub heat: i16,
    pub since: Date,
    pub next: Date,
    /// Who knows, and what each one says.
    pub versions: Vec<(PersonId, u8)>,
    /// What the player answered: 0 nothing yet, 1 the truth, 2 it is a lie, 3 it was somebody else, 4 paid for silence.
    pub answer: u8,
    /// 0 goes on, 1 survived, 2 survived with a scar and 3 lost.
    pub end: u8,
}

codec!(Scandal { line, step, heat, since, next, versions, answer, end });

impl Scandal {
    pub fn fits(&self, people: usize) -> bool {
        self.step <= step::OVER
            && (0..=100).contains(&self.heat)
            && self.versions.len() <= 8
            && self.versions.iter().all(|(who, version)| who.index() < people && *version < version::COUNT)
            && self.answer <= 4
            && self.end <= 3
    }
}

/// The body and what surrounds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    /// Out of a thousand.
    pub health: i16,
    /// 0 nothing, 1 the heart, 2 the back, 3 the nerves and 4 something with a long name.
    pub ill: u8,
    /// How many people would like to hurt the player, out of 100.
    pub threat: i16,
    /// 0 none, 1 a car behind and 2 walls everywhere.
    pub guard: u8,
}

codec!(Body { health, ill, threat, guard });

impl Default for Body {
    fn default() -> Self {
        Self { health: 820, ill: 0, threat: 4, guard: 0 }
    }
}

/// An office from the first day to the last one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Season {
    pub office: String,
    pub since: Date,
    /// 0 the opening, 1 the test, 2 the crisis and 3 the end.
    pub act: u8,
}

codec!(Season { office, since, act });

/// What a speech is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words {
    pub theme: u8,
    pub promise: u8,
    pub enemy: u8,
    pub tone: u8,
}

pub const PROMISES: u8 = 5;
pub const ENEMIES: u8 = 6;
pub const TONES: u8 = 4;

/// What each group hears in each part of a speech, in the order of `book::GROUPS`.
const THEMES: [[i16; 8]; 8] = [
    [2, 7, 0, 0, 1, -5, 0, 0],
    [7, -7, 0, 3, 0, 4, -3, 1],
    [0, 4, 3, -6, 5, -1, 9, 0],
    [6, 4, 0, 1, 1, 2, 0, 0],
    [-2, -5, 1, 8, 1, 0, 0, 3],
    [2, 0, 1, 6, 3, 6, 0, 1],
    [0, 0, 0, 3, 0, 0, -2, 9],
    [1, 0, 0, 0, 0, 1, 0, -1],
];
const HOPES: [[i16; 8]; PROMISES as usize] = [
    [6, -2, 0, 2, 1, 2, 0, 0],
    [1, 6, 0, 0, 0, -5, 0, 0],
    [0, 1, 2, -2, 5, 0, 5, 0],
    [1, 0, 7, -3, 4, 0, 1, 0],
    [0, 0, 0, 2, 0, 0, 0, 5],
];
const FOES: [[i16; 8]; ENEMIES as usize] = [
    [0; 8],
    [4, -9, 0, 3, 0, 1, 0, 0],
    [2, 3, 1, 2, 2, -6, 0, 2],
    [1, 1, 3, -2, 3, 0, 5, 0],
    [1, 2, 2, -1, 2, 0, 1, -11],
    [2, 1, 0, 0, 1, 0, 0, 0],
];
/// Calm, fire, tears and jokes: how much it moves people, for each group.
const VOICES: [[i16; 8]; TONES as usize] =
    [[2, 6, 3, -2, 5, 4, 3, 4], [6, -4, 1, 5, -1, 0, 2, -2], [4, -1, 6, 1, 6, 2, 0, -3], [3, 0, -1, 7, 1, 1, 0, 5]];

impl Words {
    pub fn fits(self) -> bool {
        usize::from(self.theme) < TOPICS.len() && self.promise < PROMISES && self.enemy < ENEMIES && self.tone < TONES
    }

    /// What each group feels at each of the four parts of the speech.
    pub fn heard(self) -> [[i16; 8]; 4] {
        [
            VOICES[usize::from(self.tone)],
            THEMES[usize::from(self.theme)],
            HOPES[usize::from(self.promise)],
            FOES[usize::from(self.enemy)],
        ]
    }
}

impl Story {
    /// A day in public.
    pub(crate) fn be_seen(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        self.change_season(hands);
        for at in 0..self.scandals.len() {
            if self.scandals[at].step < step::OVER && self.scandals[at].next <= day {
                self.step_scandal(hands, at);
            }
        }
        if day.parts().2 == 9 {
            self.surface(hands);
            self.live_in_a_body(hands);
        }
    }

    /// Something that was done and hidden comes up, one day. More people who know make it sooner.
    fn surface(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        if self.scandals.iter().any(|one| one.step < step::OVER) {
            return;
        }
        let office = hands.governments.me.as_ref().map(|me| me.office.as_str());
        let lines: Vec<(String, Date)> = self
            .marks
            .iter()
            .filter(|mark| crate::book::lines().contains(mark.name.as_str()))
            .filter(|mark| !self.scandals.iter().any(|one| one.line == mark.name))
            .map(|mark| (mark.name.clone(), mark.day))
            .collect();
        let mut random = hands.world.random(stream::STORY, 1 << 16);
        let Some((line, done)) = random.pick(&lines).cloned() else { return };
        // The higher the office, the more people look. A year of silence is not forgiveness.
        let old = ((day.days() - done.days()) / 30).clamp(0, 40) as u32;
        if old < 2 || !random.chance(3 + rank(office) as u32 * 2 + old / 8, 100) {
            return;
        }
        let mut versions = Vec::new();
        for key in ["aide", "chief", "rival", "reporter", "boss", "donor"] {
            let Some(bond) = self.bond(key).filter(|bond| hands.world.people.is_alive(bond.person)) else { continue };
            let honest = hands.world.traits(bond.person).nature[1];
            let says = match (key, bond.trust) {
                ("reporter", _) => version::TRUTH,
                (_, ..-25) => version::LARGER,
                (_, 40..) if honest < 60 => version::SOMEBODY_ELSE,
                (_, 15..) => version::SMALLER,
                _ => version::TRUTH,
            };
            versions.push((bond.person, says));
        }
        let old = self.scandals.len().saturating_sub(MOST - 1);
        self.scandals.drain(..old);
        self.scandals.push(Scandal {
            line,
            step: 0,
            heat: 14,
            since: day,
            next: day.plus_days(6),
            versions,
            answer: 0,
            end: 0,
        });
        self.tell_scandal(hands, "scandal-whisper");
    }

    fn tell_scandal(&mut self, hands: &Hands<'_, '_>, scene: &str) {
        let day = hands.world.day;
        if !self.due.iter().any(|due| due.scene == scene) {
            self.due.push(Due { scene: scene.to_owned(), on: day.plus_days(1), cast: Vec::new() });
        }
    }

    fn step_scandal(&mut self, hands: &mut Hands<'_, '_>, at: usize) {
        let day = hands.world.day;
        let press = self.support("press") as i16;
        let one = &mut self.scandals[at];
        one.step += 1;
        one.next = day.plus_days([6, 16, 28, 21, 1][usize::from(one.step)]);
        // The truth cools it. A denial keeps it warm, and it is worse when somebody has the paper.
        let truth =
            one.versions.iter().filter(|(_, says)| matches!(*says, version::TRUTH | version::LARGER)).count() as i16;
        let by = match one.answer {
            1 => -22,
            2 => 10 + truth * 4,
            3 => 6 + truth * 2,
            4 => -6 + truth * 3,
            _ => 9,
        };
        one.heat = (one.heat + 12 + by - press / 9).clamp(0, 100);
        let (now, heat) = (one.step, one.heat);
        // What nobody talks about any more ends without an end.
        if heat < 12 && now < step::OVER {
            self.end_scandal(hands, at, 1);
            return;
        }
        match now {
            step::PAPER => self.tell_scandal(hands, "scandal-paper"),
            step::INQUIRY if heat > 34 => self.tell_scandal(hands, "scandal-inquiry"),
            step::HEARING if heat > 46 => self.tell_scandal(hands, "scandal-hearing"),
            step::OVER => {
                let end = match heat {
                    ..40 => 1,
                    40..72 => 2,
                    _ => 3,
                };
                self.end_scandal(hands, at, end);
            }
            _ => {}
        }
    }

    fn end_scandal(&mut self, hands: &mut Hands<'_, '_>, at: usize, end: u8) {
        let one = &mut self.scandals[at];
        (one.step, one.end) = (step::OVER, end);
        let (strength, fame) = [(0, 0), (0, 4), (14, -26), (38, -90)][usize::from(end)];
        self.cost(hands, strength, fame);
        self.mark(
            ["", "survived-scandal", "scarred-by-scandal", "broken-by-scandal"][usize::from(end)],
            hands.world.day,
        );
        self.told.push(Told { scene: "scandal-over".to_owned(), day: hands.world.day, cast: Vec::new() });
        if end == 3 {
            self.tell_scandal(hands, "scandal-lost");
        }
    }

    pub(crate) fn cost(&mut self, hands: &mut Hands<'_, '_>, strength: i64, fame: i64) {
        if let Some(me) = &mut hands.governments.me {
            me.capital = (me.capital - strength * 1_000).clamp(0, 100_000);
            me.fame = (me.fame + fame).clamp(0, 1_000);
        }
        if let Some(career) = &mut hands.elections.career {
            career.strength = (career.strength - strength * 1_000).clamp(0, 100_000);
            career.town = (i64::from(career.town) + fame).clamp(0, 1_000) as i16;
        }
    }

    /// The answer to a scandal, given once and remembered.
    pub(crate) fn respond(&mut self, hands: &mut Hands<'_, '_>, how: u8) -> Result<EventId, Refusal> {
        let at = self.scandals.iter().position(|one| one.step < step::OVER).ok_or(Refusal::Gone)?;
        if !(1..=4).contains(&how) {
            return Err(Refusal::OutOfLimits);
        }
        // Who lied first can still tell the truth. The other way does not exist.
        if self.scandals[at].answer == 1 || self.scandals[at].answer == how {
            return Err(Refusal::Already);
        }
        let day = hands.world.day;
        match how {
            1 => {
                self.inner.peace = (self.inner.peace + 12).min(100);
                self.sway("press", 5);
                self.mark("confessed", day);
            }
            2 => {
                self.inner.peace = (self.inner.peace - 8).max(0);
                self.mark("lied-in-public", day);
            }
            3 => {
                self.inner.peace = (self.inner.peace - 12).max(0);
                self.mark("blamed-friend", day);
                if let Some(chief) = self.bond("chief").map(|bond| bond.person) {
                    let event = self.last_event();
                    self.change_trust(hands, chief, -34, event);
                }
            }
            _ => {
                pay(hands, 14)?;
                self.mark("paid-for-silence", day);
            }
        }
        let one = &mut self.scandals[at];
        one.heat = (one.heat + [0, 6, -8, -4, -12][usize::from(how)]).clamp(0, 100);
        one.answer = how;
        Ok(self.last_event())
    }

    /// Four parts, eight groups, and one of them always leaves before the end.
    pub(crate) fn speak(&mut self, hands: &mut Hands<'_, '_>, words: Words) -> Result<EventId, Refusal> {
        if !words.fits() {
            return Err(Refusal::OutOfLimits);
        }
        let day = hands.world.day;
        if self.spoke.is_some_and(|last| day.days() - last.days() < 12) {
            return Err(Refusal::NotNow);
        }
        self.spend(hands)?;
        self.spoke = Some(day);
        let heard = words.heard();
        for (at, group) in GROUPS.into_iter().enumerate() {
            // Whoever already likes the player hears better.
            let sum: i16 = heard.iter().map(|part| part[at]).sum();
            let ear = 100 + self.support(group) as i16 / 2;
            self.sway(group, sum * ear / 160);
        }
        let event = self.last_event();
        let topic = TOPICS[usize::from(words.theme)];
        let side = if words.enemy == 0 { 1 } else { -1 };
        self.stand(hands, topic, side, event);
        self.inner.tired = (self.inner.tired + 7).min(100);
        let moved: i16 = heard.iter().flatten().sum();
        self.cost(hands, 0, i64::from(moved / 9).clamp(-8, 14));
        if words.tone == 1 {
            self.tension = (self.tension + 6).min(100);
            self.body.threat = (self.body.threat + 3).min(100);
        }
        Ok(event)
    }

    fn live_in_a_body(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(player) = hands.world.people.player().map(|player| player.person) else { return };
        let day = hands.world.day;
        let age = i64::from(hands.world.people.age(player, day));
        let rank = rank(hands.governments.me.as_ref().map(|me| me.office.as_str())) as i16;
        let mut random = hands.world.random(stream::STORY, 1 << 15);
        let goal = 960
            - (age - 30).max(0) * 7
            - self.inner.tired * 3
            - (100 - self.inner.peace)
            - i64::from(self.has("pills")) * 40;
        let body = &mut self.body;
        body.health = sp_core::toward(i64::from(body.health), goal.clamp(60, 1_000), 9) as i16;
        body.threat = sp_core::toward(i64::from(body.threat), i64::from(rank * 7) + self.tension / 5, 7) as i16;
        if body.ill > 0 {
            if random.chance(1, 5) {
                body.ill = 0;
            }
        } else if random.chance((1_050 - i32::from(body.health)).max(0) as u32, 14_000) {
            body.ill = 1 + random.below(4) as u8;
            self.call("body-ill", day.plus_days(1));
        }
        let danger = (self.body.threat - i16::from(self.body.guard) * 22).max(0) as u32;
        if danger > 24 && random.chance(danger, 900) && self.rested("body-attack", day) {
            self.call("body-attack", day.plus_days(2));
        } else if danger > 14 && self.rested("body-threat", day) && random.chance(1, 6) {
            self.call("body-threat", day.plus_days(1));
        }
    }

    pub(crate) fn protect(&mut self, hands: &mut Hands<'_, '_>, guard: u8) -> Result<EventId, Refusal> {
        if guard > 2 {
            return Err(Refusal::OutOfLimits);
        }
        if guard == self.body.guard {
            return Err(Refusal::Already);
        }
        if guard > self.body.guard {
            pay(hands, 3)?;
        }
        // Behind glass, everybody is farther: the street, the family and the ones who tell the truth.
        if guard == 2 {
            self.sway("workers", -4);
            self.sway("youth", -4);
            if let Some(player) = hands.world.people.player().map(|player| player.person) {
                hands.lives.closer(player, -6);
            }
        }
        self.body.guard = guard;
        Ok(self.last_event())
    }

    /// Each office is a season: it opens, it is tested, it has its crisis and it ends.
    fn change_season(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        let office = hands.governments.me.as_ref().map_or("none", |me| me.office.as_str()).to_owned();
        let same = self.season.as_ref().is_some_and(|season| season.office == office);
        if !same {
            let first = self.season.is_none();
            self.season = Some(Season { office: office.clone(), since: day, act: 0 });
            if !first {
                self.call(if office == "none" { "season-after" } else { "season-opens" }, day.plus_days(1));
            }
            return;
        }
        let Some(season) = &mut self.season else { return };
        let months = (day.days() - season.since.days()) / 30;
        let act = match months {
            ..9 => 0,
            9..24 => 1,
            24..39 => 2,
            _ => 3,
        };
        if act == season.act {
            return;
        }
        season.act = act;
        if office != "none" {
            let scene = ["season-opens", "season-test", "season-crisis", "season-end"][usize::from(act)];
            self.call(scene, day);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_speech_pleases_everybody() {
        let mut best = i16::MIN;
        for theme in 0..8 {
            for promise in 0..PROMISES {
                for enemy in 0..ENEMIES {
                    for tone in 0..TONES {
                        let heard = Words { theme, promise, enemy, tone }.heard();
                        let sums: Vec<i16> = (0..8).map(|group| heard.iter().map(|part| part[group]).sum()).collect();
                        // Somebody always gets much less than the ones who like it the most.
                        let (most, least) = (sums.iter().max().unwrap(), sums.iter().min().unwrap());
                        assert!(most - least >= 6, "{theme} {promise} {enemy} {tone}: {sums:?}");
                        best = best.max(sums.iter().sum());
                    }
                }
            }
        }
        assert!(best < 60, "a speech that wins everything: {best}");
    }
}
