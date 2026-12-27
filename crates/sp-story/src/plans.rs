//! What the others want while the player lives: plans with steps and clues, plots of the player with people who fail each in their own way, the party
//! from the inside, and ties that change without anybody asking.

use sp_core::random::stream;
use sp_core::{Date, EventId, PersonId, codec};
use sp_government::Refusal;

use crate::access::pay;
use crate::circle::{secret, want};
use crate::{Due, Hands, Story, Told};

/// Plans that are remembered, of others and of the player.
pub const MOST: usize = 80;
/// Steps of a plan until it strikes.
pub const STEPS: u8 = 4;
/// What a plot needs to be ready.
pub const READY: u16 = 1_000;

pub mod aim {
    /// The party of the player.
    pub const PARTY: u8 = 0;
    /// The office of the player, or the one they want.
    pub const SEAT: u8 = 1;
    pub const RUIN: u8 = 2;
    pub const RICHES: u8 = 3;
    /// A family or a secret to protect.
    pub const SHIELD: u8 = 4;
    pub const COUNT: u8 = 5;
}

/// How the player answers people. The ones who plan learn it.
pub mod habit {
    pub const DEALS: usize = 0;
    pub const THREATS: usize = 1;
    pub const HONEST: usize = 2;
    pub const COUNT: usize = 3;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub who: PersonId,
    pub aim: u8,
    pub step: u8,
    pub since: Date,
    pub next: Date,
    /// What the player has of it: 0 nothing, 1 a rumour, 2 a clue and 3 proof.
    pub clue: u8,
    /// 0 goes on, 1 worked and 2 was stopped.
    pub state: u8,
}

codec!(Plan { who, aim, step, since, next, clue, state });

/// Where a plot of the player has to go through. Nobody falls because a person decided it alone.
pub mod through {
    pub const VOTE: u8 = 0;
    pub const JUDGE: u8 = 1;
    pub const PRESS: u8 = 2;
    pub const PARTY: u8 = 3;
    pub const COUNT: u8 = 4;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plot {
    pub target: PersonId,
    pub through: u8,
    pub partners: Vec<PersonId>,
    pub ready: u16,
    /// How much the target already heard, out of 100.
    pub heard: u8,
    pub since: Date,
    /// 0 goes on, 1 worked, 2 failed and 3 was called off.
    pub state: u8,
}

codec!(Plot { target, through, partners, ready, heard, since, state });

/// The party from the inside, in delegates out of a hundred.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Party {
    pub mine: u8,
    pub boss: u8,
    pub rival: u8,
    pub convention: Date,
}

codec!(Party { mine, boss, rival, convention });

impl Party {
    pub fn new(day: Date) -> Self {
        Self { mine: 8, boss: 58, rival: 34, convention: day.plus_days(300) }
    }

    /// Delegates change sides. What one wins, the others lose.
    pub(crate) fn win(&mut self, by: i16) {
        let mine = (i16::from(self.mine) + by).clamp(2, 92);
        let left = 100 - mine;
        let others = i16::from(self.boss) + i16::from(self.rival);
        let boss = (left * i16::from(self.boss) / others.max(1)).clamp(2, left - 2);
        (self.mine, self.boss, self.rival) = (mine as u8, boss as u8, (left - boss) as u8);
    }
}

/// Who makes plans, by who they are for the player.
const PLANNERS: [&str; 5] = ["rival", "boss", "donor", "chief", "reporter"];

impl Plan {
    pub fn fits(&self, people: usize) -> bool {
        self.who.index() < people && self.aim < aim::COUNT && self.step <= STEPS && self.clue <= 3 && self.state < 3
    }

    pub fn against_player(&self) -> bool {
        matches!(self.aim, aim::PARTY | aim::SEAT | aim::RUIN)
    }
}

impl Plot {
    pub fn fits(&self, people: usize) -> bool {
        self.target.index() < people
            && self.through < through::COUNT
            && self.partners.len() <= 4
            && self.partners.iter().all(|one| one.index() < people)
            && self.ready <= READY
            && self.heard <= 100
            && self.state < 4
    }
}

impl Story {
    /// A day of what others do.
    pub(crate) fn scheme(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        self.inherit(hands);
        for at in 0..self.plans.len() {
            if self.plans[at].state == 0 && self.plans[at].next <= day {
                self.step_plan(hands, at);
            }
        }
        if day.days() % 17 == 0 {
            self.new_plan(hands);
        }
        for at in 0..self.plots.len() {
            if self.plots[at].state == 0 {
                self.step_plot(hands, at);
            }
        }
        if day.parts().2 == 1 {
            self.weave(hands);
            self.party_month(hands);
        }
    }

    fn new_plan(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        let mut random = hands.world.random(stream::STORY, 1 << 24);
        let key = PLANNERS[random.below(PLANNERS.len() as u32) as usize];
        let Some(bond) = self.bond(key).filter(|bond| hands.world.people.is_alive(bond.person)).cloned() else {
            return;
        };
        let busy = self.plans.iter().any(|one| one.who == bond.person && one.state == 0);
        let tired = self
            .plans
            .iter()
            .rev()
            .find(|one| one.who == bond.person)
            .is_some_and(|one| day.days() - one.next.days() < 120);
        if busy || tired {
            return;
        }
        // Who hates plans to ruin, who wants power plans to take, and the others look after themselves.
        let aim = match (bond.trust, bond.wants) {
            (..-30, _) | (_, want::REVENGE) => aim::RUIN,
            (_, want::POWER | want::RECOGNITION) if key == "rival" || key == "boss" => {
                [aim::PARTY, aim::SEAT][random.below(2) as usize]
            }
            (_, want::MONEY) => aim::RICHES,
            _ => aim::SHIELD,
        };
        // A friend does not plan against a friend.
        if bond.trust > 45 && matches!(aim, aim::RUIN | aim::PARTY | aim::SEAT) {
            return;
        }
        let old = self.plans.len().saturating_sub(MOST - 1);
        self.plans.drain(..old);
        let next = day.plus_days(self.pace(&mut random));
        self.plans.push(Plan { who: bond.person, aim, step: 0, since: day, next, clue: 0, state: 0 });
    }

    /// They learn who they are dealing with: whoever is always the same is easier to plan against.
    fn pace(&self, random: &mut sp_core::Random) -> i32 {
        let known = self.habits.iter().copied().max().unwrap_or(0).min(20);
        22 + random.below(26) as i32 - i32::from(known) / 2
    }

    fn step_plan(&mut self, hands: &mut Hands<'_, '_>, at: usize) {
        let day = hands.world.day;
        let mut random = hands.world.random(stream::STORY, 1 << 23 | at as u32);
        let plan = self.plans[at].clone();
        if !hands.world.people.is_alive(plan.who) {
            self.plans[at].state = 2;
            return;
        }
        let wait = self.pace(&mut random);
        let one = &mut self.plans[at];
        one.step += 1;
        one.next = day.plus_days(wait);
        // Every step leaves something behind. Later it is always possible to say when it could have been seen.
        if random.chance(62, 100) && one.clue < 2 {
            one.clue += 1;
            let scene = if one.clue == 1 { "plan-rumour" } else { "plan-clue" };
            if plan.against_player() {
                self.told.push(Told { scene: scene.to_owned(), day, cast: vec![("who".to_owned(), plan.who)] });
            }
        }
        if self.plans[at].step < STEPS {
            return;
        }
        self.plans[at].state = 1;
        let event = self.last_event();
        let scene = match plan.aim {
            aim::RUIN => {
                self.hurt(hands, 12, -28);
                "struck-press"
            }
            aim::PARTY => {
                self.party.win(-14);
                self.hurt(hands, 8, 0);
                "struck-party"
            }
            aim::SEAT => {
                self.hurt(hands, 10, -14);
                "struck-seat"
            }
            aim::RICHES => {
                self.mark("somebody-got-rich", day);
                return;
            }
            _ => {
                if let Some(bond) = self.bond_mut(plan.who) {
                    bond.hides = secret::LIED_ABOUT_PAST;
                }
                return;
            }
        };
        self.change_trust(hands, plan.who, -10, event);
        if !self.due.iter().any(|due| due.scene == scene) {
            self.due.push(Due {
                scene: scene.to_owned(),
                on: day.plus_days(1),
                cast: vec![("who".to_owned(), plan.who)],
            });
        }
    }

    fn hurt(&mut self, hands: &mut Hands<'_, '_>, strength: i64, fame: i64) {
        if let Some(me) = &mut hands.governments.me {
            me.capital = (me.capital - strength * 1_000).clamp(0, 100_000);
            me.fame = (me.fame + fame).clamp(0, 1_000);
        }
        if let Some(career) = &mut hands.elections.career {
            career.strength = (career.strength - strength * 1_000).clamp(0, 100_000);
            career.town = (i64::from(career.town) + fame).clamp(0, 1_000) as i16;
        }
        self.tension = (self.tension + 10).min(100);
    }

    /// Says to somebody's face that the player knows. With proof it ends there. With a rumour it can be the wrong person.
    pub(crate) fn confront(&mut self, hands: &mut Hands<'_, '_>, who: PersonId) -> Result<EventId, Refusal> {
        self.bond_of(who).ok_or(Refusal::Gone)?;
        self.spend(hands)?;
        let event = self.last_event();
        let plan = self.plans.iter().position(|one| one.who == who && one.state == 0 && one.against_player());
        let proof = plan.map_or(0, |at| self.plans[at].clue);
        match plan {
            Some(at) if proof >= 2 => {
                self.plans[at].state = 2;
                if let Some(bond) = self.bond_mut(who) {
                    bond.fear = (bond.fear + 15).min(100);
                    bond.respect = (bond.respect + 12).min(100);
                }
                self.mark("stopped-a-plan", hands.world.day);
            }
            // Now they know that the player knows, and they are more careful.
            Some(at) => {
                self.plans[at].clue = 0;
                self.change_trust(hands, who, -8, event);
            }
            None => self.change_trust(hands, who, -22, event),
        }
        let state = if proof >= 2 { "faced-right" } else { "faced-wrong" };
        self.told.push(Told { scene: state.to_owned(), day: hands.world.day, cast: vec![("who".to_owned(), who)] });
        Ok(event)
    }

    /// How much somebody would help against a target, from 0 to 100, for what they want and not for what they say.
    pub fn help(&self, who: PersonId, target: PersonId) -> i64 {
        let (Some(bond), Some(_)) = (self.bond_of(who), self.bond_of(target)) else { return 0 };
        let tie = self.ties.iter().find(|tie| (tie.a == who && tie.b == target) || (tie.a == target && tie.b == who));
        let close = tie.map_or(0, |tie| i64::from(tie.close));
        let gains = match bond.wants {
            want::POWER | want::REVENGE => 14,
            want::MONEY | want::JUSTICE => 8,
            want::PEACE | want::SAFETY => -14,
            _ => 0,
        };
        (36 + i64::from(bond.trust) / 2 + i64::from(bond.owed) / 4 + gains - close / 2).clamp(0, 100)
    }

    pub(crate) fn plot(
        &mut self,
        hands: &mut Hands<'_, '_>,
        target: PersonId,
        by: u8,
        with: &[u32],
    ) -> Result<EventId, Refusal> {
        self.bond_of(target).ok_or(Refusal::Gone)?;
        let mut partners: Vec<PersonId> = with.iter().map(|&one| PersonId(one)).collect();
        partners.sort_unstable();
        partners.dedup();
        if by >= through::COUNT || partners.is_empty() || partners.len() > 4 || partners.contains(&target) {
            return Err(Refusal::OutOfLimits);
        }
        if self.plots.iter().any(|one| one.state == 0) {
            return Err(Refusal::Already);
        }
        for &one in &partners {
            if self.bond_of(one).is_none() || !hands.world.people.is_alive(one) {
                return Err(Refusal::Gone);
            }
            // Asking the wrong person is how most plots end, but somebody who hates the player does not even listen.
            if self.help(one, target) < 22 {
                return Err(Refusal::NotWanted);
            }
        }
        pay(hands, 6)?;
        let old = self.plots.len().saturating_sub(MOST - 1);
        self.plots.drain(..old);
        self.plots.push(Plot { target, through: by, partners, ready: 0, heard: 0, since: hands.world.day, state: 0 });
        self.mark("plotted", hands.world.day);
        Ok(self.last_event())
    }

    fn step_plot(&mut self, hands: &mut Hands<'_, '_>, at: usize) {
        let day = hands.world.day;
        let plot = self.plots[at].clone();
        if !hands.world.people.is_alive(plot.target) {
            self.plots[at].state = 3;
            return;
        }
        let help: i64 = plot.partners.iter().map(|&one| self.help(one, plot.target)).sum();
        self.plots[at].ready = (i64::from(plot.ready) + 4 + help / 12).min(i64::from(READY)) as u16;
        // Once a week somebody may fail, and each one fails by what they are.
        if (day.days() - plot.since.days()) % 7 == 3 {
            let mut random = hands.world.random(stream::STORY, 1 << 22 | at as u32);
            let one = plot.partners[random.below(plot.partners.len() as u32) as usize];
            let nature = hands.world.traits(one).nature;
            let bond = self.bond_of(one).cloned();
            let Some(bond) = bond else { return };
            let scene = if bond.hides == secret::SPEAKS_TO_RIVAL && random.chance(1, 2) {
                self.plots[at].heard = (plot.heard + 24).min(100);
                None
            } else if bond.wants == want::MONEY && random.chance(1, 4) {
                Some("plot-price")
            } else if nature[3] > 62 && bond.trust < 40 && random.chance(1, 4) {
                self.plots[at].partners.retain(|&other| other != one);
                self.plots[at].heard = (plot.heard + 6).min(100);
                Some("plot-quits")
            } else {
                // More people, more ears.
                self.plots[at].heard = (plot.heard + plot.partners.len() as u8).min(100);
                None
            };
            if let Some(scene) = scene.filter(|scene| !self.due.iter().any(|due| due.scene == *scene)) {
                self.due.push(Due { scene: scene.to_owned(), on: day, cast: vec![("partner".to_owned(), one)] });
            }
            if self.plots[at].partners.is_empty() {
                self.plots[at].state = 3;
                return;
            }
            if self.plots[at].heard >= 90 {
                self.end_plot(hands, at);
            }
        }
    }

    /// How a plot would end today, from 0 to 100.
    pub fn odds(&self, plot: &Plot) -> i64 {
        let help: i64 = plot.partners.iter().map(|&one| self.help(one, plot.target)).sum::<i64>()
            / plot.partners.len().max(1) as i64;
        let known = self.bond_of(plot.target).map_or(0, |bond| i64::from(bond.known >= 3 && bond.hides > 0) * 22);
        let room = match plot.through {
            through::JUDGE => known / 2,
            through::PRESS => self.support("press") / 3,
            through::PARTY => i64::from(self.party.mine) / 2 - 12,
            _ => 4,
        };
        (help / 2 + known + room + i64::from(plot.ready) / 25 - i64::from(plot.heard) / 2).clamp(2, 98)
    }

    /// The day of it. What happens was already decided by who was in it and by what the target heard.
    pub(crate) fn strike(&mut self, hands: &mut Hands<'_, '_>, stop: bool) -> Result<EventId, Refusal> {
        let at = self.plots.iter().position(|one| one.state == 0).ok_or(Refusal::Gone)?;
        if stop {
            self.plots[at].state = 3;
        } else {
            if self.plots[at].ready < READY / 3 {
                return Err(Refusal::NotNow);
            }
            self.end_plot(hands, at);
        }
        Ok(self.last_event())
    }

    fn end_plot(&mut self, hands: &mut Hands<'_, '_>, at: usize) {
        let day = hands.world.day;
        let plot = self.plots[at].clone();
        let event = self.last_event();
        let worked = self.odds(&plot) >= 50;
        self.plots[at].state = if worked { 1 } else { 2 };
        self.change_trust(hands, plot.target, if worked { -45 } else { -60 }, event);
        if worked {
            for plan in self.plans.iter_mut().filter(|one| one.who == plot.target && one.state == 0) {
                plan.state = 2;
            }
            self.party.win(12);
            self.hurt(hands, -14, 6);
            for &one in &plot.partners {
                if let Some(bond) = self.bond_mut(one) {
                    // Who helped waits for something in return.
                    bond.owed = (bond.owed - 22).max(-100);
                }
            }
        } else {
            self.hurt(hands, 16, -20);
            self.mark("plot-known", day);
        }
        let scene = if worked { "plot-worked" } else { "plot-failed" };
        if !self.due.iter().any(|due| due.scene == scene) {
            let mut cast = vec![("target".to_owned(), plot.target)];
            cast.extend(plot.partners.first().map(|&one| ("partner".to_owned(), one)));
            self.due.push(Due { scene: scene.to_owned(), on: day.plus_days(1), cast });
        }
    }

    /// Ties change by themselves: people marry, fight and find each other in elevators.
    fn weave(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        let mut random = hands.world.random(stream::STORY, 1 << 21);
        for tie in &mut self.ties {
            tie.close = (tie.close + random.below(13) as i16 - 6).clamp(-100, 100);
        }
        if self.circle.len() > 3 && random.chance(1, 3) {
            let a = self.circle[random.below(self.circle.len() as u32) as usize].person;
            let b = self.circle[random.below(self.circle.len() as u32) as usize].person;
            if a != b {
                self.bind(a, b, 18 - random.below(40) as i16, day);
            }
        }
        // Once a year or so, life changes what somebody wants, and what was known of them is old.
        for bond in &mut self.circle {
            if random.chance(1, 90) {
                bond.wants = random.below(u32::from(want::COUNT)) as u8;
                bond.known = bond.known.min(1);
            }
            // A secret that everybody knows is worth nothing.
            if bond.hides > 0 && bond.known >= 3 && random.chance(1, 14) {
                bond.hides = 0;
                self.told.push(Told {
                    scene: "secret-out".to_owned(),
                    day,
                    cast: vec![("who".to_owned(), bond.person)],
                });
            }
        }
    }

    /// A rival dies, and somebody inherits the fight.
    fn inherit(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(old) = self.bond("rival").filter(|bond| !hands.world.people.is_alive(bond.person)).cloned() else {
            return;
        };
        let day = hands.world.day;
        let country = hands.world.people.country(old.person);
        let mut random = hands.world.random(stream::STORY, 1 << 20);
        let heir = hands.world.people.invent(hands.world.geography, country, (27, 41), day, self.event, &mut random);
        self.circle.retain(|bond| bond.person != old.person);
        self.add(hands, "rival", heir, old.trust / 2, old.respect / 2);
        if let Some(bond) = self.bond_mut(heir).filter(|_| old.trust < -40) {
            bond.wants = want::REVENGE;
        }
        self.told.push(Told { scene: "rival-heir".to_owned(), day, cast: vec![("who".to_owned(), heir)] });
    }

    fn party_month(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        let mut random = hands.world.random(stream::STORY, 1 << 19);
        // Whoever is not there is forgotten by the delegates.
        self.party.win(-(random.below(2) as i16));
        if self.party.convention > day {
            return;
        }
        self.party.convention = day.plus_days(365);
        let won = self.party.mine > self.party.boss && self.party.mine > self.party.rival;
        if won {
            self.mark("runs-party", day);
            self.hurt(hands, -20, 4);
        } else {
            self.unmark("runs-party");
        }
        let cast = self.bond("boss").map(|bond| vec![("boss".to_owned(), bond.person)]).unwrap_or_default();
        self.told.push(Told { scene: if won { "party-won" } else { "party-lost" }.to_owned(), day, cast });
    }

    /// Wins delegates: 0 coffee after coffee, 1 with strength, 2 with jobs that are promised.
    pub(crate) fn court(&mut self, hands: &mut Hands<'_, '_>, how: u8) -> Result<EventId, Refusal> {
        let by = match how {
            0 => {
                self.spend(hands)?;
                self.inner.tired = (self.inner.tired + 4).min(100);
                3
            }
            1 => {
                pay(hands, 8)?;
                6
            }
            2 => {
                self.sway("servants", -5);
                self.mark("promised-jobs", hands.world.day);
                self.call("jobs-asked", hands.world.day.plus_days(40));
                9
            }
            _ => return Err(Refusal::Gone),
        };
        self.party.win(by);
        Ok(self.last_event())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delegates_are_always_a_hundred() {
        let mut party = Party::new(Date::from_days(0));
        for by in [40, -7, 90, -200, 3, 60, -1, 25] {
            party.win(by);
            assert_eq!(u32::from(party.mine) + u32::from(party.boss) + u32::from(party.rival), 100, "{party:?}");
            assert!(party.boss >= 2 && party.rival >= 2);
        }
    }
}
