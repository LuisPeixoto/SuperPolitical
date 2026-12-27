//! What the player wants to get done. Everything is a process: it has steps, somebody who holds the paper, somebody who loses, and more than one way.

use std::sync::OnceLock;

use serde::Deserialize;
use sp_core::random::stream;
use sp_core::{Date, EventId, PersonId, codec};
use sp_government::Refusal;
use sp_government::state::Opened;

use crate::access::pay;
use crate::book::Texts;
use crate::{Hands, Story, Told};

/// Things going on and finished that are remembered.
pub const MOST: usize = 200;
/// Things that go on at the same time. Nobody can push more than this.
const AT_ONCE: usize = 3;
const DONE: u16 = 1_000;
/// The work of the rules that stands for something done for each service, in the order of the engine.
const BUILDS: [&str; 8] = ["clinic", "school", "bridge", "sewers", "solar", "network", "station", "homes"];

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Path {
    pub id: String,
    pub title: Texts,
    /// What it asks for and what it leaves behind, in one sentence.
    pub text: Texts,
    /// Who holds the paper, by who they are for the player.
    pub keeper: String,
    pub days: i32,
    /// Political strength, out of 100.
    pub strength: i64,
    /// How hard it is, from 0 to 100, before anybody helps.
    pub hard: i64,
    pub steps: Vec<Texts>,
    /// What each group thinks of doing it this way.
    #[serde(default)]
    pub likes: Vec<(String, i16)>,
    /// A line is crossed by who does it like this.
    #[serde(default)]
    pub cross: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Goal {
    pub id: String,
    pub title: Texts,
    pub text: Texts,
    pub offices: Vec<String>,
    /// The service of the town it changes, in the order of the engine, and by how many points.
    pub service: Option<usize>,
    #[serde(default)]
    pub points: u8,
    pub wins: Texts,
    pub loses: Texts,
    /// Fame when it is done, in thousandths.
    pub fame: i64,
    pub paths: Vec<Path>,
}

/// Something that can be begun until a day. After it, somebody else begins it and takes the credit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    pub goal: String,
    pub until: Date,
}

codec!(Opening { goal, until });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matter {
    pub goal: String,
    pub path: String,
    pub keeper: PersonId,
    pub since: Date,
    /// Out of a thousand.
    pub done: u16,
    /// Days it has been standing still. Zero is moving.
    pub still: u16,
    /// 0 goes on, 1 was done, 2 was given up, 3 failed and 4 was done by somebody else.
    pub state: u8,
    pub ended: Option<Date>,
}

codec!(Matter { goal, path, keeper, since, done, still, state, ended });

impl Matter {
    pub fn fits(&self) -> bool {
        self.done <= DONE && self.state <= 4 && goal(&self.goal).is_some_and(|goal| goal.path(&self.path).is_some())
    }
}

impl Goal {
    pub fn path(&self, id: &str) -> Option<&Path> {
        self.paths.iter().find(|path| path.id == id)
    }
}

pub fn goals() -> &'static [Goal] {
    static GOALS: OnceLock<Vec<Goal>> = OnceLock::new();
    GOALS.get_or_init(|| match serde_json::from_str(include_str!("../../../data/story/goals/goals.json")) {
        Ok(goals) => goals,
        // The file is part of the program, so this is a mistake of who wrote it, and the tests find it.
        Err(why) => unreachable!("data/story/goals/goals.json: {why}"),
    })
}

pub fn goal(id: &str) -> Option<&'static Goal> {
    goals().iter().find(|goal| goal.id == id)
}

impl Story {
    pub(crate) fn matter(&self, goal: &str) -> Option<usize> {
        self.matters.iter().position(|one| one.goal == goal && one.state == 0)
    }

    /// How likely a path is to arrive without falling, from 0 to 100: who holds the paper, how hard it is, and who is against.
    pub fn hope(&self, path: &Path) -> i64 {
        let keeper = self.bond(&path.keeper);
        let help =
            keeper.map_or(0, |bond| i64::from(bond.trust) / 3 + i64::from(bond.respect) / 5 + i64::from(bond.fear) / 6);
        let groups: i64 = path.likes.iter().map(|(group, by)| self.support(group) * i64::from(by.signum()) / 12).sum();
        (96 - path.hard + help + groups).clamp(3, 97)
    }

    pub(crate) fn begin_matter(&mut self, hands: &mut Hands<'_, '_>, id: &str, path: &str) -> Result<EventId, Refusal> {
        let at = self.openings.iter().position(|one| one.goal == id).ok_or(Refusal::Gone)?;
        let goal = goal(id).ok_or(Refusal::Gone)?;
        let path = goal.path(path).ok_or(Refusal::Gone)?;
        if self.matters.iter().filter(|one| one.state == 0).count() >= AT_ONCE {
            return Err(Refusal::NotNow);
        }
        let keeper = self.bond(&path.keeper).map(|bond| bond.person).ok_or(Refusal::Gone)?;
        pay(hands, path.strength)?;
        // Something large is answered by whoever loses with it, a few days later.
        if path.strength >= 10 && self.rested("counter", hands.world.day) {
            self.call("counter", hands.world.day.plus_days(6));
        }
        self.openings.remove(at);
        for (group, by) in &path.likes {
            self.sway(group, *by);
        }
        let day = hands.world.day;
        if let Some(line) = &path.cross {
            self.mark(line, day);
        }
        let old = self.matters.len().saturating_sub(MOST - 1);
        self.matters.drain(..old);
        self.matters.push(Matter {
            goal: id.to_owned(),
            path: path.id.clone(),
            keeper,
            since: day,
            done: 0,
            still: 0,
            state: 0,
            ended: None,
        });
        Ok(self.last_event())
    }

    /// Helps something that stopped, or makes it go faster.
    pub(crate) fn push(&mut self, hands: &mut Hands<'_, '_>, goal: &str, how: u8) -> Result<EventId, Refusal> {
        let at = self.matter(goal).ok_or(Refusal::Gone)?;
        let keeper = self.matters[at].keeper;
        let event = self.last_event();
        let by = match how {
            // Going there takes a part of the day, and people notice who comes in person.
            0 => {
                self.spend(hands)?;
                self.inner.tired = (self.inner.tired + 5).min(100);
                self.change_trust(hands, keeper, 3, event);
                70
            }
            1 => {
                pay(hands, 7)?;
                self.change_trust(hands, keeper, -4, event);
                110
            }
            2 => {
                let bond = self.bond_mut(keeper).ok_or(Refusal::Gone)?;
                if bond.owed < 15 {
                    return Err(Refusal::NotWanted);
                }
                bond.owed -= 15;
                130
            }
            _ => return Err(Refusal::Gone),
        };
        let one = &mut self.matters[at];
        one.still = 0;
        one.done = (one.done + by).min(DONE - 1);
        Ok(event)
    }

    pub(crate) fn drop_matter(&mut self, hands: &mut Hands<'_, '_>, goal: &str) -> Result<EventId, Refusal> {
        let at = self.matter(goal).ok_or(Refusal::Gone)?;
        self.end(hands, at, 2);
        Ok(self.last_event())
    }

    fn end(&mut self, hands: &mut Hands<'_, '_>, at: usize, state: u8) {
        let day = hands.world.day;
        let one = &mut self.matters[at];
        (one.state, one.ended) = (state, Some(day));
        let scene = match state {
            1 => "matter-done",
            3 => "matter-failed",
            _ => return,
        };
        self.told.push(Told { scene: scene.to_owned(), day, cast: vec![("keeper".to_owned(), one.keeper)] });
        if state == 1 && !self.due.iter().any(|due| due.scene == "matter-credit") {
            self.call("matter-credit", day.plus_days(2));
        }
    }

    /// A day of paper going from one desk to another. Most days it walks. Some days somebody puts it under another one.
    pub(crate) fn work(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        for at in 0..self.matters.len() {
            let one = self.matters[at].clone();
            let Some((goal, path)) = goal(&one.goal).and_then(|goal| Some((goal, goal.path(&one.path)?))) else {
                continue;
            };
            if one.state != 0 {
                continue;
            }
            let hope = self.hope(path);
            let mut random = hands.world.random(stream::STORY, 1 << 26 | at as u32);
            if one.still > 0 {
                self.matters[at].still += 1;
                // What nobody asks about for a season is filed.
                if one.still > 60 {
                    self.end(hands, at, 3);
                }
                continue;
            }
            // The harder it is, the more often a desk holds it.
            if random.chance((104 - hope) as u32, 2_600) {
                self.matters[at].still = 1;
                let scene = "paper-stuck";
                if !self.due.iter().any(|due| due.scene == scene) {
                    let cast = vec![("keeper".to_owned(), one.keeper)];
                    self.due.push(crate::Due { scene: scene.to_owned(), on: day, cast });
                }
                continue;
            }
            let pace = i64::from(DONE) * (70 + hope / 2) / (i64::from(path.days.max(1)) * 100);
            let done = (i64::from(one.done) + pace.max(1)).min(i64::from(DONE)) as u16;
            self.matters[at].done = done;
            if done == DONE {
                self.finish(hands, at, goal);
            }
        }
        self.offer(hands);
    }

    /// It is done, and the town is a little different from now on.
    fn finish(&mut self, hands: &mut Hands<'_, '_>, at: usize, goal: &Goal) {
        self.end(hands, at, 1);
        if let Some(me) = &mut hands.governments.me {
            me.fame = (me.fame + goal.fame).clamp(0, 1_000);
        }
        let home = hands.elections.career.as_mut().map(|career| {
            career.town = (i64::from(career.town) + goal.fame).clamp(0, 1_000) as i16;
            career.home
        });
        // What was done stays in the town as a work that opened, and gets old like any other when nobody takes care of it.
        let kind = goal
            .service
            .and_then(|service| BUILDS.get(service))
            .and_then(|id| hands.world.rules.works.iter().position(|work| work.id == *id));
        if let (Some(home), Some(kind)) = (home, kind) {
            let country = hands.world.geography.country_of(home);
            let condition = (goal.points * 10).clamp(30, 100);
            let since = hands.world.day;
            hands.governments.nations[country.index()].opened.push(Opened {
                kind: kind as u8,
                town: home.0,
                since,
                condition,
            });
            hands.governments.refresh(hands.world, country);
        }
        self.mark(&format!("did {}", goal.id), hands.world.day);
    }

    /// What can be begun. Each month brings something, and what waits too long is begun by somebody else.
    fn offer(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        let late: Vec<String> =
            self.openings.iter().filter(|one| one.until < day).map(|one| one.goal.clone()).collect();
        self.openings.retain(|one| one.until >= day);
        let rival = self.bond("rival").map(|bond| bond.person).filter(|&rival| hands.world.people.is_alive(rival));
        for goal in late {
            if let Some(rival) = rival.filter(|_| self.matters.len() < MOST) {
                let path = self::goal(&goal).and_then(|goal| goal.paths.first()).map(|path| path.id.clone());
                let Some(path) = path else { continue };
                let ended = Some(day);
                self.matters.push(Matter {
                    goal,
                    path,
                    keeper: rival,
                    since: day,
                    done: DONE,
                    still: 0,
                    state: 4,
                    ended,
                });
                self.told.push(Told { scene: "matter-taken".to_owned(), day, cast: vec![("rival".to_owned(), rival)] });
            }
        }
        let office = hands.governments.me.as_ref().map_or("none", |me| me.office.as_str()).to_owned();
        // Somebody who has just begun has something to do from the first days.
        let first = self.openings.is_empty() && self.matters.is_empty();
        if self.openings.len() >= 3 || !(first || day.days() % 23 == 0) {
            return;
        }
        let mut random = hands.world.random(stream::STORY, 1 << 25);
        let town = hands.elections.career.as_ref().map(|career| &hands.world.society.towns[career.home.index()]);
        for _ in 0..if first { 2 } else { 1 } {
            let free: Vec<&Goal> = goals()
                .iter()
                .filter(|goal| goal.offices.contains(&office))
                .filter(|goal| !self.openings.iter().any(|one| one.goal == goal.id))
                .filter(|goal| {
                    let last = self.matters.iter().rev().find(|one| one.goal == goal.id);
                    // What was done lasts. What somebody else did, or nobody, comes back sooner.
                    let rest = |one: &Matter| [0, 900, 150, 200, 260][usize::from(one.state)];
                    last.is_none_or(|one| one.ended.is_some_and(|end| day.days() - end.days() > rest(one)))
                })
                .collect();
            // What is missing the most in the town comes first.
            let weights: Vec<u32> = free
                .iter()
                .map(|goal| {
                    let offer = goal.service.zip(town).map_or(600, |(at, town)| i64::from(town.offer[at]));
                    (1_050 - offer.clamp(0, 1_000)) as u32
                })
                .collect();
            if free.is_empty() {
                return;
            }
            let goal = free[crate::circle::weighted(&mut random, &weights)];
            self.openings.push(Opening { goal: goal.id.clone(), until: day.plus_days(50 + random.below(50) as i32) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{CIRCLE, GROUPS};

    #[test]
    fn every_goal_can_be_reached_by_more_than_one_way() {
        let mut seen = std::collections::BTreeSet::new();
        for goal in goals() {
            assert!(seen.insert(&goal.id), "{} is written twice", goal.id);
            assert!(goal.paths.len() >= 2, "{} has one way only", goal.id);
            assert!(goal.service.is_none_or(|at| at < 8) && !goal.offices.is_empty(), "{}", goal.id);
            for path in &goal.paths {
                let from_offices = ["mayor-here", "governor-here"].contains(&path.keeper.as_str());
                assert!(CIRCLE.contains(&path.keeper.as_str()) || from_offices, "{}: who is {}?", goal.id, path.keeper);
                assert!((2..=5).contains(&path.steps.len()), "{}/{}", goal.id, path.id);
                assert!(path.likes.iter().all(|(group, _)| GROUPS.contains(&group.as_str())), "{}", goal.id);
                assert!(path.text.pt.split_whitespace().count() <= 24, "{}/{} is long", goal.id, path.id);
            }
        }
        for office in ["none", "councillor", "mayor", "governor", "legislator", "senator", "assembly", "head"] {
            assert!(
                goals().iter().filter(|goal| goal.offices.iter().any(|one| one == office)).count() >= 4,
                "{office}"
            );
        }
    }
}
