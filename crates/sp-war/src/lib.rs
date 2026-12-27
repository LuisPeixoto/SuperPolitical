//! The war as it is seen from the table of who decides it. The fronts, the forces and the peace are of `sp-geopolitics`; here is why it is fought, who
//! commands, what arrives on the road, what is told and what is true, what it takes from home and what stays for forty years.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, Place, Topic, codec, toward};
use sp_geopolitics::conflicts::kind;
use sp_geopolitics::state::{Affairs, phase};
use sp_government::act::Me;
use sp_government::{Governments, Refusal, Scene};

/// What counts as having won.
pub const AIMS: [&str; 5] = ["defend", "land", "remove", "honour", "distract"];
/// How a general is. Nobody is all of it, and everybody is one of them first.
pub const TEMPERS: [&str; 4] = ["bold", "careful", "political", "disloyal"];
/// What a front needs to move.
pub const GOODS: [&str; 4] = ["fuel", "shells", "food", "roads"];
/// Countries that can end everything, with how many warheads there are in hundreds. The numbers are of public estimates of about 2024.
const NUCLEAR: [(&str, u8); 9] =
    [("US", 50), ("RU", 55), ("CN", 5), ("FR", 3), ("GB", 2), ("IN", 2), ("PK", 2), ("IL", 1), ("KP", 1)];
const REPORTS: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct General {
    /// The number their face and name come from.
    pub seed: u32,
    pub temper: u8,
    /// Out of 100.
    pub skill: i16,
    pub trust: i16,
}

codec!(General { seed, temper, skill, trust });

/// A paper that arrives from the front. It is late, and it says what somebody wanted it to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    pub day: Date,
    pub region: u32,
    /// 0 forward, 1 the same, 2 back.
    pub says: u8,
    pub truth: u8,
    pub dead_said: u32,
    pub dead: u32,
}

codec!(Report { day, region, says, truth, dead_said, dead });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub conflict: u32,
    /// 0 who began and 1 who answers.
    pub side: u8,
    pub aim: u8,
    /// Whether people were told the real reason.
    pub told: bool,
    pub general: General,
    /// The ones who wait to command, for when this one is not wanted any more.
    pub bench: Vec<General>,
    pub goods: Vec<i16>,
    pub reports: Vec<Report>,
    pub crimes: i16,
    /// Days since somebody asked for the truth.
    pub asked: Option<Date>,
    pub since: Date,
}

codec!(Room { conflict, side, aim, told, general, bench, goods, reports, crimes, asked, since });

/// What a war leaves in a country.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct After {
    pub veterans: i64,
    /// How they were received, out of 100.
    pub care: i16,
    /// How many still hate, out of 100. It takes two generations.
    pub hate: i16,
    /// Crimes that nobody judged yet.
    pub unjudged: i16,
}

codec!(After { veterans, care, hate, unjudged });

/// A light on a screen, some minutes before the end of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alarm {
    pub day: Date,
    pub other: CountryId,
    /// What the light says is really there.
    pub real: bool,
    /// 0 nobody answered, 1 waited, 2 called the other side, 3 answered with fire.
    pub answer: u8,
}

codec!(Alarm { day, other, real, answer });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    pub country: CountryId,
    /// 0 nothing, 1 fuel and bread by card, 2 everything by card.
    pub ration: u8,
    /// Steps of the ladder, from 0 (calm) to 5 (the key turned).
    pub ladder: u8,
    pub after: After,
    pub alarms: Vec<Alarm>,
}

codec!(Home { country, ration, ladder, after, alarms });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct War {
    pub rooms: Vec<Room>,
    pub homes: Vec<Home>,
}

codec!(War { rooms, homes });

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "warroom", rename_all = "camelCase", deny_unknown_fields)]
pub enum Order {
    /// Says what the war is for, and whether people hear the same.
    Aim {
        aim: u8,
        told: bool,
    },
    /// Another one commands.
    General {
        which: u8,
    },
    /// Sends more of something. It leaves somewhere else.
    Send {
        good: u8,
    },
    /// 0 holds a city whatever it costs, 1 takes civilians out first, 2 exchanges prisoners and 3 lets everything be done.
    Front {
        how: u8,
    },
    /// Gives something to who fights beside, before they ask for more.
    Ally {
        which: u8,
    },
    /// Asks for the numbers without the general.
    Truth,
    Ration {
        level: u8,
    },
    /// Up or down the ladder.
    Ladder {
        up: bool,
    },
    /// Answers a light on a screen: 1 waits, 2 calls and 3 fires.
    Alarm {
        answer: u8,
    },
    /// 0 pays and heals the ones who came back, 1 judges what was done.
    After {
        how: u8,
    },
}

/// What the world has to do because of an order that cannot be taken back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    /// Fire fell on two countries.
    Fire(CountryId, CountryId, EventId),
}

pub fn warheads(code: &str) -> u8 {
    NUCLEAR.iter().find(|(own, _)| *own == code).map_or(0, |(_, many)| *many)
}

fn general(random: &mut sp_core::Random) -> General {
    General {
        seed: random.below(1 << 30),
        temper: random.below(4) as u8,
        skill: 34 + random.below(50) as i16,
        trust: 50,
    }
}

impl War {
    pub fn home(&self, country: CountryId) -> Option<&Home> {
        self.homes.iter().find(|home| home.country == country)
    }

    /// Puts a light on the screen of a country. For tests and for scenarios.
    pub fn light(&mut self, country: CountryId, alarm: Alarm) {
        self.home_mut(country).alarms.push(alarm);
    }

    fn home_mut(&mut self, country: CountryId) -> &mut Home {
        let at = self.homes.iter().position(|home| home.country == country).unwrap_or_else(|| {
            self.homes.push(Home { country, ration: 0, ladder: 0, after: After::default(), alarms: Vec::new() });
            self.homes.len() - 1
        });
        &mut self.homes[at]
    }

    /// The room of a country at war, for each country that somebody plays.
    fn open(&mut self, affairs: &Affairs, scene: &Scene<'_>, players: &[CountryId]) {
        let fought = |conflict: &sp_geopolitics::state::Conflict| {
            conflict.phase != phase::ENDED && conflict.kind != kind::TRADE_WAR && conflict.kind != kind::COUP
        };
        for conflict in affairs.conflicts.iter().filter(|one| fought(one)) {
            for (side, country) in conflict.sides.iter().enumerate() {
                let Some(country) = country.filter(|country| players.contains(country)) else { continue };
                if self.rooms.iter().any(|room| room.conflict == conflict.number && usize::from(room.side) == side) {
                    continue;
                }
                let mut random = scene.random(stream::WAR, conflict.number << 1 | side as u32);
                self.rooms.push(Room {
                    conflict: conflict.number,
                    side: side as u8,
                    aim: u8::from(side == 0),
                    told: true,
                    general: general(&mut random),
                    bench: (0..3).map(|_| general(&mut random)).collect(),
                    goods: vec![62, 58, 66, 54],
                    reports: Vec::new(),
                    crimes: 0,
                    asked: None,
                    since: scene.day,
                });
                self.home_mut(country);
            }
        }
        let over: Vec<Room> = self
            .rooms
            .iter()
            .filter(|room| !affairs.conflicts.iter().any(|one| one.number == room.conflict && fought(one)))
            .cloned()
            .collect();
        for room in over {
            let ended = affairs.conflicts.iter().find(|one| one.number == room.conflict);
            let Some(country) = ended.and_then(|one| one.sides[usize::from(room.side)]) else { continue };
            let people = ended.map_or(0, |one| one.people[usize::from(room.side)]);
            let after = &mut self.home_mut(country).after;
            // Who comes back is not who left.
            after.veterans += people * 9 / 10;
            after.care = 40;
            after.hate = (after.hate + 44).min(100);
            after.unjudged = (after.unjudged + room.crimes).min(100);
        }
        self.rooms.retain(|room| affairs.conflicts.iter().any(|one| one.number == room.conflict && fought(one)));
    }

    /// Ten days of war. What arrives on the road decides more than courage, and what is told is not what happened.
    pub fn week(&mut self, affairs: &mut Affairs, scene: &mut Scene<'_>, players: &[CountryId]) {
        self.open(affairs, scene, players);
        for at in 0..self.rooms.len() {
            let Some(conflict) = affairs.conflicts.iter_mut().find(|one| one.number == self.rooms[at].conflict) else {
                continue;
            };
            let side = usize::from(self.rooms[at].side);
            let Some(country) = conflict.sides[side] else { continue };
            let ration = i16::from(self.home(country).map_or(0, |home| home.ration));
            let room = &mut self.rooms[at];
            let mut random = scene.random(stream::WAR, room.conflict | (side as u32) << 24);
            for (good, stock) in room.goods.iter_mut().enumerate() {
                let used = 5 + random.below(5) as i16 + if room.general.temper == 0 { 2 } else { 0 };
                let arrives = 4 + ration * 2 + if good == 3 { 1 } else { 0 };
                *stock = (*stock + arrives - used).clamp(0, 100);
            }
            let least = room.goods.iter().copied().min().unwrap_or(0);
            // A front with no fuel is a photograph of a front.
            let push = i64::from(least - 40) / 9
                + i64::from(room.general.skill - 55) / 12
                + match room.general.temper {
                    0 => i64::from(random.below(9)) - 3,
                    1 => 1,
                    2 => -1,
                    _ => -3,
                };
            conflict.strength[side] = (conflict.strength[side] + push * 3).clamp(40, 1_000);
            // People go on longer when they know what for. When they find out that it was another reason, they stop.
            let faith = match (room.told, room.aim) {
                (true, 0) => 3,
                (true, 1) => 0,
                (true, _) => -3,
                (false, _) => -5,
            };
            conflict.support[side] = (conflict.support[side] + faith - i64::from(ration) * 2).clamp(0, 1_000);
            if room.general.temper == 0 && random.chance(1, 7) {
                room.crimes = (room.crimes + 3).min(100);
            }
            let truth: u8 = match push {
                1.. => 0,
                0 | -1 => 1,
                _ => 2,
            };
            let dead = (conflict.past.first().copied().unwrap_or(0) / 3).clamp(0, 4_000_000) as u32;
            // Each general lies in their own way, and the honest ones are only late.
            let says = match room.general.temper {
                _ if room.asked.is_some_and(|day| scene.day.days() - day.days() < 40) => truth,
                0 => truth.saturating_sub(1),
                1 => truth,
                2 => 0,
                _ => {
                    if truth == 0 {
                        1
                    } else {
                        0
                    }
                }
            };
            let region = conflict
                .fronts
                .get(random.below(conflict.fronts.len().max(1) as u32) as usize)
                .map_or(0, |front| front.region);
            room.reports.insert(
                0,
                Report {
                    day: scene.day,
                    region,
                    says,
                    truth,
                    dead_said: if says == truth { dead } else { dead / 3 },
                    dead,
                },
            );
            room.reports.truncate(REPORTS);
        }
    }

    /// A month at home: hate and veterans grow old, and sometimes a screen lights up.
    pub fn month(
        &mut self,
        governments: &mut Governments,
        affairs: &mut Affairs,
        scene: &mut Scene<'_>,
    ) -> Vec<(CountryId, EventId)> {
        let mut lit = Vec::new();
        // Who came for a reason leaves when the reason is over, when it goes badly, or when nobody said thank you.
        for room in &self.rooms {
            let side = usize::from(room.side);
            let Some(conflict) = affairs.conflicts.iter_mut().find(|one| one.number == room.conflict) else { continue };
            let Some(own) = conflict.sides[side] else { continue };
            let mut random = scene.random(stream::WAR, room.conflict | 3 << 27);
            let tired = if conflict.support[side] < 400 { 6 } else { 2 };
            let ties = &affairs.ties;
            let leaves =
                conflict.allies[side].iter().position(|&ally| ties.trust(own, ally) < 560 && random.chance(tired, 40));
            if let Some(at) = leaves {
                let ally = conflict.allies[side].remove(at);
                let cause = scene.memory.of(Some(own), Topic::War);
                scene.write(
                    News::of(EventKind::AllyLeft, own)
                        .because(Because::Event(cause))
                        .about(Topic::War)
                        .with(EffectKind::Country, i64::from(ally.0)),
                );
            }
        }
        for at in 0..self.homes.len() {
            let home = &mut self.homes[at];
            let country = home.country;
            home.after.hate = toward(home.after.hate.into(), 0, 190) as i16;
            home.after.veterans -= home.after.veterans / 380;
            let cold = (50 - i64::from(home.after.care)).max(0) * home.after.veterans.min(400_000) / 4_000_000;
            for said in &mut governments.nations[country.index()].said {
                *said = (*said - cold - i64::from(home.ration) * 3).clamp(-1_000, 1_000);
            }
            home.ladder = home.ladder.saturating_sub(u8::from(home.ladder > 0 && scene.day.parts().1 % 3 == 0));
            let own = warheads(&scene.geography.country(country).code);
            // A light needs two countries that can do it, and that are already looking at each other.
            let enemy = affairs.conflicts.iter().filter(|one| one.phase == phase::ACTIVE).find_map(|one| {
                let other = if one.sides[0] == Some(country) {
                    one.sides[1]
                } else if one.sides[1] == Some(country) {
                    one.sides[0]
                } else {
                    None
                };
                other.filter(|other| warheads(&scene.geography.country(*other).code) > 0)
            });
            let Some(other) = enemy.filter(|_| own > 0) else { continue };
            let mut random = scene.random(stream::WAR, country.0 | 1 << 26);
            if random.chance(2 + u32::from(home.ladder) * 4, 60)
                && home.alarms.last().is_none_or(|last| scene.day.days() - last.day.days() > 90)
            {
                // Almost always it is the sun on a cloud.
                let real = home.ladder >= 4 && random.chance(1, 9);
                home.alarms.push(Alarm { day: scene.day, other, real, answer: 0 });
                let cause = scene.memory.of(Some(country), Topic::War);
                let event = scene
                    .write(News::of(EventKind::ScreenLit, country).because(Because::Event(cause)).about(Topic::War));
                lit.push((country, event));
            }
        }
        lit
    }

    pub fn act(
        &mut self,
        governments: &mut Governments,
        affairs: &mut Affairs,
        scene: &mut Scene<'_>,
        order: &Order,
    ) -> Result<(EventId, Option<Duty>), Refusal> {
        let me = governments.me.clone().ok_or(Refusal::NoOffice)?;
        let country = me.country(scene.geography);
        if me.place != Place::Country(country) || !me.governs(scene.rules) {
            return Err(Refusal::NotYourPower);
        }
        let at = self.rooms.iter().position(|room| {
            affairs
                .conflicts
                .iter()
                .any(|one| one.number == room.conflict && one.sides[usize::from(room.side)] == Some(country))
        });
        let day = scene.day;
        let own = warheads(&scene.geography.country(country).code);
        let mut duty = None;
        let (price, amount) = match *order {
            Order::Aim { aim, .. } if usize::from(aim) < AIMS.len() => (3, i64::from(aim)),
            Order::General { which } if at.is_some_and(|at| usize::from(which) < self.rooms[at].bench.len()) => (6, 10),
            Order::Send { good } if usize::from(good) < GOODS.len() => (5, 20 + i64::from(good)),
            Order::Front { how } if how < 4 => ([6, 5, 3, 1][usize::from(how)], 30 + i64::from(how)),
            Order::Ally { which } => (5, 90 + i64::from(which)),
            Order::Truth => (4, 40),
            Order::Ration { level } if level < 3 => (4, 50 + i64::from(level)),
            Order::Ladder { up } => {
                if own == 0 {
                    return Err(Refusal::NotYourPower);
                }
                (if up { 4 } else { 2 }, 60 + i64::from(up))
            }
            Order::Alarm { answer } if (1..=3).contains(&answer) => (0, 70 + i64::from(answer)),
            Order::After { how } if how < 2 => ([6, 9][usize::from(how)], 80 + i64::from(how)),
            _ => return Err(Refusal::OutOfLimits),
        };
        let needs_room =
            !matches!(order, Order::Ration { .. } | Order::Ladder { .. } | Order::Alarm { .. } | Order::After { .. });
        if needs_room && at.is_none() {
            return Err(Refusal::Gone);
        }
        if let Order::Alarm { .. } = order
            && !self
                .home(country)
                .and_then(|home| home.alarms.last())
                .is_some_and(|last| last.answer == 0 && day.days() - last.day.days() < 20)
        {
            return Err(Refusal::Gone);
        }
        spend(governments, price)?;
        if let Some(room) = at.map(|at| &mut self.rooms[at]) {
            let side = usize::from(room.side);
            let conflict = affairs.conflicts.iter_mut().find(|one| one.number == room.conflict);
            match *order {
                Order::Aim { aim, told } => (room.aim, room.told) = (aim, told),
                Order::General { which } => {
                    let new = room.bench.remove(usize::from(which));
                    let old = std::mem::replace(&mut room.general, new);
                    room.bench.push(old);
                    room.asked = None;
                }
                Order::Send { good } => {
                    for (at, stock) in room.goods.iter_mut().enumerate() {
                        *stock = if at == usize::from(good) { (*stock + 24).min(100) } else { (*stock - 5).max(0) };
                    }
                }
                Order::Front { how } => {
                    if let Some(conflict) = conflict {
                        let (strength, support, crimes) =
                            [(26, -34, 4), (-16, 22, -4), (-4, 30, -2), (38, -12, 26)][usize::from(how)];
                        conflict.strength[side] = (conflict.strength[side] + strength).clamp(40, 1_000);
                        conflict.support[side] = (conflict.support[side] + support).clamp(0, 1_000);
                        room.crimes = (room.crimes + crimes).clamp(0, 100);
                    }
                }
                Order::Ally { which } => {
                    let friend = conflict.and_then(|one| one.allies[side].get(usize::from(which)).copied());
                    affairs.ties.change(country, friend.ok_or(Refusal::Gone)?, 70);
                }
                Order::Truth => {
                    room.asked = Some(day);
                    room.general.trust = (room.general.trust - 12).max(0);
                }
                _ => {}
            }
        }
        let home = self.home_mut(country);
        match *order {
            Order::Ration { level } => home.ration = level,
            Order::Ladder { up } => {
                home.ladder = if up { (home.ladder + 1).min(5) } else { home.ladder.saturating_sub(1) }
            }
            Order::After { how: 0 } => home.after.care = (home.after.care + 22).min(100),
            Order::After { .. } => {
                home.after.unjudged = 0;
                home.after.hate = (home.after.hate - 12).max(0);
            }
            Order::Alarm { answer } => {
                if let Some(last) = home.alarms.last_mut() {
                    last.answer = answer;
                    match answer {
                        2 => home.ladder = home.ladder.saturating_sub(2),
                        3 => home.ladder = 5,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        let event = decided(scene, &me, country, amount);
        if let (Order::Alarm { answer }, Some(last)) = (order, self.home(country).and_then(|home| home.alarms.last()))
            && (*answer == 3 || last.real)
        {
            duty = Some(Duty::Fire(country, last.other, event));
        }
        Ok((event, duty))
    }

    pub fn fits(&self, countries: usize, today: Date) -> bool {
        let part = |by: i16| (0..=100).contains(&by);
        let general = |one: &General| usize::from(one.temper) < TEMPERS.len() && part(one.skill) && part(one.trust);
        self.rooms.len() <= 64
            && self.rooms.iter().all(|room| {
                room.side < 2
                    && usize::from(room.aim) < AIMS.len()
                    && general(&room.general)
                    && room.bench.len() <= 4
                    && room.bench.iter().all(general)
                    && room.goods.len() == GOODS.len()
                    && room.goods.iter().all(|&by| part(by))
                    && room.reports.len() <= REPORTS
                    && room.reports.iter().all(|one| one.says < 3 && one.truth < 3)
                    && part(room.crimes)
                    && room.since <= today
            })
            && self.homes.len() <= countries
            && self.homes.iter().all(|home| {
                home.country.index() < countries
                    && home.ration < 3
                    && home.ladder <= 5
                    && home.after.veterans >= 0
                    && [home.after.care, home.after.hate, home.after.unjudged].into_iter().all(part)
                    && home.alarms.len() <= 200
                    && home.alarms.iter().all(|one| one.other.index() < countries && one.answer <= 3)
            })
    }
}

fn spend(governments: &mut Governments, points: i64) -> Result<(), Refusal> {
    let me = governments.me.as_mut().ok_or(Refusal::NoOffice)?;
    if me.capital < points * 1_000 {
        return Err(Refusal::NoCapital);
    }
    me.capital -= points * 1_000;
    Ok(())
}

fn decided(scene: &mut Scene<'_>, me: &Me, country: CountryId, amount: i64) -> EventId {
    let cause = scene.memory.of(Some(country), Topic::War);
    scene.write(
        News::of(EventKind::WarOrder, country)
            .because(Because::Event(cause))
            .person(me.person)
            .with(EffectKind::Choice, amount),
    )
}
