//! The scenes of a day: which ones come, how one is lived, and what is left of the ones the player did not go to.

use std::collections::BTreeMap;

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{Date, EventId, PersonId};
use sp_government::Refusal;

use crate::book::{ANYBODY, Beat, Choice, Effect, Role, START, Scene, Slot, When, book};
use crate::circle::{Bond, SECRETS, TEMPERS, Tie, WANTS, weighted};
use crate::plans::habit;
use crate::{Hands, MOST_LIVED, Promise, Sight, Story, Told};

pub(crate) type Cast = Vec<(String, PersonId)>;

/// A scene that can be lived today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub scene: String,
    pub cast: Cast,
    /// 0 waits, 1 was lived and 2 went on without the player.
    pub state: u8,
    /// The part of the day.
    pub slot: u8,
}

codec!(Card { scene, cast, state, slot });

/// The scene the player is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub card: u8,
    pub beat: String,
    /// What was answered until now: the beat and the position of the answer.
    pub path: Vec<(String, u8)>,
}

codec!(Running { card, beat, path });

/// Something that comes back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    pub scene: String,
    pub on: Date,
    pub cast: Cast,
}

codec!(Due { scene, on, cast });

/// A scene that was lived, with every answer. It is what people remember, what the last book tells and what comes back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lived {
    pub scene: String,
    pub day: Date,
    pub cast: Cast,
    pub path: Vec<(String, u8)>,
    pub event: EventId,
}

codec!(Lived { scene, day, cast, path, event });

/// Who is not lost by being missed.
const FAMILY: [&str; 4] = ["partner", "child", "mother", "father"];
/// How long a scene that was called waits for a day with room.
const PATIENCE: i32 = 45;
/// What can come back sooner than this only comes back when something calls it, and never by itself.
const SOON: i32 = 30;
/// The most that can happen in one day.
const MOST_CARDS: usize = 4;

fn person(cast: &[(String, PersonId)], name: &str) -> Option<PersonId> {
    cast.iter().find(|(own, _)| own == name).map(|(_, person)| *person)
}

impl Story {
    /// Whether everything a text asks for is true now.
    pub fn holds(&self, sight: &Sight<'_>, when: &When, cast: &[(String, PersonId)]) -> bool {
        let office = sight.me.map_or("none", |me| me.office.as_str());
        let lived = sight.day.days() - self.since.days();
        let bond = |name: &String| person(cast, name).and_then(|person| self.bond_of(person));
        let fame = sight.me.map_or(0, |me| me.fame);
        let country = || {
            let player = sight.people.player().map(|player| player.person);
            player.map(|player| sight.geography.country(sight.people.country(player)).code.clone())
        };
        let person_of = |name: &String| person(cast, name);
        let nature =
            |name: &String| person_of(name).map(|one| sight.people.traits(sight.geography, sight.seed, one).nature);
        let coded = |map: &BTreeMap<String, String>, list: &[&str], of: fn(&Bond) -> u8| {
            map.iter().all(|(name, word)| {
                bond(name).is_some_and(|bond| {
                    let now = list.get(usize::from(of(bond))).copied().unwrap_or_default();
                    now == word || (word == "any" && of(bond) > 0)
                })
            })
        };
        let people = coded(&when.wants, &WANTS, |bond| bond.wants)
            && coded(&when.hides, &SECRETS, |bond| bond.hides)
            && when
                .respect
                .iter()
                .all(|(name, least)| bond(name).is_some_and(|bond| i64::from(bond.respect) >= *least))
            && when.scared.iter().all(|(name, least)| bond(name).is_some_and(|bond| i64::from(bond.fear) >= *least))
            && when.owes.iter().all(|(name, least)| bond(name).is_some_and(|bond| i64::from(bond.owed) >= *least))
            && when.owing.iter().all(|(name, least)| bond(name).is_some_and(|bond| i64::from(-bond.owed) >= *least))
            && when.is.iter().all(|(name, keys)| bond(name).is_some_and(|bond| keys.contains(&bond.key)))
            && when.temper.iter().all(|(name, word)| {
                let at = TEMPERS.iter().position(|one| one == word);
                at.zip(nature(name)).is_some_and(|(at, nature)| nature[at] >= 58)
            });
        let groups = when.group.iter().all(|(group, least)| self.support(group) >= *least)
            && when.against.iter().all(|(group, most)| self.support(group) <= *most);
        let turns = self.running.as_ref().map_or(0, |run| run.path.len());
        people
            && groups
            && when.turns.is_none_or(|most| turns <= most)
            && (when.office.is_empty() || when.office.iter().any(|one| one == office))
            && when.marks.iter().all(|mark| self.has(mark))
            && !when.not.iter().any(|mark| self.has(mark))
            && when.trust.iter().all(|(name, least)| bond(name).is_some_and(|bond| i64::from(bond.trust) >= *least))
            && when.distrust.iter().all(|(name, most)| bond(name).is_some_and(|bond| i64::from(bond.trust) <= *most))
            && when.known.iter().all(|(name, least)| bond(name).is_some_and(|bond| bond.known >= *least))
            && when.tired.is_none_or(|least| self.inner.tired >= least)
            && when.rested.is_none_or(|most| self.inner.tired <= most)
            && lived >= when.after
            && when.before.is_none_or(|most| lived <= most)
            && when.tense.is_none_or(|least| self.tension >= least)
            && when.quiet.is_none_or(|most| self.tension <= most)
            && when.fame.is_none_or(|least| fame >= least)
            && (when.country.is_empty() || country().is_some_and(|code| when.country.contains(&code)))
    }

    /// Who is in a scene. Nobody new is born here unless `making`, so that looking changes nothing.
    fn cast(&mut self, hands: &mut Hands<'_, '_>, roles: &[Role], from: &Cast, making: bool) -> Option<Cast> {
        let mut cast = Cast::new();
        for role in roles {
            let before = person(from, &role.name).filter(|&one| hands.world.people.is_alive(one));
            let found = before.or_else(|| {
                let known = self.bond(&role.key).map(|bond| bond.person);
                match known {
                    Some(one) => Some(one).filter(|&one| hands.world.people.is_alive(one)),
                    None if making => self.find_or_make(hands, &role.key, role.age, role.female, role.title.as_ref()),
                    None => None,
                }
            });
            match found {
                Some(one) => cast.push((role.name.clone(), one)),
                // Somebody new can still arrive; somebody of the family who does not exist cannot.
                None if !making && role.age.is_some() && self.bond(&role.key).is_none() => {}
                None if role.optional => {}
                None if role.key == ANYBODY => return None,
                None => return None,
            }
        }
        Some(cast)
    }

    /// Whether enough time passed since something like this was lived.
    pub(crate) fn rested(&self, scene: &str, day: Date) -> bool {
        let again = book().scene(scene).and_then(|scene| scene.again).unwrap_or(i32::MAX);
        self.lived_on(scene).is_none_or(|last| day.days() - last.days() >= again)
    }

    fn lived_on(&self, scene: &str) -> Option<Date> {
        self.lived.iter().rev().find(|one| one.scene == scene).map(|one| one.day)
    }

    /// Chooses what this day brings: what was called before, and then what fits how these days are going.
    pub(crate) fn plan(&mut self, hands: &mut Hands<'_, '_>) {
        let day = hands.world.day;
        (self.cards, self.hour, self.running) = (Vec::new(), 0, None);
        let player = hands.world.people.player().map(|player| player.person);
        if !player.is_some_and(|player| hands.world.people.is_alive(player)) {
            return;
        }
        let mut waiting = std::mem::take(&mut self.due);
        waiting.sort_by(|a, b| (a.on, &a.scene).cmp(&(b.on, &b.scene)));
        for due in waiting {
            let late = day.days() - due.on.days();
            if late < 0 {
                self.due.push(due);
                continue;
            }
            let Some(scene) = book().scene(&due.scene) else { continue };
            let taken = self.cards.iter().filter(|card| slot(card) == Some(scene.slot)).count();
            if taken >= 2 || self.cards.len() >= MOST_CARDS {
                if late < PATIENCE {
                    self.due.push(due);
                }
                continue;
            }
            if self.cards.iter().any(|card| card.scene == due.scene) {
                continue;
            }
            // What was called happens to the people who were there. When one of them is gone, it does not happen.
            if let Some(cast) = self.cast(hands, &scene.cast, &due.cast, true)
                && self.holds(&hands.sight(), &scene.when, &cast)
            {
                self.cards.push(Card { scene: due.scene, cast, state: 0, slot: scene.slot as u8 });
            }
        }
        let mut random = hands.world.random(stream::STORY, 1 << 29);
        let yesterday = self.lived.last().filter(|one| day.days() - one.day.days() <= 1);
        let after_storm = yesterday.and_then(|one| book().scene(&one.scene)).is_some_and(|scene| scene.pull >= 3);
        // After what matters there is a rest, and after a long quiet something comes.
        let quiet = self.lived.last().map_or(day.days() - self.since.days(), |one| day.days() - one.day.days());
        let wanted = match (self.cards.len(), after_storm || self.tension > 74) {
            (0, true) => 1,
            (0, false) if quiet == 0 => 2,
            (0, false) => usize::from(random.chance(52 + quiet.clamp(0, 6) as u32 * 8, 100)) * 2,
            (1, _) => usize::from(random.chance(45, 100)),
            _ => 0,
        };
        let most = if after_storm || self.tension > 74 { 1 } else { 3 };
        for _ in 0..wanted {
            let free: Vec<Slot> = Slot::ALL
                .into_iter()
                .filter(|&one| self.cards.iter().filter(|card| slot(card) == Some(one)).count() < 1)
                .collect();
            let mut options: Vec<(&Scene, Cast)> = Vec::new();
            let added: Vec<&'static crate::book::Book> =
                self.packs.iter().filter_map(|tag| crate::packs::pack(tag)).collect();
            let written = book().all().iter().chain(added.iter().flat_map(|book| book.all()));
            for scene in written.filter(|scene| scene.weight > 0 && scene.pull <= most) {
                let again = self.lived_on(&scene.id).is_none_or(|last| {
                    scene.again.is_some_and(|days| days >= SOON && day.days() - last.days() >= days)
                });
                let here = self.cards.iter().any(|card| card.scene == scene.id)
                    || self.due.iter().any(|due| due.scene == scene.id);
                if !again || here || !free.contains(&scene.slot) {
                    continue;
                }
                if let Some(cast) = self.cast(hands, &scene.cast, &Cast::new(), false)
                    && self.holds(&hands.sight(), &scene.when, &cast)
                {
                    options.push((scene, cast));
                }
            }
            if options.is_empty() {
                break;
            }
            // Something of the first days is only good in the first days.
            let weights: Vec<u32> = options
                .iter()
                .map(|(scene, _)| scene.weight * if scene.when.before.is_some() { 4 } else { 1 })
                .collect();
            let (scene, _) = options.swap_remove(weighted(&mut random, &weights));
            let Some(cast) = self.cast(hands, &scene.cast, &Cast::new(), true) else { break };
            self.cards.push(Card { scene: scene.id.clone(), cast, state: 0, slot: scene.slot as u8 });
        }
        self.cards.sort_by_key(slot);
    }

    fn miss(&mut self, hands: &mut Hands<'_, '_>, at: usize) {
        let card = &mut self.cards[at];
        card.state = 2;
        let card = card.clone();
        let Some(missed) = book().scene(&card.scene).and_then(|scene| scene.missed.as_ref()) else { return };
        let event = self.record(hands, card.cast.first().map(|(_, who)| *who), 99);
        for effect in &missed.effects {
            // Being away makes people colder and never turns them into enemies: for that, something has to be done to them.
            if let Effect::Trust { who, by } = effect
                && *by < 0
                && let Some(bond) = person(&card.cast, who).and_then(|one| self.bond_of(one))
                && bond.trust <= if FAMILY.contains(&bond.key.as_str()) { 24 } else { -24 }
            {
                continue;
            }
            self.apply(hands, effect, &card.cast, event);
        }
        self.told.push(Told { scene: card.scene, day: hands.world.day, cast: card.cast });
    }

    /// What was open at the end of the day goes on without the player.
    pub(crate) fn close(&mut self, hands: &mut Hands<'_, '_>) {
        if let Some(run) = self.running.take() {
            self.cards[usize::from(run.card)].state = 0;
        }
        for at in 0..self.cards.len() {
            if self.cards[at].state == 0 {
                self.miss(hands, at);
            }
        }
    }

    pub(crate) fn enter(&mut self, hands: &mut Hands<'_, '_>, at: usize) -> Result<EventId, Refusal> {
        if self.running.is_some() {
            return Err(Refusal::Already);
        }
        let card = self.cards.get(at).ok_or(Refusal::Gone)?;
        let hour = slot(card).ok_or(Refusal::Gone)? as u8;
        if card.state != 0 {
            return Err(Refusal::Already);
        }
        if hour < self.hour {
            return Err(Refusal::NotNow);
        }
        self.leave_the_rest(hands, hour, Some(at));
        self.hour = hour;
        self.running = Some(Running { card: at as u8, beat: START.to_owned(), path: Vec::new() });
        Ok(self.lived.last().map_or(self.event, |one| one.event))
    }

    /// Going somewhere is not being in another place.
    fn leave_the_rest(&mut self, hands: &mut Hands<'_, '_>, hour: u8, but: Option<usize>) {
        for other in 0..self.cards.len() {
            if Some(other) != but && self.cards[other].slot <= hour && self.cards[other].state == 0 {
                self.miss(hands, other);
            }
        }
    }

    /// The player spends this part of the day with somebody they chose.
    pub(crate) fn visit(&mut self, hands: &mut Hands<'_, '_>, scene: &str, who: PersonId) -> Result<EventId, Refusal> {
        let found = book().scene(scene).filter(|scene| scene.cast.first().is_some_and(|role| role.key == ANYBODY));
        let found = found.ok_or(Refusal::Gone)?;
        if self.running.is_some() || self.hour >= 3 || self.cards.len() >= 9 {
            return Err(Refusal::NotNow);
        }
        if self.bond_of(who).is_none() || !hands.world.people.is_alive(who) {
            return Err(Refusal::Gone);
        }
        let given = vec![(found.cast[0].name.clone(), who)];
        let cast = self.cast(hands, &found.cast, &given, true).ok_or(Refusal::Gone)?;
        if !self.holds(&hands.sight(), &found.when, &cast) {
            return Err(Refusal::NotNow);
        }
        self.cards.push(Card { scene: found.id.clone(), cast, state: 0, slot: self.hour });
        self.enter(hands, self.cards.len() - 1)
    }

    /// Spends this part of the day on something that is not a scene.
    pub(crate) fn spend(&mut self, hands: &mut Hands<'_, '_>) -> Result<(), Refusal> {
        if self.running.is_some() || self.hour >= 3 {
            return Err(Refusal::NotNow);
        }
        self.leave_the_rest(hands, self.hour, None);
        self.hour += 1;
        Ok(())
    }

    /// What an answer says about who gave it. The ones who plan are listening.
    fn learn(&mut self, effects: &[Effect]) {
        for effect in effects {
            let at = match effect {
                Effect::Owe { .. } => habit::DEALS,
                Effect::Fear { by, .. } if *by > 0 => habit::THREATS,
                Effect::Peace { by } if *by > 7 => habit::HONEST,
                _ => continue,
            };
            self.habits[at] = self.habits[at].saturating_add(1);
        }
    }

    /// Where the player is, for whoever draws it.
    pub fn now(&self) -> Option<(&'static Scene, &'static Beat, &Card)> {
        let run = self.running.as_ref()?;
        let card = self.cards.get(usize::from(run.card))?;
        let scene = book().scene(&card.scene)?;
        Some((scene, scene.beats.get(&run.beat)?, card))
    }

    pub(crate) fn answer(&mut self, hands: &mut Hands<'_, '_>, at: usize) -> Result<EventId, Refusal> {
        let (scene, beat, card) = self.now().ok_or(Refusal::Gone)?;
        let cast = card.cast.clone();
        let choice: &'static Choice = beat.choices.get(at).ok_or(Refusal::Gone)?;
        if !self.holds(&hands.sight(), &choice.when, &cast) {
            return Err(Refusal::NotNow);
        }
        let event = self.record(hands, cast.first().map(|(_, who)| *who), at);
        self.learn(&choice.effects);
        for effect in &choice.effects {
            self.apply(hands, effect, &cast, event);
        }
        let Some(mut run) = self.running.take() else { return Err(Refusal::Gone) };
        run.path.push((run.beat.clone(), at as u8));
        if let Some(next) = &choice.then {
            run.beat.clone_from(next);
            self.running = Some(run);
            return Ok(event);
        }
        for (_, who) in &cast {
            let day = hands.world.day;
            if let Some(bond) = self.bond_mut(*who) {
                bond.seen = day;
            }
        }
        self.cards[usize::from(run.card)].state = 1;
        self.hour = self.cards[usize::from(run.card)].slot + 1;
        self.inner.tired = (self.inner.tired + [-4, 3, 6, 9][usize::from(scene.pull.min(3))]).clamp(0, 100);
        self.tension = (self.tension + [-10, 1, 7, 14][usize::from(scene.pull.min(3))]).clamp(0, 100);
        if self.lived.len() < MOST_LIVED {
            let day = hands.world.day;
            self.lived.push(Lived { scene: scene.id.clone(), day, cast, path: run.path, event });
        }
        Ok(event)
    }

    /// The player lets this part of the day go by.
    pub(crate) fn pass(&mut self, hands: &mut Hands<'_, '_>) -> Result<EventId, Refusal> {
        if self.running.is_some() || self.hour >= 3 {
            return Err(Refusal::NotNow);
        }
        self.leave_the_rest(hands, self.hour, None);
        self.hour += 1;
        self.inner.tired = (self.inner.tired - 3).max(0);
        Ok(self.lived.last().map_or(self.event, |one| one.event))
    }

    /// What goes wrong hurts less in a life that forgives, and more in one that does not. What goes right is the same for everybody.
    fn weigh(&self, effect: &Effect) -> Effect {
        let part = [60, 100, 145][usize::from(self.hard.min(2))];
        let mut effect = effect.clone();
        match &mut effect {
            Effect::Trust { by, .. } | Effect::Group { by, .. } if *by < 0 => {
                *by = (i32::from(*by) * part / 100) as i16
            }
            Effect::Peace { by } | Effect::Family { by } | Effect::Fame { by } | Effect::Strength { by } if *by < 0 => {
                *by = *by * i64::from(part) / 100;
            }
            Effect::Tension { by } if *by > 0 => *by = *by * i64::from(part) / 100,
            _ => {}
        }
        effect
    }

    pub(crate) fn apply(&mut self, hands: &mut Hands<'_, '_>, effect: &Effect, cast: &Cast, event: EventId) {
        let day = hands.world.day;
        let who = |name: &str| person(cast, name);
        let effect = &self.weigh(effect);
        match effect {
            Effect::Trust { who: name, by } => {
                if let Some(one) = who(name) {
                    self.change_trust(hands, one, *by, event);
                }
            }
            Effect::Respect { who: name, by } => {
                if let Some(bond) = who(name).and_then(|one| self.bond_mut(one)) {
                    bond.respect = (bond.respect + by).clamp(-100, 100);
                }
            }
            Effect::Fear { who: name, by } => {
                if let Some(bond) = who(name).and_then(|one| self.bond_mut(one)) {
                    bond.fear = (bond.fear + by).clamp(0, 100);
                }
            }
            Effect::Owe { who: name, by } => {
                if let Some(bond) = who(name).and_then(|one| self.bond_mut(one)) {
                    bond.owed = (bond.owed + by).clamp(-100, 100);
                }
            }
            Effect::Know { who: name } => {
                if let Some(bond) = who(name).and_then(|one| self.bond_mut(one)) {
                    bond.known = (bond.known + 1).min(3);
                }
            }
            Effect::Tie { a, b, by } => {
                if let (Some(a), Some(b)) = (who(a), who(b)) {
                    self.bind(a, b, *by, day);
                }
            }
            Effect::Strength { by } => {
                if let Some(me) = &mut hands.governments.me {
                    me.capital = (me.capital + by * 1000).clamp(0, 100_000);
                }
                if let Some(career) = &mut hands.elections.career {
                    career.strength = (career.strength + by * 1000).clamp(0, 100_000);
                }
            }
            Effect::Fame { by } => {
                if let Some(me) = &mut hands.governments.me {
                    me.fame = (me.fame + by).clamp(0, 1000);
                }
                if let Some(career) = &mut hands.elections.career {
                    career.town = (i64::from(career.town) + by).clamp(0, 1000) as i16;
                }
            }
            Effect::Money { by } => {
                let Some(player) = hands.world.people.player().map(|player| player.person) else { return };
                let country = hands.world.people.country(player);
                let wage = hands.world.economy.nations[country.index()].average_wage();
                if let Some(career) = &mut hands.elections.career {
                    career.savings = (career.savings + sp_core::scale(wage, *by, 1000)).max(0);
                }
            }
            Effect::Tired { by } => self.inner.tired = (self.inner.tired + by).clamp(0, 100),
            Effect::Peace { by } => self.inner.peace = (self.inner.peace + by).clamp(0, 100),
            Effect::Family { by } => {
                if let Some(player) = hands.world.people.player().map(|player| player.person) {
                    hands.lives.closer(player, *by);
                }
            }
            Effect::Tension { by } => self.tension = (self.tension + by).clamp(0, 100),
            Effect::Mark { name } | Effect::Cross { line: name } => self.mark(name, day),
            Effect::Unmark { name } => self.unmark(name),
            Effect::Later { scene, days } => {
                let mut random = hands.world.random(stream::STORY, self.due.len() as u32 | 1 << 28);
                let wait = days.0 + random.below((days.1 - days.0 + 1) as u32) as i32;
                // The same thing is not called twice: the first time it was called is the one that counts.
                if self.due.len() < 400 && !self.due.iter().any(|due| due.scene == *scene) {
                    self.due.push(Due { scene: scene.clone(), on: day.plus_days(wait.max(1)), cast: cast.clone() });
                }
            }
            Effect::Promise { who: name, key, days, pt, en } => {
                if let Some(to) = who(name).filter(|_| self.promises.len() < 400) {
                    self.mark(&format!("promised {key}"), day);
                    let due = day.plus_days(*days);
                    let (key, pt, en) = (key.clone(), pt.clone(), en.clone());
                    self.promises.push(Promise { to, key, pt, en, made: day, due, state: 0 });
                }
            }
            Effect::Head { by } => {
                if let Some(player) = hands.world.people.player() {
                    let country = hands.world.people.country(player.person);
                    for said in &mut hands.governments.nations[country.index()].said {
                        *said = (*said + by).clamp(-1_000, 1_000);
                    }
                }
            }
            Effect::Unstick {} => {
                let keeper = cast.first().map(|(_, who)| *who);
                for one in self.matters.iter_mut().filter(|one| Some(one.keeper) == keeper) {
                    one.still = 0;
                }
            }
            Effect::Health { by } => self.body.health = (self.body.health + by).clamp(0, 1_000),
            Effect::Heat { by } => {
                for one in self.scandals.iter_mut().filter(|one| one.step < crate::public::step::OVER) {
                    one.heat = (one.heat + by).clamp(0, 100);
                }
            }
            Effect::Delegates { by } => self.party.win(*by),
            Effect::Heard { by } => {
                for plot in self.plots.iter_mut().filter(|one| one.state == 0) {
                    plot.heard = (i16::from(plot.heard) + by).clamp(0, 100) as u8;
                }
            }
            Effect::Clue { who: name } => {
                let one = who(name);
                for plan in self.plans.iter_mut().filter(|plan| Some(plan.who) == one && plan.state == 0) {
                    plan.clue = (plan.clue + 1).min(3);
                }
            }
            Effect::Group { who, by } => self.sway(who, *by),
            Effect::Stance { topic, side } => self.stand(hands, topic, *side, event),
            Effect::Keep { key } => self.settle(hands, key, 1, event),
            Effect::Break { key } => self.settle(hands, key, 2, event),
        }
    }

    /// A promise is over, one way or the other, and who heard it knows.
    fn settle(&mut self, hands: &mut Hands<'_, '_>, key: &str, state: u8, event: EventId) {
        let open = self.promises.iter_mut().find(|one| one.key == key && one.state == 0);
        let Some(to) = open.map(|one| {
            one.state = state;
            one.to
        }) else {
            return;
        };
        self.mark(&format!("{} {key}", if state == 1 { "kept" } else { "broke" }), hands.world.day);
        self.change_trust(hands, to, if state == 1 { 16 } else { -18 }, event);
    }

    pub(crate) fn bind(&mut self, a: PersonId, b: PersonId, by: i16, day: Date) {
        let (a, b) = (a.min(b), a.max(b));
        let known = self.ties.iter().position(|tie| (tie.a.min(tie.b), tie.a.max(tie.b)) == (a, b));
        if let Some(at) = known {
            self.ties[at].close = (self.ties[at].close + by).clamp(-100, 100);
        } else if self.ties.len() < 300 {
            self.ties.push(Tie { a, b, close: by.clamp(-100, 100), hidden: 0, since: day });
        }
    }
}

fn slot(card: &Card) -> Option<Slot> {
    Slot::ALL.get(usize::from(card.slot)).copied()
}
