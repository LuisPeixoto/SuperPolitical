//! The planet does not wait. Rare things that always gave a sign before, projects that take decades, the order of the world being made again, tables of
//! many countries, what is done in secret and what belongs to one country only.

pub mod rules;

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, Place, Topic, codec};
use sp_geopolitics::brief::Brief;
use sp_geopolitics::state::{Affairs, phase};
use sp_government::{Governments, Refusal, Scene};

pub use rules::planet_rules;

/// Moneys that others use: dollar, euro, yuan, all the others together, and gold.
pub const MONEYS: [&str; 5] = ["dollar", "euro", "yuan", "others", "gold"];
/// What changes politics without asking: machines that work, cheap armed drones, streets that know faces, and longer lives.
pub const TOOLS: [&str; 4] = ["machines", "drones", "faces", "years"];
pub const SECRETS: [&str; 5] = ["colonel", "dark", "rebels", "radio", "accounts"];
pub const CLAUSES: usize = 6;
const ROUNDS: u8 = 7;
const PROJECT: i32 = 1_000;

/// Something rare that may come. There is always a sign, and not every sign means something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sign {
    pub swan: u8,
    pub place: CountryId,
    pub since: Date,
    pub due: Date,
    /// Whether it will really come. Nobody knows until somebody looks.
    pub real: bool,
    /// 0 a sign, 1 it came, 2 it was nothing.
    pub state: u8,
    pub looked: Vec<CountryId>,
    pub ready: Vec<CountryId>,
    pub event: EventId,
}

codec!(Sign { swan, place, since, due, real, state, looked, ready, event });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Work {
    pub country: CountryId,
    pub project: u8,
    /// Out of a million.
    pub done: i64,
    pub since: Date,
}

codec!(Work { country, project, done, since });

/// A place in the order of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rank {
    pub country: CountryId,
    /// Out of a thousand.
    pub weight: i64,
    pub before: i64,
}

codec!(Rank { country, weight, before });

/// A port that stopped, and a factory on the other side of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chain {
    pub port: CountryId,
    pub hurt: CountryId,
    pub since: Date,
    pub until: Date,
    /// Pushed to somebody else, or solved.
    pub fixed: bool,
}

codec!(Chain { port, hurt, since, until, fixed });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guest {
    pub country: CountryId,
    /// Out of 100: how near they are of a yes.
    pub mood: i16,
    /// The clause they came for, and the one they cannot take home.
    pub wants: u8,
    pub hates: u8,
}

codec!(Guest { country, mood, wants, hates });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summit {
    pub host: CountryId,
    pub theme: u8,
    pub guests: Vec<Guest>,
    pub closed: Vec<bool>,
    pub round: u8,
    pub since: Date,
    /// 0 going on, 1 signed, 2 failed.
    pub state: u8,
}

codec!(Summit { host, theme, guests, closed, round, since, state });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ours {
    pub country: CountryId,
    pub own: u8,
    pub gauges: Vec<i16>,
    /// The day each gesture was made the last time, or zero.
    pub used: Vec<i32>,
}

codec!(Ours { country, own, gauges, used });

/// Something that nobody will sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Secret {
    pub country: CountryId,
    pub target: CountryId,
    pub kind: u8,
    pub since: Date,
    pub due: Date,
    /// 0 going on, 1 worked, 2 failed in silence, 3 everybody knows.
    pub state: u8,
}

codec!(Secret { country, target, kind, since, due, state });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Planet {
    pub signs: Vec<Sign>,
    pub works: Vec<Work>,
    pub order: Vec<Rank>,
    /// Shares of what countries keep and trade with, out of a thousand.
    pub moneys: Vec<i64>,
    pub tools: Vec<i64>,
    pub chains: Vec<Chain>,
    pub summits: Vec<Summit>,
    pub ours: Vec<Ours>,
    pub secrets: Vec<Secret>,
}

codec!(Planet { signs, works, order, moneys, tools, chains, summits, ours, secrets });

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "planet", rename_all = "camelCase", deny_unknown_fields)]
pub enum Order {
    /// Sends somebody to see what a sign is.
    Look {
        swan: u8,
    },
    Ready {
        swan: u8,
    },
    Project {
        project: u8,
    },
    /// Puts this year's strength in the project.
    Push,
    /// 0 buys from somewhere else and 1 talks to who stopped.
    Chain {
        how: u8,
    },
    Own {
        act: u8,
    },
    Summit {
        theme: u8,
    },
    /// 0 gives something to a guest, 1 puts them before the cameras, 2 asks for a pause to talk alone, 3 asks everybody to close a clause.
    Speak {
        how: u8,
        about: u8,
    },
    Leave,
    Secret {
        target: u32,
        kind: u8,
    },
    /// Stops it, and warns the ones who are there.
    Stop,
}

/// Unemployment that is usual after a year in which machines did a part of the work. Where it was already high, machines do not bring it down.
fn replaced(usual: i64, machines: i64) -> i64 {
    usual.max((usual + machines / 2).min(180_000))
}

impl Planet {
    /// How likely the table is to say yes to a clause, out of 100.
    pub fn chance_of(summit: &Summit, clause: u8) -> i64 {
        let sum: i64 = summit
            .guests
            .iter()
            .map(|one| {
                i64::from(one.mood) + if one.wants == clause { 26 } else { 0 }
                    - if one.hates == clause { 34 } else { 0 }
            })
            .sum();
        (sum / summit.guests.len().max(1) as i64 + 8 - i64::from(summit.round) * 2).clamp(3, 95)
    }

    /// How likely a secret is to work, and to be found.
    pub fn odds_of(kind: u8, strong: bool) -> (i64, i64) {
        let (works, found) = [(46, 34), (58, 40), (40, 44), (72, 12), (64, 22)][usize::from(kind).min(4)];
        (works - if strong { 16 } else { 0 }, found + if strong { 10 } else { 0 })
    }

    pub fn ours(&self, country: CountryId) -> Option<&Ours> {
        self.ours.iter().find(|one| one.country == country)
    }

    fn hurt(governments: &mut Governments, scene: &mut Scene<'_>, country: CountryId, said: i64, trust: i64) {
        for one in &mut governments.nations[country.index()].said {
            *one = (*one + said).clamp(-1_000, 1_000);
        }
        let nation = &mut scene.economy.nations[country.index()];
        nation.confidence = (nation.confidence + trust * 1_000).clamp(500_000, 1_300_000);
    }

    /// A month of the planet. `players` are the countries that somebody governs.
    pub fn month(
        &mut self,
        governments: &mut Governments,
        affairs: &mut Affairs,
        scene: &mut Scene<'_>,
        players: &[CountryId],
    ) {
        if self.moneys.is_empty() {
            // Reserves and tools as published about 2024, rounded.
            self.moneys = vec![570, 200, 22, 128, 80];
            self.tools = vec![260, 180, 240, 60];
        }
        let briefs = affairs.briefs(&scene.view(), governments);
        self.count_order(scene, &briefs);
        self.watch_signs(governments, affairs, scene, &briefs);
        self.build(governments, scene, &briefs);
        self.break_chains(governments, scene, &briefs, players);
        self.live_own(governments, scene, &briefs, players);
        self.end_secrets(governments, affairs, scene);
        for summit in &mut self.summits {
            // A table that nobody goes back to is a table that failed.
            if summit.state == 0 && scene.day.days() - summit.since.days() > 90 {
                summit.state = 2;
            }
        }
        // A drone that costs less than a phone makes a small group as strong as an army was.
        for conflict in affairs.conflicts.iter_mut().filter(|one| one.phase == phase::ACTIVE && one.sides[1].is_none())
        {
            conflict.strength[1] = (conflict.strength[1] + self.tools[1] / 160).min(1_000);
        }
        let recent = |day: Date, days: i32| scene.day.days() - day.days() < days;
        self.summits.retain(|one| one.state == 0 || recent(one.since, 700));
        self.secrets.retain(|one| one.state == 0 || recent(one.due, 1_500));
        self.signs.retain(|one| one.state == 0 || recent(one.due, 900));
        self.chains.retain(|one| recent(one.until, 120));
    }

    /// Who weighs more, and which money others keep. Told when the first place changes hands.
    fn count_order(&mut self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        let (_, month, _) = scene.day.parts();
        if month != 1 && !self.order.is_empty() {
            return;
        }
        let all: i128 = briefs.iter().map(|brief| i128::from(brief.product)).sum::<i128>().max(1);
        let mut order: Vec<Rank> = scene
            .geography
            .country_ids()
            .filter(|id| briefs[id.index()].lived && briefs[id.index()].whole)
            .map(|country| {
                let brief = &briefs[country.index()];
                let money = (i128::from(brief.product) * 1_000 / all) as i64;
                let weight = (money * 3 + brief.power * 3 / 10).clamp(0, 10_000);
                let before = self.order.iter().find(|one| one.country == country).map_or(weight, |one| one.weight);
                Rank { country, weight, before }
            })
            .collect();
        order.sort_by_key(|one| (std::cmp::Reverse(one.weight), one.country.0));
        order.truncate(24);
        let (old, new) = (self.order.first().map(|one| one.country), order.first().map(|one| one.country));
        if let (Some(old), Some(new)) = (old, new)
            && old != new
        {
            scene.write(
                News::of(EventKind::OrderShifted, new)
                    .because(Because::Of(Topic::Production))
                    .about(Topic::Diplomacy)
                    .with(EffectKind::Country, i64::from(old.0)),
            );
        }
        let weight = |code: &str| {
            order
                .iter()
                .find(|one| scene.geography.country(one.country).code == code)
                .map_or(0, |one| one.weight - one.before)
        };
        let drift = [weight("US") / 8 - 5, weight("DE") / 8 - 1, weight("CN") / 6 + 3, 1, 2];
        for (share, by) in self.moneys.iter_mut().zip(drift) {
            *share = (*share + by.clamp(-25, 25)).max(5);
        }
        let sum: i64 = self.moneys.iter().sum::<i64>().max(1);
        for share in &mut self.moneys {
            *share = *share * 1_000 / sum;
        }
        self.order = order;
        for (at, tool) in self.tools.iter_mut().enumerate() {
            let before = *tool;
            *tool += (1_000 - *tool) * [26, 34, 30, 12][at] / 1_000;
            if before < 500 && *tool >= 500 {
                let first = self.order[0].country;
                scene.write(
                    News::of(EventKind::ToolSpread, first)
                        .because(Because::Of(Topic::Companies))
                        .about(Topic::Government)
                        .with(EffectKind::Choice, at as i64),
                );
            }
        }
        // Machines do the work of some people for ever, and politics has to say what those people are for.
        for nation in &mut scene.economy.nations {
            if nation.active {
                nation.usual_idle = replaced(nation.usual_idle, self.tools[0]);
            }
        }
    }

    fn watch_signs(
        &mut self,
        governments: &mut Governments,
        affairs: &mut Affairs,
        scene: &mut Scene<'_>,
        briefs: &[Brief],
    ) {
        let mut random = scene.random(stream::PLANET, 1);
        let lived: Vec<CountryId> = scene
            .geography
            .country_ids()
            .filter(|id| briefs[id.index()].lived && briefs[id.index()].people > 2_000_000)
            .collect();
        if random.chance(1, 9) && self.signs.iter().filter(|one| one.state == 0).count() < 3 && !lived.is_empty() {
            let swan = random.below(planet_rules().swans.len() as u32) as u8;
            if !self.signs.iter().any(|one| one.swan == swan) {
                let place = lived[random.below(lived.len() as u32) as usize];
                let real = random.chance(4, 10);
                let due = scene.day.plus_days(60 + random.below(200) as i32);
                let event = scene.write(
                    News::of(EventKind::SignSeen, place)
                        .because(Because::Of(Topic::Nature))
                        .about(Topic::Nature)
                        .with(EffectKind::Choice, i64::from(swan)),
                );
                self.signs.push(Sign {
                    swan,
                    place,
                    since: scene.day,
                    due,
                    real,
                    state: 0,
                    looked: Vec::new(),
                    ready: Vec::new(),
                    event,
                });
            }
        }
        for at in 0..self.signs.len() {
            if self.signs[at].state != 0 || self.signs[at].due > scene.day {
                continue;
            }
            if !self.signs[at].real {
                self.signs[at].state = 2;
                continue;
            }
            self.signs[at].state = 1;
            let sign = self.signs[at].clone();
            let event = scene.write(
                News::of(EventKind::SwanCame, sign.place)
                    .because(Because::Event(sign.event))
                    .about(Topic::Nature)
                    .about(Topic::Trade)
                    .with(EffectKind::Choice, i64::from(sign.swan)),
            );
            let _ = event;
            let home = scene.geography.country(sign.place).continent.clone();
            for id in scene.geography.country_ids() {
                if !briefs[id.index()].lived {
                    continue;
                }
                let near = id == sign.place || scene.geography.country(id).continent == home;
                let share = if sign.ready.contains(&id) { 1 } else { 3 };
                // Said by people, trust of who invests, and months without a harvest.
                let (said, trust, dry) = match (sign.swan, near) {
                    (0, true) => (-40, -30, 3),
                    (0, false) => (-10, -12, 1),
                    (1 | 7, true) => (-40, -90, 0),
                    (1 | 7, false) => (-14, -45, 0),
                    (2, true) => (-26, -34, 0),
                    (3, true) => (-24, -30, 3),
                    (4, _) => (-20, -40, 0),
                    (5, _) => (-12, -34, 0),
                    (6 | 8, true) if id == sign.place => (-160, -60, 0),
                    (9, true) => (-30, -26, 3),
                    _ => (0, 0, 0),
                };
                Self::hurt(governments, scene, id, said * share / 3, trust * share / 3);
                let nation = &mut scene.economy.nations[id.index()];
                nation.drought = nation.drought.max(dry * share as u8 / 3);
            }
            if sign.swan == 7 {
                self.moneys[0] = (self.moneys[0] - 90).max(60);
                self.moneys[4] += 90;
            }
            if sign.swan == 6
                && let Some(conflict) = affairs
                    .conflicts
                    .iter_mut()
                    .find(|one| one.phase == phase::ACTIVE && one.sides.contains(&Some(sign.place)))
            {
                conflict.talks = (conflict.talks + 200).min(1_000);
            }
        }
    }

    /// Projects of decades. Large countries have one even when nobody plays them.
    fn build(&mut self, governments: &mut Governments, scene: &mut Scene<'_>, briefs: &[Brief]) {
        let leaders: Vec<CountryId> = self.order.iter().take(12).map(|one| one.country).collect();
        for country in leaders {
            if !self.works.iter().any(|one| one.country == country) && !briefs[country.index()].mine {
                let mut random = scene.random(stream::PLANET, 2 << 20 | country.0);
                let project = random.below(planet_rules().projects.len() as u32) as u8;
                self.works.push(Work { country, project, done: i64::from(random.below(240_000)), since: scene.day });
            }
        }
        for at in 0..self.works.len() {
            let work = self.works[at];
            let days = i64::from(planet_rules().projects[usize::from(work.project)].days);
            let nation = &scene.economy.nations[work.country.index()];
            // A government that nobody trusts, or that has no money, stops first what only pays in thirty years.
            let pace = if nation.going[0] { 300 } else { 1_000 } + nation.confidence / 5_000 - 200;
            self.works[at].done += 30 * PROJECT as i64 * pace.max(100) / days;
            if self.works[at].done >= 1_000_000 {
                let cause = scene.memory.of(Some(work.country), Topic::Works);
                scene.write(
                    News::of(EventKind::ProjectDone, work.country)
                        .because(Because::Event(cause))
                        .about(Topic::Works)
                        .with(EffectKind::Choice, i64::from(work.project)),
                );
                Self::hurt(governments, scene, work.country, 220, 90);
                let nation = &mut scene.economy.nations[work.country.index()];
                nation.capital += nation.capital / 25;
            }
        }
        self.works.retain(|one| one.done < 1_000_000);
    }

    fn break_chains(
        &mut self,
        governments: &mut Governments,
        scene: &mut Scene<'_>,
        briefs: &[Brief],
        players: &[CountryId],
    ) {
        for chain in &self.chains {
            if !chain.fixed && scene.day < chain.until {
                Self::hurt(governments, scene, chain.hurt, -14, -22);
            }
        }
        let mut random = scene.random(stream::PLANET, 3);
        let big: Vec<CountryId> =
            self.order.iter().map(|one| one.country).filter(|id| briefs[id.index()].lived).collect();
        if big.len() < 2 || !random.chance(1, 14) || self.chains.iter().any(|one| !one.fixed && scene.day < one.until) {
            return;
        }
        let port = big[random.below(big.len() as u32) as usize];
        let hurt = match players.iter().find(|&&id| id != port) {
            Some(&own) if random.chance(1, 2) => own,
            _ => big[random.below(big.len() as u32) as usize],
        };
        if hurt == port {
            return;
        }
        let until = scene.day.plus_days(40 + random.below(80) as i32);
        self.chains.push(Chain { port, hurt, since: scene.day, until, fixed: false });
        scene.write(
            News::of(EventKind::ChainBroke, hurt)
                .because(Because::Of(Topic::Trade))
                .about(Topic::Trade)
                .about(Topic::Jobs)
                .with(EffectKind::Country, i64::from(port.0)),
        );
    }

    fn live_own(
        &mut self,
        governments: &mut Governments,
        scene: &mut Scene<'_>,
        briefs: &[Brief],
        players: &[CountryId],
    ) {
        for &country in players {
            if self.ours(country).is_none() {
                let own = planet_rules().own_of(scene.geography, country, &briefs[country.index()]);
                let gauges = planet_rules().own[own].gauges.iter().map(|gauge| gauge.start).collect();
                self.ours.push(Ours {
                    country,
                    own: own as u8,
                    gauges,
                    used: vec![0; planet_rules().own[own].acts.len()],
                });
            }
        }
        for ours in &mut self.ours {
            let country = ours.country;
            let mut random = scene.random(stream::PLANET, 4 << 20 | country.0);
            for (at, gauge) in planet_rules().own[usize::from(ours.own)].gauges.iter().enumerate() {
                let before = ours.gauges[at];
                // Left alone, everything of a country wears out a little.
                let pull = (gauge.start - before) / 12;
                let now = (before + pull + random.below(7) as i16 - 4).clamp(0, 100);
                ours.gauges[at] = now;
                if now < 20 {
                    Self::hurt(governments, scene, country, -24, -8);
                }
                if before >= 20 && now < 20 {
                    scene.write(
                        News::of(EventKind::OwnTrouble, country)
                            .because(Because::Of(Topic::Government))
                            .about(Topic::Government)
                            .with(EffectKind::Choice, i64::from(ours.own) * 10 + at as i64),
                    );
                }
            }
        }
    }

    fn end_secrets(&mut self, governments: &mut Governments, affairs: &mut Affairs, scene: &mut Scene<'_>) {
        let today = scene.day;
        for secret in self.secrets.iter_mut().filter(|one| one.state == 0 && one.due <= today) {
            let mut random = scene.random(stream::PLANET, 5 << 20 | secret.target.0);
            let strong = self.order.iter().take(8).any(|one| one.country == secret.target);
            let (works, found) = Self::odds_of(secret.kind, strong);
            let worked = i64::from(random.below(100)) < works;
            let known = i64::from(random.below(100)) < found;
            secret.state = match (known, worked) {
                (true, _) => 3,
                (false, true) => 1,
                _ => 2,
            };
            if worked {
                let other = secret.target;
                match secret.kind {
                    1 | 4 => Self::hurt(governments, scene, other, -60, -70),
                    3 => Self::hurt(governments, scene, other, -90, 0),
                    _ => {}
                }
                if let Some(conflict) = affairs.conflicts.iter_mut().find(|one| {
                    one.phase == phase::ACTIVE
                        && one.sides.contains(&Some(other))
                        && one.sides.contains(&Some(secret.country))
                }) {
                    let side = usize::from(conflict.sides[1] == Some(other));
                    conflict.strength[side] =
                        (conflict.strength[side] - [120, 90, 110, 60, 70][usize::from(secret.kind)]).max(40);
                }
            }
            if known {
                affairs.ties.change(secret.country, secret.target, -260);
                Self::hurt(governments, scene, secret.country, -50, -30);
                let cause = scene.memory.of(Some(secret.country), Topic::Diplomacy);
                scene.write(
                    News::of(EventKind::SecretFound, secret.country)
                        .because(Because::Event(cause))
                        .about(Topic::Diplomacy)
                        .with(EffectKind::Country, i64::from(secret.target.0))
                        .with(EffectKind::Choice, i64::from(secret.kind)),
                );
            }
        }
    }

    pub fn act(
        &mut self,
        governments: &mut Governments,
        affairs: &mut Affairs,
        scene: &mut Scene<'_>,
        order: &Order,
    ) -> Result<EventId, Refusal> {
        let me = governments.me.clone().ok_or(Refusal::NoOffice)?;
        let country = me.country(scene.geography);
        if me.place != Place::Country(country) || !me.governs(scene.rules) {
            return Err(Refusal::NotYourPower);
        }
        let day = scene.day;
        let rules = planet_rules();
        let open = |swan: u8| self.signs.iter().position(|one| one.swan == swan && one.state == 0).ok_or(Refusal::Gone);
        let table = || self.summits.iter().position(|one| one.host == country && one.state == 0);
        let (price, amount) = match *order {
            Order::Look { swan } => {
                if self.signs[open(swan)?].looked.contains(&country) {
                    return Err(Refusal::Already);
                }
                (4, 10 + i64::from(swan))
            }
            Order::Ready { swan } => {
                if self.signs[open(swan)?].ready.contains(&country) {
                    return Err(Refusal::Already);
                }
                (9, 30 + i64::from(swan))
            }
            Order::Project { project } if usize::from(project) < rules.projects.len() => {
                if self.works.iter().any(|one| one.country == country && one.project == project) {
                    return Err(Refusal::Already);
                }
                (12, 50 + i64::from(project))
            }
            Order::Push => {
                self.works.iter().find(|one| one.country == country).ok_or(Refusal::Gone)?;
                (8, 60)
            }
            Order::Chain { how } if how < 2 => {
                let hurt = |one: &Chain| one.hurt == country && !one.fixed && day < one.until;
                self.chains.iter().find(|one| hurt(one)).ok_or(Refusal::Gone)?;
                ([6, 4][usize::from(how)], 62 + i64::from(how))
            }
            Order::Own { act } => {
                let ours = self.ours(country).ok_or(Refusal::NotNow)?;
                let used = *ours.used.get(usize::from(act)).ok_or(Refusal::OutOfLimits)?;
                if used != 0 && day.days() - used < 60 {
                    return Err(Refusal::NotNow);
                }
                (rules.own[usize::from(ours.own)].acts[usize::from(act)].price, 70 + i64::from(act))
            }
            Order::Summit { theme } if usize::from(theme) < rules.themes.len() => {
                if table().is_some()
                    || self.summits.iter().any(|one| one.host == country && day.days() - one.since.days() < 300)
                {
                    return Err(Refusal::NotNow);
                }
                (12, 80 + i64::from(theme))
            }
            Order::Speak { how, about } if how < 4 => {
                let summit = &self.summits[table().ok_or(Refusal::Gone)?];
                let right = if how == 3 {
                    summit.closed.get(usize::from(about)) == Some(&false)
                } else {
                    usize::from(about) < summit.guests.len()
                };
                if !right {
                    return Err(Refusal::OutOfLimits);
                }
                ([4, 1, 1, 0][usize::from(how)], 90 + i64::from(how))
            }
            Order::Leave => {
                table().ok_or(Refusal::Gone)?;
                (0, 95)
            }
            Order::Secret { target, kind } if usize::from(kind) < SECRETS.len() => {
                if target as usize >= scene.geography.countries.len() || CountryId(target as _) == country {
                    return Err(Refusal::OutOfLimits);
                }
                if self.secrets.iter().any(|one| one.country == country && one.state == 0) {
                    return Err(Refusal::Already);
                }
                ([9, 12, 10, 4, 7][usize::from(kind)], 100)
            }
            Order::Stop => {
                self.secrets.iter().find(|one| one.country == country && one.state == 0).ok_or(Refusal::Gone)?;
                (1, 101)
            }
            _ => return Err(Refusal::OutOfLimits),
        };
        let table = table();
        let mine = governments.me.as_mut().ok_or(Refusal::NoOffice)?;
        if mine.capital < price * 1_000 {
            return Err(Refusal::NoCapital);
        }
        mine.capital -= price * 1_000;
        let mut abroad = 0;
        match *order {
            Order::Look { swan } | Order::Ready { swan } => {
                let sign = self.signs.iter_mut().find(|one| one.swan == swan && one.state == 0).ok_or(Refusal::Gone)?;
                if matches!(order, Order::Look { .. }) { &mut sign.looked } else { &mut sign.ready }.push(country);
            }
            Order::Project { project } => {
                self.works.retain(|one| one.country != country);
                self.works.push(Work { country, project, done: 0, since: day });
            }
            Order::Push => {
                if let Some(work) = self.works.iter_mut().find(|one| one.country == country) {
                    work.done = (work.done + 14_000).min(999_999);
                }
            }
            Order::Chain { how } => {
                if let Some(chain) = self.chains.iter_mut().find(|one| one.hurt == country && !one.fixed) {
                    chain.fixed = true;
                    let port = chain.port;
                    if how == 1 {
                        affairs.ties.change(country, port, 40);
                    }
                }
            }
            Order::Own { act } => {
                let ours = self.ours.iter_mut().find(|one| one.country == country).ok_or(Refusal::Gone)?;
                let gesture = &rules.own[usize::from(ours.own)].acts[usize::from(act)];
                for (gauge, by) in ours.gauges.iter_mut().zip(gesture.gauges) {
                    *gauge = (*gauge + by).clamp(0, 100);
                }
                ours.used[usize::from(act)] = day.days();
                Self::hurt(governments, scene, country, gesture.said, gesture.trust);
                abroad = gesture.abroad;
            }
            Order::Summit { theme } => {
                let mut random = scene.random(stream::PLANET, 6 << 20 | country.0);
                let guests = self
                    .order
                    .iter()
                    .map(|one| one.country)
                    .filter(|&one| one != country)
                    .take(7)
                    .map(|guest| {
                        let wants = random.below(CLAUSES as u32) as u8;
                        let hates = (wants + 1 + random.below(CLAUSES as u32 - 1) as u8) % CLAUSES as u8;
                        let mood = (affairs.ties.trust(country, guest) / 25 + 28 + i64::from(random.below(18)))
                            .clamp(5, 80) as i16;
                        Guest { country: guest, mood, wants, hates }
                    })
                    .collect();
                self.summits.push(Summit {
                    host: country,
                    theme,
                    guests,
                    closed: vec![false; CLAUSES],
                    round: 0,
                    since: day,
                    state: 0,
                });
            }
            Order::Speak { how, about } => {
                let summit = &mut self.summits[table.ok_or(Refusal::Gone)?];
                let mut random = scene.random(stream::PLANET, 7 << 20 | u32::from(summit.round) << 12 | country.0);
                match how {
                    3 => {
                        if i64::from(random.below(100)) < Self::chance_of(summit, about) {
                            summit.closed[usize::from(about)] = true;
                        } else {
                            // Everybody goes to bed late and angry.
                            for guest in &mut summit.guests {
                                guest.mood = (guest.mood - 4).max(0);
                            }
                        }
                    }
                    0 => {
                        let guest = &mut summit.guests[usize::from(about)];
                        guest.mood = (guest.mood + 30).min(100);
                    }
                    1 => {
                        let lost = random.chance(2, 5);
                        let guest = &mut summit.guests[usize::from(about)];
                        guest.mood = (guest.mood + if lost { -40 } else { 24 }).clamp(0, 100);
                        affairs.ties.change(country, guest.country, -40);
                    }
                    _ => {
                        let guest = &mut summit.guests[usize::from(about)];
                        guest.mood = (guest.mood + 14).min(100);
                        // Alone, they say what they cannot take home. It can be put aside.
                        guest.hates = guest.wants;
                    }
                }
                summit.round += 1;
                let closed = summit.closed.iter().filter(|&&one| one).count();
                if closed == CLAUSES || summit.round >= ROUNDS {
                    self.end_summit(governments, affairs, scene, country);
                }
            }
            Order::Leave => self.end_summit(governments, affairs, scene, country),
            Order::Secret { target, kind } => {
                let mut random = scene.random(stream::PLANET, 8 << 20 | target);
                let due = day.plus_days(30 + random.below(80) as i32);
                self.secrets.push(Secret { country, target: CountryId(target as _), kind, since: day, due, state: 0 });
            }
            Order::Stop => self.secrets.retain(|one| one.country != country || one.state != 0),
        }
        if abroad != 0 {
            for other in
                self.order.iter().map(|one| one.country).filter(|&one| one != country).take(8).collect::<Vec<_>>()
            {
                affairs.ties.change(country, other, abroad);
            }
        }
        let cause = scene.memory.of(Some(country), Topic::Government);
        Ok(scene.write(
            News::of(EventKind::PlanetOrder, country)
                .because(Because::Event(cause))
                .person(me.person)
                .with(EffectKind::Choice, amount),
        ))
    }

    /// The lights go on, somebody applauds, and the photograph is taken anyway.
    fn end_summit(
        &mut self,
        governments: &mut Governments,
        affairs: &mut Affairs,
        scene: &mut Scene<'_>,
        host: CountryId,
    ) {
        let Some(summit) = self.summits.iter_mut().find(|one| one.host == host && one.state == 0) else { return };
        let closed = summit.closed.iter().filter(|&&one| one).count() as i64;
        summit.state = if closed >= 3 { 1 } else { 2 };
        let good = closed * 26 - 60;
        let guests: Vec<CountryId> = summit.guests.iter().map(|one| one.country).collect();
        for guest in guests {
            affairs.ties.change(host, guest, good);
        }
        let signed = summit.state == 1;
        let theme = summit.theme;
        Self::hurt(governments, scene, host, good, closed * 4);
        let cause = scene.memory.of(Some(host), Topic::Diplomacy);
        scene.write(
            News::of(if signed { EventKind::SummitSigned } else { EventKind::SummitFailed }, host)
                .because(Because::Event(cause))
                .about(Topic::Diplomacy)
                .with(EffectKind::Choice, i64::from(theme))
                .with(EffectKind::Yes, closed),
        );
    }

    pub fn fits(&self, countries: usize, today: Date, next: EventId) -> bool {
        let rules = planet_rules();
        let real = |id: CountryId| id.index() < countries;
        let part = |by: i16| (0..=100).contains(&by);
        self.signs.len() <= 40
            && self.signs.iter().all(|one| {
                usize::from(one.swan) < rules.swans.len()
                    && real(one.place)
                    && one.since <= today
                    && one.state < 3
                    && one.event < next
                    && one.looked.iter().chain(&one.ready).all(|&id| real(id))
            })
            && self.works.iter().all(|one| {
                real(one.country)
                    && usize::from(one.project) < rules.projects.len()
                    && (0..1_000_000).contains(&one.done)
            })
            && self.order.len() <= 24
            && self.order.iter().all(|one| real(one.country) && (0..=10_000).contains(&one.weight))
            && (self.moneys.is_empty()
                || self.moneys.len() == MONEYS.len() && self.moneys.iter().all(|share| (0..=1_000).contains(share)))
            && (self.tools.is_empty()
                || self.tools.len() == TOOLS.len() && self.tools.iter().all(|share| (0..=1_000).contains(share)))
            && self.chains.iter().all(|one| real(one.port) && real(one.hurt))
            && self.summits.iter().all(|one| {
                real(one.host)
                    && usize::from(one.theme) < rules.themes.len()
                    && one.closed.len() == CLAUSES
                    && one.guests.len() <= 7
                    && one
                        .guests
                        .iter()
                        .all(|guest| real(guest.country) && part(guest.mood) && usize::from(guest.wants) < CLAUSES)
                    && one.round <= ROUNDS
                    && one.state < 3
            })
            && self.ours.iter().all(|one| {
                real(one.country)
                    && rules
                        .own
                        .get(usize::from(one.own))
                        .is_some_and(|own| one.gauges.len() == own.gauges.len() && one.used.len() == own.acts.len())
                    && one.gauges.iter().all(|&by| part(by))
            })
            && self.secrets.iter().all(|one| {
                real(one.country) && real(one.target) && usize::from(one.kind) < SECRETS.len() && one.state < 4
            })
    }
}

#[cfg(test)]
mod tests {
    use super::replaced;

    #[test]
    fn machines_never_bring_jobs_back() {
        assert_eq!(replaced(50_000, 400), 50_200);
        assert_eq!(replaced(179_900, 400), 180_000);
        assert_eq!(replaced(320_000, 400), 320_000, "a country with more than that keeps what it has");
    }
}
