//! What who governs a country can do with the others (GEO-06, GEO-08, DEF-04, DEF-10, SOC-11). Each one says no with the same reasons as the acts of a
//! government, costs strength, and leaves an event with its cause.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, ONE, Random, Topic, part, scale};
use sp_economy::Area;
use sp_government::{Governments, Refusal, Scene};

use crate::brief::Brief;
use crate::conflicts::{self, FIGHTS, kind};
use crate::energy::HYDRO;
use crate::rules::{SOURCES, world_rules};
use crate::state::{Affairs, Ambassador, Desk, Energy, Loan, Plant, Program, Request, Table, Visit, outcome, phase};
use crate::ties::flag;
use crate::{Duty, move_money};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "world", rename_all = "camelCase", deny_unknown_fields)]
pub enum Move {
    /// Goes to another country, or invites who governs it.
    Visit {
        country: u32,
        topic: u8,
        host: bool,
    },
    /// Studies what the other side wants before a visit.
    Prepare {
        visit: u32,
    },
    /// Talks for some minutes.
    Call {
        country: u32,
    },
    /// Names who represents the country there. `favour` is somebody that a party asked for.
    Ambassador {
        country: u32,
        favour: bool,
    },
    /// Gives money, from 1 (a little) to 3 (a lot).
    Aid {
        country: u32,
        size: u8,
    },
    Lend {
        country: u32,
        size: u8,
        conditions: bool,
    },
    /// Asks another country for a loan.
    Ask {
        country: u32,
        size: u8,
    },
    Sanction {
        country: u32,
        embargo: bool,
    },
    Lift {
        country: u32,
    },
    Expel {
        country: u32,
    },
    Break {
        country: u32,
    },
    Restore {
        country: u32,
    },
    /// Opens a table for a kind of treaty.
    Table {
        country: u32,
        kind: u8,
    },
    /// Puts a clause in the proposal, or takes it out.
    Clause {
        table: u32,
        clause: u8,
        giver: u8,
        on: bool,
    },
    Offer {
        table: u32,
    },
    /// Asks for one more thing.
    More {
        table: u32,
    },
    Leave {
        table: u32,
    },
    /// Ends a treaty before its time.
    Denounce {
        treaty: u32,
    },
    Motion {
        bloc: u8,
        kind: u8,
        about: Option<u32>,
    },
    /// Talks to a country about a vote.
    Campaign {
        motion: u32,
        country: u32,
    },
    Soften {
        motion: u32,
    },
    Ballot {
        motion: u32,
        vote: u8,
    },
    Enter {
        bloc: u8,
    },
    Exit {
        bloc: u8,
    },
    Reply {
        request: u32,
        yes: bool,
    },
    /// Part of the defence budget for equipment, in thousandths.
    Equipment {
        share: i64,
    },
    Service {
        level: u8,
    },
    Program {
        kind: u8,
    },
    Cancel {
        kind: u8,
    },
    Mobilize {
        people: i64,
    },
    /// 0 takes it to the UN, 1 offers to share, 2 asks for a mediator, 3 presses harder.
    Dispute {
        dispute: u32,
        how: u8,
    },
    /// Helps two others to talk.
    Mediate {
        dispute: u32,
    },
    Order {
        conflict: u32,
        region: u32,
        order: u8,
    },
    Truce {
        conflict: u32,
    },
    /// 0 gives back what was taken, 1 everything stays as it is, 2 asks for the region.
    Peace {
        conflict: u32,
        terms: u8,
    },
    War {
        dispute: u32,
    },
    /// Joins a mission with some people. None is only doctors.
    Troops {
        mission: u32,
        people: i64,
    },
    Recognize {
        region: u32,
        yes: bool,
    },
    /// 0 price of fuel, 1 help for solar energy, 2 price of carbon, in thousandths of their range.
    Energy {
        which: u8,
        value: i64,
    },
    Plant {
        source: u8,
        power: i64,
    },
    /// 0 border, 1 refuge, 2 naturalization, 3 attracting professionals.
    Door {
        which: u8,
        value: u8,
    },
}

type Done = Result<(EventId, Vec<Duty>), Refusal>;

impl Move {
    /// How much strength it takes, out of 100.
    pub fn price(&self) -> i64 {
        match self {
            Self::War { .. } => 20,
            Self::Break { .. } | Self::Service { .. } | Self::Enter { .. } | Self::Exit { .. } => 8,
            Self::Sanction { .. }
            | Self::Mobilize { .. }
            | Self::Peace { .. }
            | Self::Denounce { .. }
            | Self::Motion { .. } => 5,
            Self::Visit { .. }
            | Self::Expel { .. }
            | Self::Dispute { .. }
            | Self::Mediate { .. }
            | Self::Table { .. }
            | Self::Truce { .. } => 4,
            Self::Campaign { .. }
            | Self::Offer { .. }
            | Self::Soften { .. }
            | Self::More { .. }
            | Self::Restore { .. }
            | Self::Recognize { .. } => 3,
            Self::Aid { .. }
            | Self::Ask { .. }
            | Self::Lend { .. }
            | Self::Ambassador { .. }
            | Self::Program { .. }
            | Self::Plant { .. }
            | Self::Door { .. } => 2,
            Self::Call { .. }
            | Self::Prepare { .. }
            | Self::Order { .. }
            | Self::Energy { .. }
            | Self::Equipment { .. }
            | Self::Cancel { .. } => 1,
            Self::Clause { .. }
            | Self::Leave { .. }
            | Self::Ballot { .. }
            | Self::Reply { .. }
            | Self::Lift { .. }
            | Self::Troops { .. } => 0,
        }
    }
}

/// Dollars of a help of each size, by the size of who gives it.
pub fn size_of_help(product: i64, size: u8) -> i64 {
    part(product, [40, 160, 500][usize::from(size.clamp(1, 3)) - 1])
}

impl Affairs {
    /// The desk of who governs: it opens with the office and closes with it.
    pub(crate) fn keep_desk(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, briefs: &[Brief]) {
        let Some(home) = Self::mine(governments) else {
            self.desk = None;
            return;
        };
        if self.desk.as_ref().is_none_or(|desk| desk.country != home) {
            self.desk = Some(self.open_desk(scene, home, briefs));
        }
        self.visits_of_today(scene, governments, briefs, home);
        self.requests_of_today(scene, briefs, home);
        let Some(desk) = &mut self.desk else { return };
        let (_, _, day) = scene.day.parts();
        if day == 1 {
            desk.called.clear();
            for ambassador in &mut desk.ambassadors {
                let mut random = scene.random(stream::DIPLOMACY, ambassador.person.0 | 1 << 27);
                let skill = i64::from(scene.people.traits(scene.geography, scene.seed, ambassador.person).skills[1]);
                let goal = if ambassador.favour { skill / 2 + 10 } else { skill * 7 / 10 + 28 };
                ambassador.grip =
                    (sp_core::toward(ambassador.grip, goal, 6) + i64::from(random.below(9)) - 4).clamp(2, 98);
                self.ties.change(home, ambassador.country, (ambassador.grip - 45) / 12);
            }
            desk.ambassadors.retain(|one| scene.people.is_alive(one.person));
            for table in &mut desk.tables {
                // Nobody waits for ever.
                if table.state == 0 && scene.day.days() - table.since.days() > 120 {
                    table.patience -= 12;
                    if table.patience <= 0 {
                        table.state = 2;
                    }
                }
            }
            let old = scene.day.plus_years(-2);
            desk.tables.retain(|table| table.state == 0 || table.since > old);
            desk.visits.retain(|visit| visit.state < 3 || visit.day > old);
        }
        // Who commands dies too.
        for at in 0..desk.commanders.len() {
            if !scene.people.is_alive(desk.commanders[at].0) {
                desk.commanders[at] = commander(scene, home, at as u32);
            }
        }
    }

    fn open_desk(&mut self, scene: &mut Scene<'_>, home: CountryId, briefs: &[Brief]) -> Desk {
        let commanders = (0..3).map(|at| commander(scene, home, at)).collect();
        let mut desk = Desk {
            country: home,
            tables: Vec::new(),
            ambassadors: Vec::new(),
            visits: Vec::new(),
            requests: Vec::new(),
            commanders,
            called: Vec::new(),
            word: 60,
        };
        // Somebody is already in the countries that matter the most.
        let mut others: Vec<(i64, CountryId)> = scene
            .geography
            .country_ids()
            .filter(|&id| id != home && self.ties.is(home, id, flag::EMBASSY))
            .map(|id| (i64::from(self.ties.trade[crate::ties::pair(home, id)]) * 3 + briefs[id.index()].power, id))
            .collect();
        others.sort_unstable_by_key(|&(weight, id)| (std::cmp::Reverse(weight), id.0));
        for (_, id) in others.into_iter().take(12) {
            let favour = scene.random(stream::DIPLOMACY, id.0 | 1 << 28).chance(1, 4);
            desk.ambassadors.push(ambassador(scene, home, id, favour));
        }
        desk
    }

    /// What was marked for today happens, and others propose what they want.
    fn visits_of_today(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        briefs: &[Brief],
        home: CountryId,
    ) {
        let Some(desk) = &self.desk else { return };
        let due: Vec<usize> = (0..desk.visits.len())
            .filter(|&at| desk.visits[at].state < 3 && desk.visits[at].day <= scene.day)
            .collect();
        for at in due {
            let Some(visit) = self.desk.as_ref().map(|desk| desk.visits[at]) else { continue };
            let head = scene.head(visit.with);
            let mine = scene.head(home).map(|person| scene.traits(person));
            let mut random = scene.random(stream::DIPLOMACY, visit.number | 1 << 29);
            // Speaking and bargaining matter, and studying before matters more.
            let skill = mine.map_or(50, |traits| (i64::from(traits.skills[0]) + i64::from(traits.skills[1])) / 2);
            let goals = self.postures[visit.with.index()].goals;
            let wanted = goals.contains(&visit.topic);
            let result = (skill - 40) / 2
                + if visit.state == 2 { 18 } else { 0 }
                + if wanted { 22 } else { 0 }
                + i64::from(random.below(31))
                - 8;
            let result = result.clamp(-25, 80);
            let mut news = News::of(EventKind::VisitMade, home)
                .because(Because::Of(Topic::Diplomacy))
                .because(Because::Abroad(visit.with, Topic::Diplomacy))
                .about(Topic::Diplomacy)
                .with(EffectKind::Country, i64::from(visit.with.0))
                .with(EffectKind::Topic, i64::from(visit.topic))
                .with(EffectKind::Worked, i64::from(result > 12));
            news.people = [scene.head(home), head].into_iter().flatten().collect();
            let event = scene.write(news);
            if visit.kind == 2 {
                if let Some(bloc) = self.bloc(visit.bloc).cloned() {
                    for member in bloc.members {
                        self.ties.change(home, member, result / 4);
                    }
                }
            } else {
                self.ties.change(home, visit.with, result);
                self.ties.note(home, visit.with, event);
                if let Some(at) = self
                    .disputes
                    .iter()
                    .position(|one| one.ended.is_none() && one.sides.contains(&home) && one.sides.contains(&visit.with))
                {
                    self.disputes[at].tension = (self.disputes[at].tension - result.max(0) * 2).max(0);
                    self.disputes[at].link(event);
                }
            }
            if let Some(desk) = &mut self.desk {
                desk.visits[at].state = 3;
                desk.visits[at].result = result;
            }
            let _ = &governments;
        }
        // Invitations and summits, about once a month.
        let (_, _, day) = scene.day.parts();
        if day != 10 {
            return;
        }
        let mut random = scene.random(stream::DIPLOMACY, home.0 | 1 << 30);
        let waiting = self.desk.as_ref().map_or(0, |desk| desk.visits.iter().filter(|visit| visit.state < 3).count());
        if waiting >= 6 {
            return;
        }
        let number = self.number();
        let topic = |affairs: &Self, id: CountryId| affairs.postures[id.index()].goals[0];
        let visit = if random.chance(2, 5) {
            let blocs: Vec<(u8, CountryId)> = self
                .blocs
                .iter()
                .filter(|bloc| bloc.members.binary_search(&home).is_ok() && bloc.members.len() < 60)
                .map(|bloc| (bloc.number, bloc.chair))
                .collect();
            random.pick(&blocs).copied().map(|(bloc, chair)| Visit {
                number,
                kind: 2,
                with: if chair == home {
                    scene
                        .geography
                        .country_ids()
                        .find(|&id| {
                            id != home && self.bloc(bloc).is_some_and(|one| one.members.binary_search(&id).is_ok())
                        })
                        .unwrap_or(home)
                } else {
                    chair
                },
                bloc,
                topic: topic(self, chair),
                day: scene.day.plus_days(20 + random.below(40) as i32),
                state: 1,
                result: 0,
            })
        } else {
            let close: Vec<CountryId> = scene
                .geography
                .country_ids()
                .filter(|&id| {
                    id != home
                        && briefs[id.index()].lived
                        && self.ties.trust(home, id) > 520
                        && briefs[id.index()].power > 12
                })
                .collect();
            random.pick(&close).copied().map(|with| Visit {
                number,
                kind: 1,
                with,
                bloc: 0,
                topic: topic(self, with),
                day: scene.day.plus_days(15 + random.below(45) as i32),
                state: 1,
                result: 0,
            })
        };
        if let (Some(visit), Some(desk)) = (visit, &mut self.desk) {
            desk.visits.push(visit);
        }
    }

    /// What others ask, and what happens when nobody answers.
    fn requests_of_today(&mut self, scene: &mut Scene<'_>, briefs: &[Brief], home: CountryId) {
        let Some(desk) = &mut self.desk else { return };
        let late: Vec<Request> = desk.requests.iter().copied().filter(|one| one.due <= scene.day).collect();
        desk.requests.retain(|one| one.due > scene.day);
        for one in late {
            self.ties.change(home, one.from, -12);
        }
        let (_, _, day) = scene.day.parts();
        if day != 12 && day != 24 {
            return;
        }
        let waiting = self.desk.as_ref().map_or(0, |desk| desk.requests.len());
        let mut random = scene.random(stream::DIPLOMACY, home.0 | 1 << 31);
        if waiting >= 5 || !random.chance(3, 5) {
            return;
        }
        let asked = |affairs: &Self, kind: u8, what: i64| {
            affairs
                .desk
                .as_ref()
                .is_some_and(|desk| desk.requests.iter().any(|one| one.kind == kind && one.what == what))
        };
        let due = scene.day.plus_days(35);
        // A mission that needs people comes first, then a new country that wants to be accepted, and then money.
        let mission = self.missions.iter().find(|one| {
            one.ended.is_none()
                && !one.troops.iter().any(|(id, _)| *id == home)
                && self.bloc(one.bloc).is_some_and(|bloc| bloc.members.binary_search(&home).is_ok())
        });
        let state = self
            .controls
            .iter()
            .find(|one| !one.accepted.contains(&home) && scene.geography.regions[one.region as usize].country != home);
        let request = if let Some(mission) = mission.filter(|one| !asked(self, 1, one.number.into())) {
            Some((1, mission.troops.first().map_or(mission.place, |&(id, _)| id), i64::from(mission.number)))
        } else if let Some(control) = state.filter(|one| !asked(self, 3, one.region.into())) {
            Some((
                3,
                control.by.unwrap_or(scene.geography.regions[control.region as usize].country),
                i64::from(control.region),
            ))
        } else {
            scene
                .geography
                .country_ids()
                .filter(|&id| {
                    id != home
                        && briefs[id.index()].lived
                        && self.ties.trust(home, id) > 500
                        && briefs[id.index()].product < briefs[home.index()].product
                })
                .filter(|&id| scene.economy.nations[id.index()].notch > 9 || briefs[id.index()].drought)
                .max_by_key(|&id| (self.ties.trust(home, id) + i64::from(random.below(200)), std::cmp::Reverse(id.0)))
                .map(|id| {
                    (
                        0,
                        id,
                        part(briefs[id.index()].product, 4_000)
                            .min(size_of_help(briefs[home.index()].product, 3))
                            .max(1),
                    )
                })
        };
        let number = self.number();
        if let (Some((kind, from, what)), Some(desk)) = (request, &mut self.desk)
            && !desk.requests.iter().any(|one| one.kind == kind && one.from == from)
        {
            desk.requests.push(Request { number, kind, from, what, since: scene.day, due });
        }
    }

    /// The chance of the other side saying yes to a proposal, from 0 to 100, with what weighs on it: what they win, trust, who they are close to and
    /// how long it already took.
    pub fn chance_of(&self, briefs: &[Brief], home: CountryId, table: &Table) -> (i64, [i64; 4]) {
        let sides = [home, table.with];
        let on: Vec<(u8, u8)> = table.clauses.iter().filter(|(_, on)| *on).map(|(clause, _)| *clause).collect();
        let points = self.balance(&on, briefs, sides);
        let crossed =
            on.iter().filter(|&&(clause, giver)| giver == 1 && table.lines[0].contains(&clause)).count() as i64;
        let trust = (self.ties.trust(home, table.with) - 470) / 11;
        // Friends that are not friends of the player press them.
        let pressure = self
            .treaties_of(table.with)
            .map(|treaty| treaty.other(table.with))
            .filter(|&id| id != home && self.ties.trust(id, home) < 400)
            .map(|id| briefs[id.index()].power / 90)
            .sum::<i64>()
            .min(22);
        let slow = i64::from(table.round) * 3 + (60 - table.patience).max(0) / 5;
        let parts = [points[1] * 2 - crossed * 45, trust, -pressure, -slow];
        ((46 + parts.iter().sum::<i64>()).clamp(1, 97), parts)
    }

    /// The margin of a chance: what is not known about the other side.
    pub fn doubt_of(&self, home: CountryId, with: CountryId) -> i64 {
        let known = self
            .desk
            .as_ref()
            .and_then(|desk| desk.ambassadors.iter().find(|one| one.country == with))
            .map_or(0, |one| one.grip);
        let _ = home;
        16 - known / 10
    }

    /// The player does something with the world.
    pub fn act(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, step: &Move) -> Done {
        let home = Self::mine(governments).ok_or(if governments.me.is_some() {
            Refusal::NotYourPower
        } else {
            Refusal::NoOffice
        })?;
        let capital = governments.me.as_ref().map_or(0, |me| me.capital);
        if capital < step.price() * 1000 {
            return Err(Refusal::NoCapital);
        }
        let briefs = self.briefs(&scene.view(), governments);
        if self.desk.as_ref().is_none_or(|desk| desk.country != home) {
            self.desk = Some(self.open_desk(scene, home, &briefs));
        }
        let done = self.carry(scene, governments, &briefs, home, step)?;
        if let Some(me) = &mut governments.me {
            me.capital = (me.capital - step.price() * 1000).max(0);
        }
        Ok(done)
    }

    #[expect(clippy::too_many_lines, reason = "one arm for each thing that can be done")]
    fn carry(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        briefs: &[Brief],
        home: CountryId,
        step: &Move,
    ) -> Done {
        let other = |id: u32| -> Result<CountryId, Refusal> {
            let id = CountryId(id);
            (id.index() < briefs.len() && id != home && briefs[id.index()].lived).then_some(id).ok_or(Refusal::Gone)
        };
        let done = |event: EventId| Ok((event, Vec::new()));
        let person = scene.head(home);
        // What has no event of its own is something the player decided.
        let decided = |scene: &mut Scene<'_>, what: EffectKind, amount: i64, cause: Because, about: Topic| {
            let mut news = News::of(EventKind::PlayerDecided, home)
                .because(cause)
                .because(Because::Of(Topic::Government))
                .with(what, amount);
            news.people = person.into_iter().collect();
            news.about = vec![about];
            scene.write(news)
        };
        let today = scene.day;
        match *step {
            Move::Visit { country, topic, host } => {
                let with = other(country)?;
                if usize::from(topic) >= world_rules().goals.len() {
                    return Err(Refusal::OutOfLimits);
                }
                if self.ties.is(home, with, flag::BROKEN | flag::WAR) {
                    return Err(Refusal::NotNow);
                }
                let number = self.number();
                let trust = self.ties.trust(home, with);
                let mut random = scene.random(stream::DIPLOMACY, number | 1 << 29);
                let desk = self.desk.as_mut().ok_or(Refusal::NoOffice)?;
                if desk.visits.iter().any(|visit| visit.state < 3 && visit.with == with && visit.kind < 2) {
                    return Err(Refusal::Already);
                }
                let accepts = trust > 300 + i64::from(random.below(90));
                desk.visits.push(Visit {
                    number,
                    kind: u8::from(host),
                    with,
                    bloc: 0,
                    topic,
                    day: today.plus_days(12 + random.below(16) as i32),
                    state: if accepts { 1 } else { 4 },
                    result: 0,
                });
                done(decided(
                    scene,
                    EffectKind::Country,
                    i64::from(with.0),
                    Because::Of(Topic::Diplomacy),
                    Topic::Diplomacy,
                ))
            }
            Move::Prepare { visit } => {
                let desk = self.desk.as_mut().ok_or(Refusal::NoOffice)?;
                let visit =
                    desk.visits.iter_mut().find(|one| one.number == visit && one.state < 3).ok_or(Refusal::Gone)?;
                if visit.state == 2 {
                    return Err(Refusal::Already);
                }
                visit.state = 2;
                let with = visit.with;
                done(decided(
                    scene,
                    EffectKind::Country,
                    i64::from(with.0),
                    Because::Of(Topic::Diplomacy),
                    Topic::Diplomacy,
                ))
            }
            Move::Call { country } => {
                let with = other(country)?;
                if self.ties.is(home, with, flag::BROKEN) {
                    return Err(Refusal::NotNow);
                }
                let desk = self.desk.as_mut().ok_or(Refusal::NoOffice)?;
                if desk.called.contains(&with) {
                    return Err(Refusal::Already);
                }
                desk.called.push(with);
                self.ties.change(home, with, 9);
                done(decided(
                    scene,
                    EffectKind::Country,
                    i64::from(with.0),
                    Because::Abroad(with, Topic::Diplomacy),
                    Topic::Diplomacy,
                ))
            }
            Move::Ambassador { country, favour } => {
                let with = other(country)?;
                if self.ties.is(home, with, flag::BROKEN | flag::WAR) {
                    return Err(Refusal::NotNow);
                }
                self.ties.set(home, with, flag::EMBASSY, true);
                let named = ambassador(scene, home, with, favour);
                if let (true, Some(party)) = (favour, friendliest(governments, home)) {
                    let bond = &mut governments.nations[home.index()].parliament.parties[party].bond;
                    *bond = (*bond + 40).min(1000);
                }
                let desk = self.desk.as_mut().ok_or(Refusal::NoOffice)?;
                desk.ambassadors.retain(|one| one.country != with);
                desk.ambassadors.push(named);
                done(decided(
                    scene,
                    EffectKind::Country,
                    i64::from(with.0),
                    Because::Of(Topic::Diplomacy),
                    Topic::Diplomacy,
                ))
            }
            Move::Aid { country, size } => {
                let to = other(country)?;
                if !(1..=3).contains(&size) {
                    return Err(Refusal::OutOfLimits);
                }
                done(self.help(scene, home, to, size_of_help(briefs[home.index()].product, size), None))
            }
            Move::Lend { country, size, conditions } => {
                let to = other(country)?;
                if !(1..=3).contains(&size) {
                    return Err(Refusal::OutOfLimits);
                }
                if self.loans.iter().any(|loan| loan.from == home && loan.to == to) {
                    return Err(Refusal::Already);
                }
                let amount = (size_of_help(briefs[home.index()].product, size) * 3)
                    .min(part(briefs[to.index()].product, 40_000))
                    .max(1);
                move_money(scene.economy, home, to, amount);
                let number = self.number();
                self.loans.push(Loan {
                    number,
                    from: home,
                    to,
                    amount,
                    left: amount,
                    since: today,
                    conditions,
                    late: 0,
                });
                self.ties.change(home, to, if conditions { 18 } else { 50 });
                let event = scene.write(
                    News::of(EventKind::AidSent, home)
                        .because(Because::Abroad(to, Topic::Debt))
                        .because(Because::Of(Topic::Diplomacy))
                        .about(Topic::Diplomacy)
                        .with(EffectKind::Country, i64::from(to.0))
                        .with(EffectKind::Cents, amount)
                        .with(EffectKind::Rate, i64::from(conditions)),
                );
                self.ties.note(home, to, event);
                done(event)
            }
            Move::Ask { country, size } => {
                let from = other(country)?;
                if !(1..=3).contains(&size) {
                    return Err(Refusal::OutOfLimits);
                }
                if self.loans.iter().any(|loan| loan.from == from && loan.to == home) {
                    return Err(Refusal::Already);
                }
                let trust = self.ties.trust(home, from);
                let (own, their) = (&briefs[home.index()], &briefs[from.index()]);
                // Who trusts gives, who has money can give, and who is afraid of not being paid does not.
                if trust < 500 || their.product < own.product / 3 || scene.economy.nations[home.index()].notch > 16 {
                    return Err(Refusal::NotWanted);
                }
                let amount = (size_of_help(their.product, size) * 3).min(part(own.product, 25_000)).max(1);
                let conditions = trust < 620;
                move_money(scene.economy, from, home, amount);
                let number = self.number();
                self.loans.push(Loan {
                    number,
                    from,
                    to: home,
                    amount,
                    left: amount,
                    since: today,
                    conditions,
                    late: 0,
                });
                self.ties.change(home, from, -8);
                let event = scene.write(
                    News::of(EventKind::AidSent, from)
                        .because(Because::Abroad(home, Topic::Debt))
                        .because(Because::Abroad(home, Topic::Diplomacy))
                        .about(Topic::Diplomacy)
                        .with(EffectKind::Country, i64::from(home.0))
                        .with(EffectKind::Cents, amount)
                        .with(EffectKind::Rate, i64::from(conditions)),
                );
                self.ties.note(home, from, event);
                done(event)
            }
            Move::Sanction { country, embargo } => {
                let on = other(country)?;
                self.sanction(scene, home, on, embargo, None).map(|event| (event, Vec::new())).ok_or(Refusal::Already)
            }
            Move::Lift { country } => {
                let on = other(country)?;
                self.lift(scene, home, on).map(|event| (event, Vec::new())).ok_or(Refusal::Already)
            }
            Move::Expel { country } => {
                let on = other(country)?;
                self.expel(scene, home, on, None).map(|event| (event, Vec::new())).ok_or(Refusal::Already)
            }
            Move::Break { country } => {
                let on = other(country)?;
                if let Some(desk) = &mut self.desk {
                    desk.ambassadors.retain(|one| one.country != on);
                }
                self.cut(scene, home, on, None).map(|event| (event, Vec::new())).ok_or(Refusal::Already)
            }
            Move::Restore { country } => {
                let on = other(country)?;
                if self.arguing(home, on).is_some_and(|one| one.tension > 620) {
                    return Err(Refusal::NotWanted);
                }
                self.restore(scene, home, on).map(|event| (event, Vec::new())).ok_or(Refusal::Already)
            }
            Move::Table { country, kind } => {
                let with = other(country)?;
                let kind = world_rules().treaties.iter().find(|one| one.number == kind).ok_or(Refusal::Gone)?;
                if self.ties.is(home, with, flag::BROKEN | flag::WAR) || self.ties.trust(home, with) < 330 {
                    return Err(Refusal::NotWanted);
                }
                if self.between(home, with).any(|treaty| treaty.kind == kind.number) {
                    return Err(Refusal::Already);
                }
                let open =
                    self.desk.as_ref().map_or(0, |desk| desk.tables.iter().filter(|table| table.state == 0).count());
                if open >= 4
                    || self
                        .desk
                        .as_ref()
                        .is_some_and(|desk| desk.tables.iter().any(|table| table.state == 0 && table.with == with))
                {
                    return Err(Refusal::Already);
                }
                let number = self.number();
                let event = decided(
                    scene,
                    EffectKind::Country,
                    i64::from(with.0),
                    Because::Of(Topic::Diplomacy),
                    Topic::Diplomacy,
                );
                let table = self.set_table(scene, briefs, number, kind.number, &kind.id, [home, with], event);
                self.desk.as_mut().ok_or(Refusal::NoOffice)?.tables.push(table);
                done(event)
            }
            Move::Clause { table, clause, giver, on } => {
                let table = self.table_mut(table)?;
                let line = table
                    .clauses
                    .iter_mut()
                    .find(|((number, side), _)| *number == clause && *side == giver)
                    .ok_or(Refusal::Gone)?;
                line.1 = on;
                let event = table.event;
                done(event)
            }
            Move::Offer { table } => {
                let found = self.table_mut(table)?.clone();
                let on: Vec<(u8, u8)> = found.clauses.iter().filter(|(_, on)| *on).map(|(clause, _)| *clause).collect();
                if on.len() < 2 {
                    return Err(Refusal::OutOfLimits);
                }
                let (chance, _) = self.chance_of(briefs, home, &found);
                let mut random = scene.random(stream::DIPLOMACY, found.number << 3 | u32::from(found.round) | 1 << 30);
                let yes = i64::from(random.below(100)) < chance;
                if yes {
                    let event = self.sign(scene, found.kind, [home, found.with], on, Some(found.event));
                    let table = self.table_mut(table)?;
                    (table.state, table.event) = (1, event);
                    return done(event);
                }
                let event = decided(
                    scene,
                    EffectKind::Country,
                    i64::from(found.with.0),
                    Because::Event(found.event),
                    Topic::Diplomacy,
                );
                let table = self.table_mut(table)?;
                table.round += 1;
                table.patience -= 24 + (60 - chance).max(0) / 3;
                table.event = event;
                if table.round > 3 || table.patience <= 0 {
                    table.state = 2;
                }
                done(event)
            }
            Move::More { table } => {
                let found = self.table_mut(table)?.clone();
                // They offer the thing that costs them least, if they still have patience.
                let next = found
                    .clauses
                    .iter()
                    .filter(|((clause, giver), on)| *giver == 1 && !on && !found.lines[0].contains(clause))
                    .filter_map(|((clause, _), _)| world_rules().clause(*clause))
                    .max_by_key(|clause| {
                        (
                            self.worth(clause, &briefs[found.with.index()], &briefs[home.index()]).0,
                            std::cmp::Reverse(clause.number),
                        )
                    })
                    .map(|clause| clause.number);
                let willing = found.patience > 35 && self.ties.trust(home, found.with) > 420;
                let event = decided(
                    scene,
                    EffectKind::Country,
                    i64::from(found.with.0),
                    Because::Event(found.event),
                    Topic::Diplomacy,
                );
                let table = self.table_mut(table)?;
                table.patience -= 14;
                table.event = event;
                match next.filter(|_| willing) {
                    Some(number) => {
                        for line in
                            table.clauses.iter_mut().filter(|((clause, giver), _)| *clause == number && *giver == 1)
                        {
                            line.1 = true;
                        }
                    }
                    None => table.patience -= 10,
                }
                if table.patience <= 0 {
                    table.state = 2;
                }
                done(event)
            }
            Move::Leave { table } => {
                let table = self.table_mut(table)?;
                table.state = 2;
                let (with, event) = (table.with, table.event);
                self.ties.change(home, with, -10);
                done(event)
            }
            Move::Denounce { treaty } => {
                let at = self
                    .treaties
                    .iter()
                    .position(|one| one.number == treaty && one.holds() && one.has(home))
                    .ok_or(Refusal::Gone)?;
                if let Some(desk) = &mut self.desk {
                    desk.word = (desk.word - 14).max(0);
                }
                done(self.end_treaty(scene, at, home))
            }
            Move::Motion { bloc, kind, about } => {
                let about = about.map(other).transpose()?;
                let conflict = about
                    .and_then(|id| self.conflicts.iter().find(|one| one.is_open() && one.place == id))
                    .map(|one| one.number);
                let known = world_rules().motion(kind).ok_or(Refusal::Gone)?;
                let needs = matches!(
                    known.id.as_str(),
                    "statement" | "mission" | "sanctions" | "aid" | "loan" | "project" | "case"
                );
                if needs
                    && (about.is_none() || (matches!(known.id.as_str(), "statement" | "mission") && conflict.is_none()))
                {
                    return Err(Refusal::OutOfLimits);
                }
                let cause = scene.memory.of(Some(about.unwrap_or(home)), Topic::Diplomacy);
                self.propose(scene, bloc, kind, home, about, conflict, cause).ok_or(Refusal::Already)?;
                done(decided(scene, EffectKind::Motion, i64::from(kind), Because::Event(cause), Topic::Diplomacy))
            }
            Move::Campaign { motion, country } => {
                let who = other(country)?;
                let trust = self.ties.trust(home, who);
                let gain = ((trust - 330) / 9).clamp(2, 40) as i16;
                let motion = self
                    .motions
                    .iter_mut()
                    .find(|one| one.number == motion && one.passed.is_none())
                    .ok_or(Refusal::Gone)?;
                if motion.pushed.iter().any(|(id, _)| *id == who) {
                    return Err(Refusal::Already);
                }
                // It pulls to where the player is.
                let sign = if motion.said_by(home) == 3 { -1 } else { 1 };
                motion.pushed.push((who, gain * sign));
                let (number, cause) = (motion.kind, motion.event);
                done(decided(scene, EffectKind::Motion, i64::from(number), Because::Event(cause), Topic::Diplomacy))
            }
            Move::Soften { motion } => {
                let motion = self
                    .motions
                    .iter_mut()
                    .find(|one| one.number == motion && one.passed.is_none() && one.by == home)
                    .ok_or(Refusal::Gone)?;
                if motion.softer >= 3 {
                    return Err(Refusal::OutOfLimits);
                }
                motion.softer += 1;
                let (number, cause) = (motion.kind, motion.event);
                done(decided(scene, EffectKind::Motion, i64::from(number), Because::Event(cause), Topic::Diplomacy))
            }
            Move::Ballot { motion, vote } => {
                if !(1..=3).contains(&vote) {
                    return Err(Refusal::OutOfLimits);
                }
                let motion = self
                    .motions
                    .iter_mut()
                    .find(|one| one.number == motion && one.passed.is_none())
                    .ok_or(Refusal::Gone)?;
                motion.said.retain(|(id, _)| *id != home);
                motion.said.push((home, vote));
                let (number, by, cause) = (motion.kind, motion.by, motion.event);
                self.ties.change(home, by, [0, 6, 0, -8][usize::from(vote)]);
                done(decided(scene, EffectKind::Motion, i64::from(number), Because::Event(cause), Topic::Diplomacy))
            }
            Move::Enter { bloc } => {
                let rule = world_rules().organization(bloc).ok_or(Refusal::Gone)?;
                let members = self.bloc(bloc).ok_or(Refusal::Gone)?.members.clone();
                let close: i64 =
                    members.iter().map(|&id| self.ties.trust(home, id)).sum::<i64>() / members.len().max(1) as i64;
                let same = members
                    .iter()
                    .any(|id| scene.geography.country(*id).continent == scene.geography.country(home).continent);
                if close < 500 || (!same && rule.id != "brics") {
                    return Err(Refusal::NotWanted);
                }
                self.move_member(scene, bloc, home, true).map(|event| (event, Vec::new())).ok_or(Refusal::Already)
            }
            Move::Exit { bloc } => {
                self.move_member(scene, bloc, home, false).map(|event| (event, Vec::new())).ok_or(Refusal::Already)
            }
            Move::Reply { request, yes } => {
                let desk = self.desk.as_mut().ok_or(Refusal::NoOffice)?;
                let at = desk.requests.iter().position(|one| one.number == request).ok_or(Refusal::Gone)?;
                let one = desk.requests.remove(at);
                if !yes {
                    self.ties.change(home, one.from, -18);
                    return done(decided(
                        scene,
                        EffectKind::Country,
                        i64::from(one.from.0),
                        Because::Abroad(one.from, Topic::Diplomacy),
                        Topic::Diplomacy,
                    ));
                }
                match one.kind {
                    0 => done(self.help(scene, home, one.from, one.what, None)),
                    1 => self.carry(
                        scene,
                        governments,
                        briefs,
                        home,
                        &Move::Troops { mission: one.what as u32, people: 800 },
                    ),
                    3 => self.carry(
                        scene,
                        governments,
                        briefs,
                        home,
                        &Move::Recognize { region: one.what as u32, yes: true },
                    ),
                    _ => Err(Refusal::Gone),
                }
            }
            Move::Equipment { share } => {
                if !(50..=500).contains(&share) {
                    return Err(Refusal::OutOfLimits);
                }
                self.postures[home.index()].forces.equipment = share;
                // Less for wages is not liked in the barracks.
                self.move_loyalty((250 - share) / 60);
                done(decided(scene, EffectKind::Share, share * 1000, Because::Of(Topic::Budget), Topic::War))
            }
            Move::Service { level } => {
                let forces = &mut self.postures[home.index()].forces;
                if level > 2 {
                    return Err(Refusal::OutOfLimits);
                }
                if forces.service == level {
                    return Err(Refusal::Already);
                }
                let more = i64::from(level) - i64::from(forces.service);
                forces.service = level;
                let said = &mut governments.nations[home.index()].said;
                *said = said.map(|said| (said - more * 9).clamp(-150, 150));
                self.move_loyalty(more * 6);
                done(decided(scene, EffectKind::Choice, i64::from(level), Because::Of(Topic::War), Topic::War))
            }
            Move::Program { kind } => {
                let rules = world_rules();
                let kind = rules.programs.iter().find(|one| one.number == kind).ok_or(Refusal::Gone)?;
                let forces = &mut self.postures[home.index()].forces;
                if forces.programs.iter().any(|one| one.kind == kind.number)
                    || forces.programs.len() >= crate::state::PROGRAMS_AT_ONCE
                {
                    return Err(Refusal::Already);
                }
                if forces.free(rules) < kind.cost * 10 {
                    return Err(Refusal::NoMoney);
                }
                forces.programs.push(Program { kind: kind.number, since: today, done: 0, late: 0 });
                self.move_loyalty(4);
                done(decided(scene, EffectKind::Notch, i64::from(kind.number), Because::Of(Topic::War), Topic::War))
            }
            Move::Cancel { kind } => {
                let forces = &mut self.postures[home.index()].forces;
                let before = forces.programs.len();
                forces.programs.retain(|one| one.kind != kind);
                if forces.programs.len() == before {
                    return Err(Refusal::Gone);
                }
                self.move_loyalty(-7);
                done(decided(scene, EffectKind::Notch, i64::from(kind), Because::Of(Topic::Budget), Topic::War))
            }
            Move::Mobilize { people } => {
                if !(1_000..=3_000_000).contains(&people) || self.postures[home.index()].forces.reserve < 1_000 {
                    return Err(Refusal::OutOfLimits);
                }
                let event = self.mobilize(scene, home, people);
                let nation = &mut scene.economy.nations[home.index()];
                nation.confidence = (nation.confidence - 15_000).max(620_000);
                done(event)
            }
            Move::Dispute { dispute, how } => self.handle(scene, governments, briefs, home, dispute, how),
            Move::Mediate { dispute } => {
                let one = self
                    .disputes
                    .iter()
                    .position(|one| one.number == dispute && one.ended.is_none() && !one.sides.contains(&home))
                    .ok_or(Refusal::Gone)?;
                let [a, b] = self.disputes[one].sides;
                if self.ties.trust(home, a) < 470 || self.ties.trust(home, b) < 470 {
                    return Err(Refusal::NotWanted);
                }
                if self.disputes[one].mediator == Some(home) {
                    return Err(Refusal::Already);
                }
                self.disputes[one].mediator = Some(home);
                let number = self.disputes[one].number;
                for conflict in self.conflicts.iter_mut().filter(|one| one.dispute == number && one.is_open()) {
                    conflict.mediator = Some(home);
                    conflict.talks += 60;
                }
                self.ties.change(home, a, 14);
                self.ties.change(home, b, 14);
                let cause = self.disputes[one].chain.last().copied().unwrap_or(EventId(0));
                let event = decided(
                    scene,
                    EffectKind::Dispute,
                    i64::from(self.disputes[one].kind),
                    Because::Event(cause),
                    Topic::Diplomacy,
                );
                self.disputes[one].link(event);
                done(event)
            }
            Move::Order { conflict, region, order } => {
                let one = self
                    .conflicts
                    .iter_mut()
                    .find(|one| one.number == conflict && one.is_open())
                    .ok_or(Refusal::Gone)?;
                let side = (0..2).find(|&at| one.sides[at] == Some(home)).ok_or(Refusal::NotYourPower)?;
                if usize::from(order) >= world_rules().orders.len() {
                    return Err(Refusal::OutOfLimits);
                }
                let cause = one.event;
                let front = one.fronts.iter_mut().find(|front| front.region == region).ok_or(Refusal::Gone)?;
                front.orders[side] = order;
                one.support[side] =
                    (one.support[side] + world_rules().orders[usize::from(order)].support * 3).clamp(0, 1000);
                done(decided(scene, EffectKind::Choice, i64::from(order), Because::Event(cause), Topic::War))
            }
            Move::Truce { conflict } => {
                let at = self
                    .conflicts
                    .iter()
                    .position(|one| {
                        one.number == conflict && one.phase == phase::ACTIVE && one.sides.contains(&Some(home))
                    })
                    .ok_or(Refusal::Gone)?;
                let chance = self.truce_chance(at);
                let mut random = scene.random(stream::CONFLICTS, conflict | 1 << 27);
                let cause = self.conflicts[at].event;
                if i64::from(random.below(100)) < chance {
                    return done(self.truce(scene, at, None));
                }
                self.conflicts[at].talks = (self.conflicts[at].talks + 60).min(1000);
                done(decided(
                    scene,
                    EffectKind::Conflict,
                    i64::from(self.conflicts[at].kind),
                    Because::Event(cause),
                    Topic::War,
                ))
            }
            Move::Peace { conflict, terms } => {
                let at = self
                    .conflicts
                    .iter()
                    .position(|one| one.number == conflict && one.is_open() && one.sides.contains(&Some(home)))
                    .ok_or(Refusal::Gone)?;
                if terms > 2 {
                    return Err(Refusal::OutOfLimits);
                }
                let chance = self.peace_chance(at, home, terms);
                let mut random = scene.random(stream::CONFLICTS, conflict | 1 << 28);
                if i64::from(random.below(100)) >= chance {
                    self.conflicts[at].talks = (self.conflicts[at].talks + 40).min(1000);
                    let cause = self.conflicts[at].event;
                    return done(decided(
                        scene,
                        EffectKind::Conflict,
                        i64::from(self.conflicts[at].kind),
                        Because::Event(cause),
                        Topic::War,
                    ));
                }
                let side = usize::from(self.conflicts[at].sides[1] == Some(home));
                let how = match terms {
                    2 if side == 0 => outcome::FIRST_WON,
                    2 => outcome::SECOND_WON,
                    _ => outcome::PEACE,
                };
                if terms == 0 {
                    for front in &mut self.conflicts[at].fronts {
                        front.held = front.held_first;
                    }
                }
                let duties = self.end_conflict(scene, governments, briefs, at, how);
                let event = scene.memory.of(Some(self.conflicts[at].place), Topic::War);
                Ok((event, duties))
            }
            Move::War { dispute } => {
                let at = self
                    .disputes
                    .iter()
                    .position(|one| one.number == dispute && one.ended.is_none() && one.sides.contains(&home))
                    .ok_or(Refusal::Gone)?;
                if self.disputes[at].is_inside() || self.disputes[at].tension < FIGHTS - 200 {
                    return Err(Refusal::NotNow);
                }
                let enemy = self.disputes[at].sides.into_iter().find(|&id| id != home).ok_or(Refusal::Gone)?;
                let what = self.reach(briefs, home, enemy);
                let open = self.disputes[at]
                    .conflict
                    .and_then(|number| self.conflicts.iter().position(|one| one.number == number && one.is_open()));
                if let Some(open) = open {
                    if what != kind::WAR || self.conflicts[open].kind == kind::WAR {
                        return Err(Refusal::Already);
                    }
                    return done(self.grow(scene, briefs, open));
                }
                self.begin_conflict(scene, briefs, at, what, [Some(home), Some(enemy)]);
                governments.nations[home.index()].trust -= 20;
                done(scene.memory.of(Some(home), Topic::War))
            }
            Move::Troops { mission, people } => {
                let one = self
                    .missions
                    .iter_mut()
                    .find(|one| one.number == mission && one.ended.is_none())
                    .ok_or(Refusal::Gone)?;
                let forces = &self.postures[home.index()].forces;
                if !(0..=5_000).contains(&people) || people > forces.all() / 20 {
                    return Err(Refusal::OutOfLimits);
                }
                if one.troops.iter().any(|(id, _)| *id == home) {
                    return Err(Refusal::Already);
                }
                // Doctors are few, cost less and nobody shoots at them on purpose.
                let sent = if people == 0 { 120 } else { people };
                one.troops.push((home, sent));
                one.hold = (one.hold + sent / 25).min(620);
                one.monthly += sent * 400_000;
                let (place, cause) = (one.place, one.event);
                self.ties.change(home, place, 60);
                done(decided(scene, EffectKind::People, sent, Because::Event(cause), Topic::War))
            }
            Move::Recognize { region, yes } => {
                let control = self.controls.iter_mut().find(|one| one.region == region).ok_or(Refusal::Gone)?;
                let from = scene.geography.regions[region as usize].country;
                let known = control.accepted.binary_search(&home);
                match (known, yes) {
                    (Err(place), true) => control.accepted.insert(place, home),
                    (Ok(place), false) => {
                        control.accepted.remove(place);
                    }
                    _ => return Err(Refusal::Already),
                }
                let (by, cause) = (control.by, control.event);
                self.ties.change(home, from, if yes { -130 } else { 70 });
                if let Some(by) = by {
                    self.ties.change(home, by, if yes { 90 } else { -90 });
                }
                done(decided(scene, EffectKind::Region, i64::from(region), Because::Event(cause), Topic::Diplomacy))
            }
            Move::Energy { which, value } => {
                let which = usize::from(which);
                if which > 2 || !(0..=1000).contains(&value) {
                    return Err(Refusal::OutOfLimits);
                }
                let before = self.postures[home.index()].energy.choices[which];
                if before == value {
                    return Err(Refusal::Already);
                }
                self.postures[home.index()].energy.choices[which] = value;
                self.price_choice(scene, governments, home, which, value - before);
                done(decided(scene, EffectKind::Choice, which as i64, Because::Of(Topic::Energy), Topic::Energy))
            }
            Move::Plant { source, power } => {
                let at = usize::from(source);
                let energy = &self.postures[home.index()].energy;
                if at >= SOURCES
                    || !(1..=(energy.all() / 8).max(1)).contains(&power)
                    || (at == HYDRO && energy.power[HYDRO] == 0)
                {
                    return Err(Refusal::OutOfLimits);
                }
                if energy.plants.len() >= 6 {
                    return Err(Refusal::Already);
                }
                let turn = scene.random(stream::ENERGY, self.next | 1 << 27).next_u32() >> 4;
                self.build_plant(scene, home, at, power, turn);
                done(decided(scene, EffectKind::Source, i64::from(source), Because::Of(Topic::Energy), Topic::Energy))
            }
            Move::Door { which, value } => {
                let at = usize::from(which);
                if at > 3 || value > 100 {
                    return Err(Refusal::OutOfLimits);
                }
                let before = self.postures[home.index()].doors[at];
                if before == value {
                    return Err(Refusal::Already);
                }
                self.postures[home.index()].doors[at] = value;
                // Some like it and some do not: more open is liked in the cities and by who studied, less open by who lives from the land.
                let change = (i64::from(value) - i64::from(before)) / 8;
                let said = &mut governments.nations[home.index()].said;
                for (crowd, said) in said.iter_mut().enumerate() {
                    let likes = [1, -1, 1, -1, 1, 0][crowd % 6];
                    *said = (*said + change * likes).clamp(-150, 150);
                }
                done(decided(scene, EffectKind::Choice, i64::from(which), Because::Of(Topic::War), Topic::Diplomacy))
            }
        }
    }

    fn table_mut(&mut self, number: u32) -> Result<&mut Table, Refusal> {
        self.desk
            .as_mut()
            .and_then(|desk| desk.tables.iter_mut().find(|table| table.number == number && table.state == 0))
            .ok_or(Refusal::Gone)
    }

    /// What each side could give and what it will never give.
    #[expect(clippy::too_many_arguments, reason = "each one is a part of the table")]
    fn set_table(
        &self,
        scene: &Scene<'_>,
        briefs: &[Brief],
        number: u32,
        kind: u8,
        id: &str,
        sides: [CountryId; 2],
        event: EventId,
    ) -> Table {
        let rules = world_rules();
        let mut clauses = Vec::new();
        let mut lines = [Vec::new(), Vec::new()];
        for giver in 0..2 {
            let mut own: Vec<(i64, i64, u8)> = rules
                .clauses
                .iter()
                .filter(|clause| clause.kinds.iter().any(|one| one == id))
                .map(|clause| {
                    let (gives, gets) =
                        self.worth(clause, &briefs[sides[giver].index()], &briefs[sides[1 - giver].index()]);
                    (gives, gets, clause.number)
                })
                .collect();
            // The most expensive one is a red line, for each side.
            own.sort_unstable_by_key(|&(gives, _, number)| (gives, number));
            lines[1 - giver].extend(own.iter().take(1).map(|&(.., number)| number));
            own.sort_unstable_by_key(|&(gives, gets, number)| (std::cmp::Reverse(gives + gets), number));
            for (at, (.., number)) in own.into_iter().take(5).enumerate() {
                let red = lines[1 - giver].contains(&number);
                clauses.push(((number, giver as u8), at < 2 && !red));
            }
        }
        let patience = 45 + briefs[sides[1].index()].nature[3] / 3 + (self.ties.trust(sides[0], sides[1]) - 400) / 15;
        Table {
            number,
            kind,
            with: sides[1],
            clauses,
            lines,
            round: 1,
            patience: patience.clamp(20, 100),
            since: scene.day,
            state: 0,
            event,
        }
    }

    fn move_loyalty(&mut self, points: i64) {
        if let Some(desk) = &mut self.desk {
            for (_, loyal) in &mut desk.commanders {
                *loyal = (*loyal + points).clamp(5, 98);
            }
        }
    }

    /// The chance of who fights with the player accepting to stop for some months.
    pub fn truce_chance(&self, at: usize) -> i64 {
        let one = &self.conflicts[at];
        let tired = (1000 - one.support[0].min(one.support[1])) / 16;
        let help = i64::from(one.mediator.is_some()) * 14 + i64::from(one.mission.is_some()) * 8;
        (12 + tired + one.talks / 25 + help).clamp(4, 92)
    }

    /// The chance of the other side signing a peace with these terms.
    pub fn peace_chance(&self, at: usize, home: CountryId, terms: u8) -> i64 {
        let one = &self.conflicts[at];
        let side = usize::from(one.sides[1] == Some(home));
        let held = one.fronts.iter().map(|front| front.held).sum::<i64>() / one.fronts.len().max(1) as i64;
        let ours = if side == 0 { held } else { 1000 - held };
        let theirs = 1000 - one.support[1 - side];
        let truce = i64::from(one.phase == phase::TRUCE) * 18;
        let base = theirs / 14 + one.talks / 28 + truce + i64::from(one.mediator.is_some()) * 10;
        (match terms {
            0 => base + 16 + if side == 0 { 12 } else { (ours - 500) / 25 },
            1 => base + 4 + (ours - 500).abs() / -40,
            _ => base - 30 + (ours - 500) / 12,
        })
        .clamp(1, 95)
    }

    fn handle(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        briefs: &[Brief],
        home: CountryId,
        number: u32,
        how: u8,
    ) -> Done {
        let at = self
            .disputes
            .iter()
            .position(|one| one.number == number && one.ended.is_none() && one.sides.contains(&home))
            .ok_or(Refusal::Gone)?;
        let dispute = self.disputes[at].clone();
        let enemy = dispute.sides.into_iter().find(|&id| id != home);
        let mut random = scene.random(stream::DISPUTES, number | 1 << 24);
        let cause = dispute.chain.last().copied().unwrap_or(EventId(0));
        let mut news = News::of(EventKind::PlayerDecided, home)
            .because(Because::Event(cause))
            .with(EffectKind::Dispute, i64::from(dispute.kind));
        news.people = scene.head(home).into_iter().collect();
        let change = match (how, enemy) {
            (0, Some(_)) => -(self.friends_in_un(briefs, home) * 2).min(150),
            (1, enemy) => {
                let chance = self.share_chance(&dispute, home);
                if i64::from(random.below(100)) < chance {
                    if let Some(enemy) = enemy {
                        self.ties.change(home, enemy, 40);
                    } else {
                        // Inside a country, sharing is money and power for who asks.
                        let nation = &mut scene.economy.nations[home.index()];
                        nation.areas[Area::Assistance.index()] += part(nation.year(), 1_200);
                        self.postures[home.index()].strain = (self.postures[home.index()].strain - 70).max(0);
                    }
                    -240
                } else {
                    -20
                }
            }
            (2, Some(enemy)) => {
                let Some(mediator) = dispute.mediator.or_else(|| self.find_mediator(briefs, home, enemy)) else {
                    return Err(Refusal::NotWanted);
                };
                self.disputes[at].mediator = Some(mediator);
                -60
            }
            (3, enemy) => {
                if let Some(enemy) = enemy {
                    self.ties.change(home, enemy, -45);
                }
                governments.nations[home.index()].trust += 6;
                90
            }
            _ => return Err(Refusal::NotNow),
        };
        self.disputes[at].tension = (dispute.tension + change).clamp(0, 1000);
        news.about = vec![Topic::Diplomacy];
        let event = scene.write(news);
        self.disputes[at].link(event);
        Ok((event, Vec::new()))
    }

    /// What a country can do to another one by force. Without a border near, only the strongest can put an army there: the others close ports and routes.
    pub fn reach(&self, briefs: &[Brief], by: CountryId, on: CountryId) -> u8 {
        let near = self.ties.near[crate::ties::pair(by, on)] > 0;
        if near || briefs[by.index()].power > 330 { kind::WAR } else { kind::BLOCKADE }
    }

    /// How many countries would stand with somebody in the largest organization.
    pub fn friends_in_un(&self, briefs: &[Brief], home: CountryId) -> i64 {
        self.bloc_called("un").map_or(0, |bloc| {
            bloc.members
                .iter()
                .filter(|&&id| id != home && briefs[id.index()].lived && self.ties.trust(home, id) > 500)
                .count() as i64
        })
    }

    pub fn share_chance(&self, dispute: &crate::state::Dispute, home: CountryId) -> i64 {
        let enemy = dispute.sides.into_iter().find(|&id| id != home);
        let trust = enemy.map_or(520, |enemy| self.ties.trust(home, enemy));
        (70 - dispute.tension / 16 + (trust - 380) / 12 + i64::from(dispute.mediator.is_some()) * 10).clamp(4, 92)
    }

    /// What a choice about energy costs, and what it does to prices.
    fn price_choice(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        home: CountryId,
        which: usize,
        change: i64,
    ) {
        let nation = &mut scene.economy.nations[home.index()];
        let year = nation.year();
        let said = &mut governments.nations[home.index()].said;
        match which {
            // Cheap fuel is paid by everybody. Expensive fuel is felt by everybody.
            0 => {
                nation.areas[Area::Assistance.index()] =
                    (nation.areas[Area::Assistance.index()] - part(year, change * 9)).max(year / 5_000);
                nation.pace = (nation.pace + change * 22).max(-60_000);
                *said = said.map(|said| (said - change / 28).clamp(-150, 150));
            }
            1 => {
                nation.areas[Area::Infrastructure.index()] =
                    (nation.areas[Area::Infrastructure.index()] + part(year, change * 3)).max(year / 5_000)
            }
            _ => {
                nation.taxes[sp_economy::Tax::Other.index()] =
                    (nation.taxes[sp_economy::Tax::Other.index()] + change * 5).clamp(0, 400_000);
                nation.pace = (nation.pace + change * 7).max(-60_000);
                *said = said.map(|said| (said - change / 90).clamp(-150, 150));
            }
        }
    }

    /// Three plants a government could begin now: what the country lacks, what is close to what it has and what is clean.
    pub fn projects(&self, scene: &sp_government::View<'_>, home: CountryId) -> Vec<Plant> {
        let energy = &self.postures[home.index()].energy;
        let rules = world_rules();
        let power = (energy.need / 22).max(1);
        let mut random =
            Random::new(scene.seed, stream::ENERGY, home.0 | 1 << 26, Date::from_days(scene.day.days() / 90 * 90));
        let mut found: Vec<usize> = Vec::new();
        for nature in [90, 50, 10] {
            for _ in 0..6 {
                let source = energy.wish(rules, nature, energy.power[HYDRO] > 0, random.next_u32());
                if !found.contains(&source) {
                    found.push(source);
                    break;
                }
            }
        }
        found
            .into_iter()
            .map(|source| Plant {
                number: 0,
                source: source as u8,
                region: crate::energy::place_for(scene.geography, home, source, random.next_u32() >> 4).0,
                power,
                left: rules.sources[source].months as u16,
                since: scene.day,
            })
            .collect()
    }

    /// Dollars of a plant.
    pub fn price_of(plant: &Plant) -> i64 {
        Energy::price_of(world_rules(), usize::from(plant.source), plant.power)
    }
}

/// Somebody of the forces.
fn commander(scene: &mut Scene<'_>, home: CountryId, at: u32) -> (sp_core::PersonId, i64) {
    let mut random = scene.random(stream::FORCES, home.0 << 2 | at | 1 << 29);
    let origin = scene.memory.of(Some(home), Topic::Government);
    let person = scene.people.invent(scene.geography, home, (54, 66), scene.day, origin, &mut random);
    let loyal = i64::from(scene.traits(person).nature[5]);
    (person, (loyal + 12).clamp(20, 95))
}

fn ambassador(scene: &mut Scene<'_>, home: CountryId, country: CountryId, favour: bool) -> Ambassador {
    let mut random = scene.random(stream::DIPLOMACY, country.0 << 1 | u32::from(favour) | 1 << 29);
    let origin = scene.memory.of(Some(home), Topic::Diplomacy);
    let person = scene.people.invent(scene.geography, home, (42, 68), scene.day, origin, &mut random);
    let skill = i64::from(scene.traits(person).skills[1]);
    Ambassador {
        country,
        person,
        since: scene.day,
        grip: if favour { skill / 2 + 8 } else { skill * 7 / 10 + 20 }.clamp(5, 95),
        favour,
    }
}

/// The party outside the government that is the closest to it.
fn friendliest(governments: &Governments, home: CountryId) -> Option<usize> {
    let parties = &governments.nations[home.index()].parliament.parties;
    (0..parties.len()).filter(|&at| parties[at].bond < 950).max_by_key(|&at| (parties[at].bond, std::cmp::Reverse(at)))
}

/// What a month of a conflict costs to a country, in cents.
pub fn cost_of(affairs: &Affairs, id: CountryId) -> i64 {
    affairs
        .conflicts_of(id)
        .filter_map(|one| (0..2).find(|&at| one.sides[at] == Some(id)).map(|at| one.monthly[at]))
        .sum()
}

/// How far a dispute is from a fight, in words of the screens: 0 quiet, 1 tense, 2 close and 3 fighting.
pub fn risk_of(affairs: &Affairs, dispute: &crate::state::Dispute) -> u8 {
    let fights =
        dispute.conflict.and_then(|number| affairs.conflict(number)).is_some_and(crate::state::Conflict::is_open);
    match dispute.tension {
        _ if fights => 3,
        600.. => 2,
        380.. => 1,
        _ => 0,
    }
}

/// How the dollars of a country compare with the ones of the world, in millionths.
pub fn world_share(briefs: &[Brief], id: CountryId) -> i64 {
    let all: i64 = briefs.iter().map(|brief| brief.product / 1000).sum();
    conflicts::share_of(briefs[id.index()].product / 1000, all.max(1)).min(ONE)
}

/// Dollars from money of the country.
pub fn in_dollars(amount: i64, worth: i64) -> i64 {
    scale(amount, ONE, worth.max(1))
}
