//! What the player does with their life. Eight ways to live, each with something to do every day, a weapon, a danger, and people who look up or away.

use std::sync::OnceLock;

use serde::Deserialize;
use sp_core::{Date, EventId, codec};
use sp_government::Refusal;

use crate::book::{Effect, Texts};
use crate::stage::Cast;
use crate::{Hands, Story};

/// Name in the trade where each rank begins.
const RANKS: [i16; 4] = [0, 25, 50, 75];
const PERIL: i16 = 70;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Craft {
    pub pt: String,
    pub en: String,
    pub hint: Texts,
    pub name: i16,
    pub danger: i16,
    /// Days until it can be done again.
    pub every: i32,
    #[serde(rename = "do")]
    pub effects: Vec<Effect>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Way {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub arm: Texts,
    pub peril: Texts,
    pub ranks: Vec<Texts>,
    /// The group that looks at who lives like this.
    pub own: String,
    /// What is done every day, the weapon, and what keeps danger away.
    pub acts: Vec<Craft>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calling {
    pub way: u8,
    pub since: Date,
    /// What others of the trade think, and how near the danger is, out of 100.
    pub name: i16,
    pub danger: i16,
    /// The day of the last time of each act, or zero.
    pub used: Vec<i32>,
}

codec!(Calling { way, since, name, danger, used });

pub fn ways() -> &'static [Way] {
    static WAYS: OnceLock<Vec<Way>> = OnceLock::new();
    WAYS.get_or_init(|| match serde_json::from_str(include_str!("../../../data/story/goals/callings.json")) {
        Ok(ways) => ways,
        // The file is part of the program, so this is a mistake of who wrote it, and the tests find it.
        Err(why) => unreachable!("data/story/goals/callings.json: {why}"),
    })
}

impl Calling {
    pub fn rank(&self) -> usize {
        RANKS.iter().rposition(|&from| self.name >= from).unwrap_or(0)
    }

    pub fn way(&self) -> &'static Way {
        &ways()[usize::from(self.way)]
    }

    pub fn fits(&self) -> bool {
        usize::from(self.way) < ways().len()
            && (0..=100).contains(&self.name)
            && (0..=100).contains(&self.danger)
            && self.used.len() == self.way().acts.len()
    }
}

impl Story {
    /// Begins to live another way. What others think of the last one does not come along.
    pub(crate) fn live_as(&mut self, hands: &Hands<'_, '_>, way: u8) -> Result<EventId, Refusal> {
        let found = ways().get(usize::from(way)).ok_or(Refusal::OutOfLimits)?;
        if self.calling.as_ref().is_some_and(|one| one.way == way) {
            return Err(Refusal::Already);
        }
        let day = hands.world.day;
        if self.calling.as_ref().is_some_and(|one| day.days() - one.since.days() < 180) {
            return Err(Refusal::NotNow);
        }
        self.calling = Some(Calling { way, since: day, name: 8, danger: 0, used: vec![0; found.acts.len()] });
        Ok(self.last_event())
    }

    /// Something of the trade. It takes a part of the day, as everything that matters.
    pub(crate) fn craft(&mut self, hands: &mut Hands<'_, '_>, act: u8) -> Result<EventId, Refusal> {
        let day = hands.world.day;
        let calling = self.calling.as_ref().ok_or(Refusal::Gone)?;
        let craft = calling.way().acts.get(usize::from(act)).ok_or(Refusal::OutOfLimits)?;
        let used = calling.used[usize::from(act)];
        if used != 0 && day.days() - used < craft.every {
            return Err(Refusal::Already);
        }
        self.spend(hands)?;
        let event = self.last_event();
        for effect in &craft.effects {
            self.apply(hands, effect, &Cast::new(), event);
        }
        let Some(calling) = &mut self.calling else { return Ok(event) };
        let before = calling.rank();
        calling.used[usize::from(act)] = day.days();
        calling.name = (calling.name + craft.name).clamp(0, 100);
        calling.danger = (calling.danger + craft.danger).clamp(0, 100);
        let (rank, id) = (calling.rank(), &calling.way().id);
        let peril = calling.danger >= PERIL;
        if peril {
            calling.danger = 40;
        }
        if act == 1 && self.rested(&format!("{id}-arm"), day) {
            self.call(&format!("{id}-arm"), day.plus_days(1));
        }
        if peril {
            self.call(&format!("{id}-peril"), day.plus_days(2));
        }
        if rank > before {
            self.call("craft-rise", day.plus_days(1));
            self.sway(&ways()[usize::from(self.calling.as_ref().map_or(0, |one| one.way))].own, 10);
        }
        Ok(event)
    }

    /// Starts that were written before: a councillor in trouble, a governor with no money and a premier with one vote.
    pub(crate) fn open_with(&mut self, hands: &mut Hands<'_, '_>, start: u8) -> Result<EventId, Refusal> {
        let day = hands.world.day;
        let scene = *["start-council", "start-governor", "start-premier"]
            .get(usize::from(start))
            .ok_or(Refusal::OutOfLimits)?;
        if day.days() - self.since.days() > 1 || self.has("ready-start") {
            return Err(Refusal::NotNow);
        }
        self.mark("ready-start", day);
        self.call(scene, day);
        self.tension = 58;
        let group = ["elders", "servants", "press"][usize::from(start)];
        self.sway(group, -24);
        if let Some(me) = &mut hands.governments.me {
            me.capital = me.capital * [60, 50, 30][usize::from(start)] / 100;
        }
        self.cards.clear();
        self.plan(hands);
        Ok(self.last_event())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{GROUPS, book};

    #[test]
    fn every_way_to_live_has_a_day_a_weapon_and_a_danger() {
        assert_eq!(ways().len(), 8);
        for way in ways() {
            assert_eq!((way.ranks.len(), way.acts.len()), (4, 3), "{}", way.id);
            assert!(GROUPS.contains(&way.own.as_str()), "{}", way.id);
            assert!(way.acts[1].danger > 0 && way.acts[2].danger < 0, "{}", way.id);
            for scene in ["arm", "peril"] {
                assert!(book().scene(&format!("{}-{scene}", way.id)).is_some(), "{} {scene}", way.id);
            }
        }
    }
}
