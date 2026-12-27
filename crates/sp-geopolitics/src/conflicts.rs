//! How a disagreement becomes a dispute, a dispute a conflict, and a conflict a peace (DEF-02 to DEF-06, GEO-07).
//!
//! No conflict comes from a draw. Tension is what two countries, or a country and a part of it, have been accumulating, and each step of the way is an
//! event with its causes. Nobody commands units: a side gives one order for each region, and people pay for it.

use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, EventId, EventKind, News, ONE, Random, RegionId, Topic, part, toward};
use sp_economy::Area;
use sp_government::{Governments, Scene};
use sp_society::Service;

use crate::brief::Brief;
use crate::diplomacy;
use crate::rules::world_rules;
use crate::state::{Affairs, Change, Conflict, Control, Dispute, Front, outcome, phase, regime};
use crate::ties::{flag, pair};

/// Numbers of the kinds of conflict, in the order of the rules.
pub mod kind {
    pub const WAR: u8 = 1;
    pub const CIVIL_WAR: u8 = 2;
    pub const SEPARATISM: u8 = 3;
    pub const BORDER_CLASH: u8 = 4;
    pub const COUP: u8 = 5;
    pub const INSURGENCY: u8 = 6;
    pub const TERRORISM: u8 = 7;
    pub const BLOCKADE: u8 = 8;
    pub const RESOURCE_WAR: u8 = 9;
    pub const TRADE_WAR: u8 = 10;
    pub const PROXY: u8 = 11;
}

/// Kinds of dispute inside a country, after the seven between countries.
pub const POWER: u8 = 8;
pub const AUTONOMY: u8 = 9;
pub const GROUPS: u8 = 10;

/// Orders, by their position in the rules.
pub const HOLD: u8 = 0;
pub const ADVANCE: u8 = 1;
pub const SUPPLY: u8 = 2;
pub const RETREAT: u8 = 3;

/// Tension where countries act, where they break, and where they fight.
const ACTS: i64 = 520;
const BREAKS: i64 = 690;
pub const FIGHTS: i64 = 800;
const SETTLED: i64 = 240;
/// Strain where a part of a country gets up.
const CRACKS: i64 = 400;

/// What the rest of the world has to do because of what happened here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    /// Who governs has to leave.
    Fall(CountryId, EventId),
}

/// How hard each kind of conflict is: people of each side at work, in thousandths of the forces, dead among them each month, dead among everybody else
/// where it happens, both in millionths, and part of the production that is lost there each month, in millionths.
fn hardness(kind: u8) -> (i64, i64, i64, i64) {
    match kind {
        kind::WAR => (300, 9_000, 130, 1_900),
        kind::CIVIL_WAR => (320, 7_500, 160, 1_700),
        kind::RESOURCE_WAR => (70, 4_000, 12, 500),
        kind::BORDER_CLASH => (45, 3_200, 12, 260),
        kind::SEPARATISM => (150, 3_600, 32, 500),
        kind::PROXY => (260, 6_000, 95, 1_100),
        kind::INSURGENCY => (170, 2_600, 26, 320),
        kind::TERRORISM => (30, 700, 7, 60),
        kind::COUP => (40, 300, 1, 40),
        _ => (12, 90, 0, 0),
    }
}

/// Whether people fight in regions, and not only in ports and laws.
pub fn has_fronts(kind: u8) -> bool {
    !matches!(kind, kind::TRADE_WAR | kind::BLOCKADE | kind::COUP)
}

impl Affairs {
    /// Opens a disagreement that was already there, with what made it.
    pub fn open_dispute(
        &mut self,
        scene: &mut Scene<'_>,
        kind: u8,
        sides: [CountryId; 2],
        region: Option<u32>,
        tension: i64,
        because: &[Because],
    ) -> u32 {
        let mut news = News::of(EventKind::DisputeBegan, sides[0])
            .about(Topic::Diplomacy)
            .with(EffectKind::Dispute, i64::from(kind))
            .with(EffectKind::Country, i64::from(sides[1].0));
        if let Some(region) = region {
            news = news.with(EffectKind::Region, i64::from(region));
        }
        news.because = because.to_vec();
        let event = scene.write(news);
        scene.memory.note(Some(sides[1]), Topic::Diplomacy, event);
        let causes = scene.log.since(event).first().map(|event| event.causes.clone()).unwrap_or_default();
        let number = self.number();
        let mut dispute = Dispute {
            number,
            kind,
            sides,
            region,
            tension,
            since: scene.day,
            chain: Vec::new(),
            hot: 0,
            mediator: None,
            talks: 0,
            conflict: None,
            ended: None,
        };
        for cause in causes {
            dispute.link(cause);
        }
        dispute.link(event);
        self.disputes.push(dispute);
        if sides[0] != sides[1] {
            self.ties.note(sides[0], sides[1], event);
        }
        number
    }

    /// Pairs whose tension became public this month.
    pub fn open_disputes(&mut self, scene: &mut Scene<'_>, hot: &[(CountryId, CountryId, usize)]) {
        for &(a, b, what) in hot {
            // The causes are what both lived lately in the matter that they argue about.
            let (topic, then) = match what {
                diplomacy::TRADE => (Topic::Trade, Topic::Production),
                diplomacy::RESOURCES => (Topic::Energy, Topic::Nature),
                diplomacy::WATER => (Topic::Nature, Topic::Production),
                diplomacy::PEOPLE => (Topic::War, Topic::Mood),
                diplomacy::REGIME => (Topic::Government, Topic::Mood),
                _ => (Topic::Diplomacy, Topic::Government),
            };
            let because = [Because::Of(topic), Because::Abroad(b, topic), Because::Of(then), Because::Abroad(b, then)];
            let region = matches!(what, diplomacy::BORDER | diplomacy::RESOURCES | diplomacy::WATER)
                .then(|| closest_region(scene, a, b))
                .flatten();
            let tension = i64::from(self.ties.tension[pair(a, b)]);
            self.open_dispute(scene, what as u8 + 1, [a, b], region, tension, &because);
        }
    }

    /// What presses each country from inside, and the disputes that come from it.
    pub fn strain(&mut self, scene: &mut Scene<'_>, governments: &Governments, briefs: &[Brief]) {
        for at in 0..briefs.len() {
            if !briefs[at].lived {
                continue;
            }
            let id = CountryId(at as u32);
            let climate = &scene.society.climates[at];
            let brief = &briefs[at];
            let nation = &scene.economy.nations[at];
            let violence = i64::from(climate.average.violence);
            let safety = i64::from(climate.average.offer[Service::Safety.index()]);
            let poor = (12_000 - nation.year() / nation.people.max(1) / 100).clamp(0, 12_000) / 60;
            let wanted = poor
                + (400 - climate.trust).max(0) / 2
                + (380_000 - climate.approval).max(0) / 1_400
                + (violence - 150).clamp(0, 500) / 5
                + (500 - safety).max(0) / 8
                + (nation.idle() - 90_000).clamp(0, 200_000) / 1_600
                + i64::from(brief.recession) * 70
                + i64::from(brief.drought) * 55
                + i64::from(brief.regime == regime::NO_VOTE) * 45
                + i64::from(brief.regime == regime::JUNTA) * 110
                + diplomacy::history(scene.seed, at, 9) / 6
                - brief.power.min(500) / 8;
            let strain = &mut self.postures[at].strain;
            let before = *strain;
            *strain = toward(*strain, wanted.clamp(0, 1000), 9);
            let now = *strain;
            let already = self.disputes.iter().any(|one| one.ended.is_none() && one.is_inside() && one.sides[0] == id);
            if already || !brief.whole || before >= CRACKS || now < CRACKS {
                continue;
            }
            // What hurts the most says who gets up: a region that is far from the capital, armed groups, or who wants the government.
            let regions = scene.geography.regions_of(id);
            let angry = regions
                .clone()
                .filter(|&region| {
                    scene.population.of_towns(scene.geography.municipalities_of_region(RegionId::from_index(region)))
                        > 0
                })
                .min_by_key(|&region| (governments.local.bonds[region], region));
            let far = angry.map_or(0, |region| 620 - i64::from(governments.local.bonds[region]));
            let gang = regions.clone().map(|region| i64::from(scene.society.gangs[region])).max().unwrap_or(1000);
            let scores = [
                (POWER, (420_000 - climate.approval).max(0) / 2_000 + i64::from(brief.regime != regime::VOTES) * 90),
                (AUTONOMY, if regions.len() > 3 { far / 2 + diplomacy::history(scene.seed, at, 10) / 8 } else { 0 }),
                (GROUPS, violence / 4 + (gang - 1000).max(0) / 8 + (500 - safety).max(0) / 5),
            ];
            let (kind, _) =
                scores.into_iter().max_by_key(|&(kind, score)| (score, std::cmp::Reverse(kind))).unwrap_or((POWER, 0));
            let because = match kind {
                POWER => [Because::Of(Topic::Mood), Because::Of(Topic::Government), Because::Of(Topic::Production)],
                AUTONOMY => [Because::Of(Topic::Government), Because::Of(Topic::Budget), Because::Of(Topic::Mood)],
                _ => [Because::Of(Topic::Crime), Because::Of(Topic::Jobs), Because::Of(Topic::Nature)],
            };
            let region = match kind {
                AUTONOMY => angry,
                GROUPS => regions.max_by_key(|&region| (scene.society.gangs[region], std::cmp::Reverse(region))),
                _ => None,
            };
            self.open_dispute(scene, kind, [id, id], region.map(|region| region as u32), now, &because);
        }
    }

    /// A month of every disagreement: it grows, it is negotiated, or it breaks.
    pub fn move_disputes(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        briefs: &[Brief],
    ) -> Vec<Duty> {
        let mut duties = Vec::new();
        let bits = diplomacy::memberships(self, briefs.len());
        for at in 0..self.disputes.len() {
            if self.disputes[at].ended.is_some() {
                continue;
            }
            let fighting =
                self.disputes[at].conflict.and_then(|number| self.conflict(number)).is_some_and(Conflict::is_open);
            if fighting {
                // While people die, nobody forgets.
                self.disputes[at].tension = toward(self.disputes[at].tension, 900, 12);
                continue;
            }
            let dispute = &self.disputes[at];
            let [a, b] = dispute.sides;
            let mut random = scene.random(stream::DISPUTES, dispute.number);
            let inside = dispute.is_inside();
            let wanted = if inside {
                self.postures[a.index()].strain * 17 / 10 + 60
            } else {
                let line = pair(a, b);
                let of = diplomacy::pressures(
                    scene.seed,
                    &self.ties,
                    briefs,
                    (a.0.min(b.0) as usize, a.0.max(b.0) as usize),
                    line,
                );
                let own = of[usize::from(dispute.kind) - 1];
                let calm = diplomacy::wanted_tension(
                    &of,
                    &briefs[a.index()],
                    &briefs[b.index()],
                    self.ties.trust(a, b),
                    self.between(a, b).count() as i64 * 45
                        + diplomacy::shared(world_rules(), bits[a.index()], bits[b.index()]).1 * 60,
                );
                // What was done in anger feeds it.
                let flags = self.ties.flags[line];
                let harsh = i64::from((flags & (flag::HARSH | flag::EXPELLED | flag::TARIFF)).count_ones()) * 60;
                // What was once said in public is harder to let go.
                let all = calm + own / 5 + harsh + 25;
                // Who shares an alliance or a market argues in its rooms, and does not shoot.
                let close = diplomacy::sit_close(world_rules(), bits[a.index()], bits[b.index()]);
                if close { all.min(BREAKS - 60) } else { all }
            };
            let luck = i64::from(random.below(71)) - 35;
            let talked = if dispute.mediator.is_some() { 45 } else { 0 } + dispute.talks / 25;
            let dispute = &mut self.disputes[at];
            let before = dispute.tension;
            dispute.tension = (toward(before, wanted.clamp(0, 1000), 11) + luck - talked).clamp(0, 1000);
            dispute.talks =
                if dispute.mediator.is_some() { (dispute.talks + 60).min(1000) } else { dispute.talks * 9 / 10 };
            let now = dispute.tension;
            dispute.hot = if now >= FIGHTS { dispute.hot.saturating_add(1) } else { dispute.hot.saturating_sub(1) };
            let (number, hot, last) = (dispute.number, dispute.hot, dispute.chain.last().copied());
            if now <= SETTLED || (dispute.talks >= 1000 && now < 420) {
                self.settle(scene, at);
                continue;
            }
            if hot >= 3 {
                duties.extend(self.break_out(scene, governments, briefs, number));
                continue;
            }
            if inside || now <= before {
                continue;
            }
            // Steps on the way, by who is less patient. The player takes their own.
            let (by, on) = if briefs[a.index()].nature[3] <= briefs[b.index()].nature[3] { (a, b) } else { (b, a) };
            let (by, on) = if briefs[by.index()].mine { (on, by) } else { (by, on) };
            if briefs[by.index()].mine {
                continue;
            }
            let trade = self.disputes[at].kind == 4;
            let event = if now > BREAKS && random.chance(1, 5) {
                self.cut(scene, by, on, last)
            } else if now > ACTS + 60 && random.chance(1, 4) {
                self.sanction(scene, by, on, now > BREAKS, last)
            } else if now > ACTS && random.chance(1, 4) {
                if trade {
                    self.ties.set(by, on, flag::TARIFF, true);
                }
                self.expel(scene, by, on, last)
            } else {
                None
            };
            if let Some(event) = event {
                self.disputes[at].link(event);
                self.disputes[at].tension = (now + 35).min(1000);
            } else if now > 430 && self.disputes[at].mediator.is_none() && random.chance(1, 16) {
                self.disputes[at].mediator = self.find_mediator(briefs, a, b);
            }
        }
        let old = scene.day.plus_years(-6);
        let used: Vec<u32> = self.conflicts.iter().map(|one| one.dispute).collect();
        self.disputes.retain(|one| one.ended.is_none_or(|ended| ended > old) || used.contains(&one.number));
        duties
    }

    /// Somebody both sides trust and who has something to win with peace.
    pub fn find_mediator(&self, briefs: &[Brief], a: CountryId, b: CountryId) -> Option<CountryId> {
        (0..briefs.len())
            .map(|at| CountryId(at as u32))
            .filter(|&id| {
                id != a
                    && id != b
                    && briefs[id.index()].lived
                    && !briefs[id.index()].mine
                    && briefs[id.index()].beliefs[3] > 50
            })
            .map(|id| (self.ties.trust(id, a).min(self.ties.trust(id, b)) + briefs[id.index()].power / 5, id))
            .filter(|&(trust, _)| trust > 470)
            .max_by_key(|&(trust, id)| (trust, std::cmp::Reverse(id.0)))
            .map(|(_, id)| id)
    }

    pub fn settle(&mut self, scene: &mut Scene<'_>, at: usize) -> EventId {
        let dispute = &mut self.disputes[at];
        dispute.ended = Some(scene.day);
        let [a, b] = dispute.sides;
        let (kind, last, talks) = (dispute.kind, dispute.chain.last().copied(), dispute.talks);
        let event = scene.write(
            News::of(EventKind::DisputeSettled, a)
                .because(last.map_or(Because::Of(Topic::Diplomacy), Because::Event))
                .because(Because::Of(Topic::Diplomacy))
                .about(Topic::Diplomacy)
                .with(EffectKind::Dispute, i64::from(kind))
                .with(EffectKind::Country, i64::from(b.0))
                .with(EffectKind::Worked, i64::from(talks >= 600)),
        );
        self.disputes[at].link(event);
        if a != b {
            self.ties.change(a, b, 40);
            self.ties.note(a, b, event);
            let line = pair(a, b);
            self.ties.tension[line] = self.ties.tension[line].min(200);
        }
        event
    }

    /// Whether who is attacked has friends that make it a bad idea.
    fn is_protected(&self, briefs: &[Brief], strong: CountryId, weak: CountryId) -> bool {
        let friends: i64 = self
            .treaties_of(weak)
            .filter(|treaty| treaty.clause("defend"))
            .map(|treaty| treaty.other(weak))
            .chain(self.sworn(weak))
            .filter(|&id| id != strong)
            .map(|id| briefs[id.index()].power)
            .sum();
        friends + briefs[weak.index()].power > briefs[strong.index()].power * 9 / 10
    }

    /// Who promised to defend a country because they sit in the same alliance.
    pub fn sworn(&self, country: CountryId) -> impl Iterator<Item = CountryId> {
        self.bloc_called("nato")
            .filter(|bloc| bloc.members.binary_search(&country).is_ok())
            .map(|bloc| bloc.members.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(move |&id| id != country)
    }

    /// A dispute that nobody could stop.
    pub fn break_out(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        briefs: &[Brief],
        number: u32,
    ) -> Vec<Duty> {
        let Some(at) = self.disputes.iter().position(|one| one.number == number) else { return Vec::new() };
        let dispute = self.disputes[at].clone();
        self.disputes[at].hot = 0;
        let [a, b] = dispute.sides;
        let mut random = scene.random(stream::CONFLICTS, number);
        if dispute.is_inside() {
            let posture = &self.postures[a.index()];
            let army = posture.forces.all() * 1000 / briefs[a.index()].people.max(1);
            let what = match dispute.kind {
                // A government that the forces do not respect falls in a night. Where there are few of them, it takes years.
                POWER if posture.strain > 640 && army < 6 => kind::CIVIL_WAR,
                POWER => kind::COUP,
                AUTONOMY => kind::SEPARATISM,
                _ if posture.strain > 560 => kind::INSURGENCY,
                _ => kind::TERRORISM,
            };
            if what == kind::COUP {
                return self.coup(scene, governments, briefs, at);
            }
            self.begin_conflict(scene, briefs, at, what, [Some(a), None]);
            return Vec::new();
        }
        // Who is stronger, or has no votes to lose, dares first.
        let dares = |id: CountryId| {
            briefs[id.index()].power + i64::from(briefs[id.index()].regime != regime::VOTES) * 60
                - briefs[id.index()].nature[3]
        };
        let (strong, weak) = if dares(a) >= dares(b) { (a, b) } else { (b, a) };
        let protected = self.is_protected(briefs, strong, weak);
        let near = self.ties.near[pair(a, b)];
        let what = match usize::from(dispute.kind) - 1 {
            diplomacy::TRADE => kind::TRADE_WAR,
            _ if near == 0 => kind::BLOCKADE,
            diplomacy::BORDER | diplomacy::PEOPLE | diplomacy::WATER => kind::BORDER_CLASH,
            diplomacy::RESOURCES if !protected => kind::RESOURCE_WAR,
            diplomacy::INFLUENCE => {
                let torn = self.conflicts.iter_mut().find(|one| {
                    one.is_open()
                        && one.sides[1].is_none()
                        && has_fronts(one.kind)
                        && one.kind != kind::PROXY
                        && one.place != a
                        && one.place != b
                });
                match torn {
                    // Each one arms a side of somebody else.
                    Some(conflict) => {
                        conflict.kind = kind::PROXY;
                        let (place, event, first) = (conflict.place, conflict.event, random.below(2) as usize);
                        conflict.allies[first].push(strong);
                        conflict.allies[1 - first].push(weak);
                        let event = scene.write(
                            News::of(EventKind::ConflictBegan, place)
                                .because(Because::Event(event))
                                .because(
                                    dispute.chain.last().copied().map_or(Because::Of(Topic::Diplomacy), Because::Event),
                                )
                                .about(Topic::War)
                                .with(EffectKind::Conflict, i64::from(kind::PROXY))
                                .with(EffectKind::Country, i64::from(strong.0)),
                        );
                        self.disputes[at].link(event);
                        self.disputes[at].tension = 560;
                        return Vec::new();
                    }
                    None => kind::BLOCKADE,
                }
            }
            _ if protected => kind::BLOCKADE,
            _ => kind::BORDER_CLASH,
        };
        self.begin_conflict(scene, briefs, at, what, [Some(strong), Some(weak)]);
        Vec::new()
    }

    pub fn begin_conflict(
        &mut self,
        scene: &mut Scene<'_>,
        briefs: &[Brief],
        at: usize,
        what: u8,
        sides: [Option<CountryId>; 2],
    ) -> u32 {
        let dispute = self.disputes[at].clone();
        let [Some(first), second] = sides else { return 0 };
        // It happens at the home of who is weaker or, inside a country, there.
        let place = second.unwrap_or(first);
        let chain: Vec<EventId> = dispute.chain.iter().rev().take(3).copied().collect();
        let mut news = News::of(EventKind::ConflictBegan, place)
            .about(Topic::War)
            .about(Topic::Diplomacy)
            .with(EffectKind::Conflict, i64::from(what))
            .with(EffectKind::Country, i64::from(first.0))
            .with(EffectKind::Dispute, i64::from(dispute.kind));
        news.because = chain.into_iter().map(Because::Event).collect();
        let event = scene.write(news);
        let mut allies = [Vec::new(), Vec::new()];
        if let Some(second) = second {
            scene.memory.note(Some(first), Topic::War, event);
            scene.memory.note(Some(first), Topic::Diplomacy, event);
            if what != kind::TRADE_WAR {
                self.ties.set(first, second, flag::WAR, true);
                self.ties.set(first, second, flag::EMBASSY, false);
            } else {
                self.ties.set(first, second, flag::TARIFF, true);
            }
            self.ties.note(first, second, event);
            if matches!(what, kind::WAR | kind::RESOURCE_WAR) {
                allies[1] = self.friends_of(briefs, second, first);
            }
        }
        let (share, ..) = hardness(what);
        let of = |id: CountryId| (self.postures[id.index()].forces.all() * share / 1000).max(200);
        let group = (briefs[first.index()].people / 3_000).clamp(300, 90_000) * share / 200;
        // A war at home calls more people than an army of peace has.
        let home = if what == kind::CIVIL_WAR { briefs[first.index()].people / 800 } else { 0 };
        let people = [of(first).max(home), second.map_or(group, of)];
        let fronts = if has_fronts(what) {
            self.fronts_of(scene, &dispute, what, place, second.map(|_| first))
        } else {
            Vec::new()
        };
        let number = self.number();
        self.conflicts.push(Conflict {
            number,
            kind: what,
            dispute: dispute.number,
            sides,
            allies,
            place,
            since: scene.day,
            event,
            fronts,
            strength: [1000; 2],
            people,
            dead: [0; 3],
            refugees: 0,
            ruined: 0,
            cost: [0; 2],
            monthly: [0; 2],
            support: [
                scene.approval(first) / 1000 / 2 + 330,
                second.map_or(720, |id| scene.approval(id) / 1000 / 2 + 420),
            ],
            phase: phase::ACTIVE,
            until: None,
            talks: 0,
            mediator: dispute.mediator,
            outcome: outcome::NONE,
            ended: None,
            mission: None,
            past: Vec::new(),
        });
        let line = &mut self.disputes[at];
        line.conflict = Some(number);
        line.link(event);
        number
    }

    /// Who comes to help somebody who was attacked.
    pub fn friends_of(&self, briefs: &[Brief], attacked: CountryId, by: CountryId) -> Vec<CountryId> {
        let mut friends: Vec<CountryId> = self
            .treaties_of(attacked)
            .filter(|treaty| treaty.clause("defend"))
            .map(|treaty| treaty.other(attacked))
            .chain(self.sworn(attacked))
            .filter(|&id| {
                id != by && !briefs[id.index()].mine && self.ties.trust(id, attacked) > self.ties.trust(id, by) + 60
            })
            .collect();
        friends.sort_unstable();
        friends.dedup();
        friends.truncate(6);
        friends
    }

    /// The regions where it happens: the one they argue about first, then the ones beside it.
    fn fronts_of(
        &self,
        scene: &Scene<'_>,
        dispute: &Dispute,
        what: u8,
        place: CountryId,
        from: Option<CountryId>,
    ) -> Vec<Front> {
        let geography = scene.geography;
        let lived: Vec<usize> = geography
            .regions_of(place)
            .filter(|&region| {
                scene.population.of_towns(geography.municipalities_of_region(RegionId::from_index(region))) > 0
            })
            .collect();
        let first = dispute
            .region
            .map(|region| region as usize)
            .filter(|region| lived.contains(region))
            .or_else(|| from.and_then(|from| closest_region(scene, place, from)).map(|region| region as usize))
            .or_else(|| {
                lived.iter().copied().max_by_key(|&region| (scene.society.gangs[region], std::cmp::Reverse(region)))
            });
        let Some(first) = first else { return Vec::new() };
        let count = match what {
            kind::WAR | kind::CIVIL_WAR | kind::PROXY => 4,
            kind::INSURGENCY => 2,
            _ => 1,
        };
        let centre = middle(scene, first);
        let mut others: Vec<(i64, usize)> = lived
            .into_iter()
            .filter(|&region| region != first)
            .map(|region| (away(centre, middle(scene, region)), region))
            .collect();
        others.sort_unstable();
        // Inside a country the government holds most of it. Between two, who attacks begins with nothing.
        let held = if from.is_some() { 150 } else { 640 };
        std::iter::once(first)
            .chain(others.into_iter().map(|(_, region)| region))
            .take(count)
            .map(|region| Front {
                region: region as u32,
                held,
                held_first: held,
                orders: if from.is_some() { [ADVANCE, HOLD] } else { [ADVANCE, SUPPLY] },
                dead: 0,
                moved: 0,
                ruined: 0,
            })
            .collect()
    }

    /// Somebody takes the government by force, or tries to.
    fn coup(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, briefs: &[Brief], at: usize) -> Vec<Duty> {
        let dispute = self.disputes[at].clone();
        let id = dispute.sides[0];
        let number = self.begin_conflict(scene, briefs, at, kind::COUP, [Some(id), None]);
        let mut random = scene.random(stream::CONFLICTS, number | 1 << 21);
        let climate = &scene.society.climates[id.index()];
        // It works where nobody would go to the streets for who governs.
        let chance =
            (90 - climate.approval / 14_000 - climate.trust / 40 + self.postures[id.index()].strain / 25).clamp(12, 82);
        let worked = random.chance(chance as u32, 100);
        let dead = 4 + i64::from(random.below(if worked { 60 } else { 240 }));
        let event = scene.write(
            News::of(EventKind::CoupHappened, id)
                .because(Because::Event(self.disputes[at].chain.last().copied().unwrap_or(EventId(0))))
                .because(Because::Of(Topic::Mood))
                .because(Because::Of(Topic::Government))
                .about(Topic::Government)
                .about(Topic::War)
                .with(EffectKind::Worked, i64::from(worked))
                .with(EffectKind::Dead, dead),
        );
        self.disputes[at].link(event);
        if let Some(conflict) = self.conflicts.iter_mut().find(|one| one.number == number) {
            conflict.dead = [dead / 4, dead / 4, dead - dead / 4 * 2];
            conflict.past = vec![dead];
            conflict.phase = phase::ENDED;
            conflict.ended = Some(scene.day);
            conflict.outcome = if worked { outcome::SECOND_WON } else { outcome::FIRST_WON };
        }
        self.lose_people(scene, id, None, dead);
        self.disputes[at].tension = if worked { 380 } else { 300 };
        self.postures[id.index()].strain = 330;
        let nation = &mut scene.economy.nations[id.index()];
        nation.confidence = (nation.confidence - if worked { 130_000 } else { 60_000 }).max(600_000);
        if !worked {
            return Vec::new();
        }
        self.change_regime(scene, governments, id, regime::JUNTA, event);
        self.postures[id.index()].until = Some(scene.day.plus_days(500 + random.below(2_600) as i32));
        // The rest of the world does not like it.
        for other in 0..briefs.len() {
            let other = CountryId(other as u32);
            if briefs[other.index()].lived && briefs[other.index()].regime == regime::VOTES {
                self.ties.change(id, other, -55);
            }
        }
        vec![Duty::Fall(id, event)]
    }

    pub fn change_regime(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        id: CountryId,
        now: u8,
        cause: EventId,
    ) -> EventId {
        let posture = &mut self.postures[id.index()];
        let before = posture.regime;
        posture.regime = now;
        posture.since = scene.day;
        posture.until = None;
        governments.nations[id.index()].suspended = now == regime::JUNTA;
        let event = scene.write(
            News::of(EventKind::RegimeChanged, id)
                .because(Because::Event(cause))
                .about(Topic::Government)
                .with(EffectKind::Choice, i64::from(now))
                .with(EffectKind::Notch, i64::from(before)),
        );
        self.changes.push(Change {
            kind: 0,
            country: id,
            what: now.into(),
            before: before.into(),
            day: scene.day,
            event,
        });
        event
    }

    /// Juntas that keep their word, or are made to.
    pub fn move_regimes(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) {
        for at in 0..self.postures.len() {
            let id = CountryId(at as u32);
            let posture = &self.postures[at];
            if posture.regime != regime::JUNTA {
                continue;
            }
            let votes = scene.geography.country(id).offices.head.vote.is_some()
                || scene.geography.country(id).offices.legislature.vote.is_some();
            let pressed = scene.society.climates[at].protest > 0;
            if posture.until.is_some_and(|until| until <= scene.day) || (pressed && scene.approval(id) < 240_000) {
                let cause = scene.memory.of(Some(id), if pressed { Topic::Mood } else { Topic::Government });
                self.change_regime(scene, governments, id, if votes { regime::VOTES } else { regime::NO_VOTE }, cause);
            }
        }
    }

    /// People who die in some regions, or in all of a country. Returns how many.
    pub fn lose_people(&mut self, scene: &mut Scene<'_>, country: CountryId, region: Option<u32>, count: i64) -> i64 {
        let towns = region.map_or_else(
            || scene.geography.municipalities_of(country),
            |region| scene.geography.municipalities_of_region(RegionId(region)),
        );
        scene.population.lose(country, towns, count.max(0) as u64) as i64
    }

    /// What a side can put in a region this month, with its friends.
    fn push_of(&self, conflict: &Conflict, side: usize) -> i64 {
        let own = conflict.sides[side].map_or(620, |id| {
            let forces = &self.postures[id.index()].forces;
            300 + forces.ready[0] / 2 + (forces.modern[0] + forces.modern[2]) / 4
        });
        let friends: i64 = conflict.allies[side]
            .iter()
            .map(|id| (self.postures[id.index()].forces.weight() / 14).min(conflict.people[side].max(1_000)))
            .sum();
        let people = conflict.people[side] * conflict.strength[side] / 1000 + friends;
        people * own / 1000 * (500 + conflict.support[side] / 2) / 1000
    }

    /// The chance of an order to work in a region, from 0 to 100, without any luck.
    pub fn odds(&self, conflict: &Conflict, front: &Front, side: usize, order: u8) -> i64 {
        let (own, other) = (self.push_of(conflict, side).max(1), self.push_of(conflict, 1 - side).max(1));
        let share = own * 100 / (own + other);
        let theirs = front.orders[1 - side];
        let base = match order {
            ADVANCE => share - if theirs == HOLD { 12 } else { 2 },
            HOLD => share + 24,
            SUPPLY => share + 6,
            _ => 90,
        };
        base.clamp(3, 97)
    }

    /// A month of every conflict. Returns what others have to do.
    pub fn move_conflicts(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        briefs: &[Brief],
    ) -> Vec<Duty> {
        let mut duties = Vec::new();
        for at in 0..self.conflicts.len() {
            if self.conflicts[at].is_open() {
                self.month_of(scene, briefs, at);
                duties.extend(self.maybe_end(scene, governments, briefs, at));
            }
        }
        self.pay_for_wars(scene);
        self.rebuild(scene);
        duties
    }

    fn month_of(&mut self, scene: &mut Scene<'_>, briefs: &[Brief], at: usize) {
        let mut conflict = self.conflicts[at].clone();
        let mut random = scene.random(stream::CONFLICTS, conflict.number | 1 << 22);
        let truce = conflict.phase == phase::TRUCE;
        let (_, of_force, of_people, of_product) = hardness(conflict.kind);
        let held_back = conflict
            .mission
            .and_then(|number| self.missions.iter().find(|one| one.number == number))
            .map_or(0, |mission| mission.hold);
        // A truce is broken here and there.
        let heat =
            (if truce { 60 } else { 1000 }) * (1000 - held_back) / 1000 * (700 + i64::from(random.below(601))) / 1000;
        let mut dead = [0; 3];
        let mut ruined = 0;
        self.choose_orders(scene, briefs, &mut conflict);
        let pushes = [self.push_of(&conflict, 0).max(1), self.push_of(&conflict, 1).max(1)];
        let orders = &world_rules().orders;
        let count = conflict.fronts.len().max(1) as i64;
        for line in 0..conflict.fronts.len() {
            let mut front = conflict.fronts[line];
            let region = RegionId(front.region);
            let towns = scene.geography.municipalities_of_region(region);
            let people = scene.population.of_towns(towns) as i64;
            let [first, second] = front.orders.map(|order| &orders[usize::from(order)]);
            // Who attacks where the other waits loses more.
            let losses = [first.loses * second.hits / 100, second.loses * first.hits / 100];
            let before = dead[0] + dead[1];
            for side in 0..2 {
                let engaged = conflict.people[side] * conflict.strength[side] / 1000 / count;
                let odds = (pushes[1 - side] * 1000 / (pushes[0] + pushes[1])).clamp(200, 800) * 2;
                let lost = engaged * of_force / 1_000_000 * losses[side] / 100 * heat / 1000 * odds / 1000;
                let lost = lost + i64::from(random.below(3)) * i64::from(engaged > 0 && heat > 100);
                dead[side] += lost;
                front.dead += lost;
            }
            let hard = (first.hits + second.hits) / 2;
            // Who does not fight dies with who does: up to six for each one.
            let fell = dead[0] + dead[1] - before;
            let others = (people * of_people / 1_000_000 * hard / 100 * heat / 1000).min(fell * 6);
            let others = self.lose_people(scene, conflict.place, Some(front.region), others);
            dead[2] += others;
            front.dead += others;
            // Ground changes hands slowly, with some luck.
            if !truce {
                let share = pushes[0] * 1000 / (pushes[0] + pushes[1]) - 500;
                let will = |order: u8| [40, 130, 70, -160][usize::from(order)];
                let luck = i64::from(random.below(61)) - 30;
                let step = share * (will(front.orders[0]).max(0) + will(front.orders[1]).max(0)) / 900
                    + if front.orders[0] == RETREAT { -90 } else { 0 }
                    + if front.orders[1] == RETREAT { 90 } else { 0 }
                    + luck;
                // Who fights at home knows the ground, and nobody clears it quickly.
                let step = if conflict.sides[1].is_none() { step * 2 / 5 } else { step };
                front.held = (front.held + step).clamp(0, 1000);
            }
            let nation = &mut scene.economy.nations[conflict.place.index()];
            let here = sp_core::scale(nation.capacity, people, nation.people.max(1));
            let broken = part(part(here, of_product * hard), heat * 1000) / 100;
            nation.capacity = (nation.capacity - broken).max(1);
            front.ruined += broken;
            ruined += broken;
            let gone = people * of_people / 1000 * heat / 1000 / 12;
            front.moved += gone;
            conflict.refugees += gone / 3;
            conflict.fronts[line] = front;
        }
        if conflict.fronts.is_empty() && conflict.kind != kind::TRADE_WAR && random.chance(1, 4) {
            dead[usize::from(random.chance(1, 2))] += 1 + i64::from(random.below(25));
        }
        for side in 0..2 {
            let lost = dead[side];
            conflict.dead[side] += lost;
            if let Some(id) = conflict.sides[side] {
                let taken = self.lose_people(scene, id, None, lost);
                let forces = &mut self.postures[id.index()].forces;
                // The reserve and the recruits take the place of most of them.
                forces.active[0] = (forces.active[0] - taken / 3).max(0);
                forces.reserve = (forces.reserve - taken * 2 / 3).max(0);
            }
            let share = lost * 1000 / conflict.people[side].max(1);
            let worn = share * 3 / 4 + if truce { -6 } else { 3 };
            // Friends, factories and recruits give strength back.
            let given = if conflict.sides[side].is_none() { 11 } else { 7 } + conflict.allies[side].len() as i64 * 3;
            conflict.strength[side] = (conflict.strength[side] - worn + given).clamp(0, 1300);
            let force = match conflict.sides[side] {
                Some(id) => {
                    let nation = &scene.economy.nations[id.index()];
                    // Forty thousand dollars a month for each one who fights where life is expensive, and less elsewhere.
                    let each = 60_000 + nation.year() / nation.people.max(1) / 3;
                    part(each * conflict.people[side], conflict.strength[side] * 1000) * heat.max(250) / 1000
                }
                None => 0,
            };
            conflict.monthly[side] = force;
            conflict.cost[side] += force;
            if let Some(id) = conflict.sides[side] {
                let brief = &briefs[id.index()];
                let pain = lost * 1_000_000 / brief.people.max(1) * 2 + force * 1000 / (brief.product / 12).max(1) / 2;
                let home = if conflict.place == id && conflict.sides[1].is_some() { 3 } else { 0 };
                conflict.support[side] =
                    (conflict.support[side] - pain.min(40) - if truce { 0 } else { 4 } + home).clamp(0, 1000);
                let government = &mut scene.society.climates[id.index()];
                government.trust = (government.trust - pain.min(6)).max(60);
            } else {
                conflict.support[side] =
                    (conflict.support[side] - if truce { 5 } else { 6 } - share / 6).clamp(0, 1000);
            }
        }
        // What the rest of the people lived counts for the government of the place.
        conflict.dead[2] += dead[2];
        conflict.ruined += ruined;
        self.postures[conflict.place.index()].ruined += ruined;
        conflict.past.insert(0, dead.iter().sum());
        conflict.past.truncate(24);
        let nation = &mut scene.economy.nations[conflict.place.index()];
        let scare = if has_fronts(conflict.kind) { of_product * heat / 90 } else { 3_000 };
        nation.confidence = (nation.confidence - scare.min(40_000)).max(620_000);
        // Tiredness brings people to a table. Somebody in the middle, and troops of others, help.
        let tired = (1000 - conflict.support[0].min(conflict.support[1])) / 24;
        let even = (150 - (conflict.strength[0] - conflict.strength[1]).abs()).max(0) / 8;
        let apart = if conflict.sides[1].is_none() { -3 } else { 0 };
        let help = if conflict.mediator.is_some() { 26 } else { 0 } + if conflict.mission.is_some() { 14 } else { 0 };
        conflict.talks = (conflict.talks + tired + even + help + apart - 13).clamp(0, 1000);
        self.conflicts[at] = conflict;
    }

    /// What each side does in each region, when nobody plays it.
    fn choose_orders(&self, scene: &Scene<'_>, briefs: &[Brief], conflict: &mut Conflict) {
        let pushes = [self.push_of(conflict, 0).max(1), self.push_of(conflict, 1).max(1)];
        for side in 0..2 {
            if conflict.sides[side].is_some_and(|id| briefs[id.index()].mine) {
                continue;
            }
            let share = pushes[side] * 100 / (pushes[0] + pushes[1]);
            let tired = conflict.support[side] < 330;
            let mut random: Random = scene.random(stream::CONFLICTS, conflict.number << 1 | side as u32 | 1 << 30);
            for front in &mut conflict.fronts {
                let holds = if side == 0 { front.held } else { 1000 - front.held };
                front.orders[side] = match share {
                    _ if share < 22 && holds < 250 && tired => RETREAT,
                    56.. if !tired => ADVANCE,
                    35.. if random.chance(1, 3) => SUPPLY,
                    _ => HOLD,
                };
            }
        }
    }

    /// Whether it goes on, stops for a time or ends.
    fn maybe_end(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        briefs: &[Brief],
        at: usize,
    ) -> Vec<Duty> {
        let conflict = self.conflicts[at].clone();
        let mut random = scene.random(stream::CONFLICTS, conflict.number | 1 << 23);
        let line = self.disputes.iter().position(|one| one.number == conflict.dispute);
        let months = (scene.day.days() - conflict.since.days()) / 30;
        if conflict.phase == phase::TRUCE {
            if conflict.until.is_some_and(|until| until > scene.day) {
                return Vec::new();
            }
            // Six months without fighting: now they sign, or it begins again.
            if random.chance((35 + conflict.talks / 18).clamp(0, 95) as u32, 100) {
                return self.end_conflict(scene, governments, briefs, at, outcome::PEACE);
            }
            let line = &mut self.conflicts[at];
            line.phase = phase::ACTIVE;
            line.until = None;
            line.talks = 200;
            return Vec::new();
        }
        let mine = conflict.sides.iter().flatten().any(|id| briefs[id.index()].mine);
        if !has_fronts(conflict.kind) {
            // Nobody wins with tariffs. It ends when both are tired of it.
            let over = conflict.talks >= 620 || months > 40;
            return if over && !mine {
                self.end_conflict(scene, governments, briefs, at, outcome::PEACE)
            } else {
                Vec::new()
            };
        }
        let held = conflict.fronts.iter().map(|front| front.held).sum::<i64>() / conflict.fronts.len().max(1) as i64;
        // Inside a country, two tired sides sign something, unless one of them already holds the ground.
        let spent = conflict.support[0].min(conflict.support[1]) < 60 && conflict.sides[1].is_none();
        let won = if spent && (330..700).contains(&held) {
            Some(outcome::PEACE)
        } else if held >= 930 || conflict.strength[1] < 220 || conflict.support[1] < 40 {
            Some(outcome::FIRST_WON)
        } else if held <= 40 && months > 5 && (conflict.sides[1].is_none() || conflict.fronts[0].held_first > 0)
            || conflict.strength[0] < 220
            || conflict.support[0] < 40
        {
            Some(outcome::SECOND_WON)
        } else {
            None
        };
        if let Some(won) = won.filter(|_| months >= 2) {
            return self.end_conflict(scene, governments, briefs, at, won);
        }
        // A clash that kills many becomes a war.
        if conflict.kind == kind::BORDER_CLASH
            && months >= 3
            && line.is_some_and(|line| self.disputes[line].tension > 860)
        {
            let sides = [conflict.sides[0].unwrap_or(conflict.place), conflict.sides[1].unwrap_or(conflict.place)];
            if !self.is_protected(briefs, sides[0], sides[1]) && conflict.support[0] > 420 && random.chance(1, 12) {
                self.grow(scene, briefs, at);
                return Vec::new();
            }
        }
        if conflict.talks >= 1000 && !mine {
            self.truce(scene, at, None);
        }
        Vec::new()
    }

    /// A clash becomes a war, with more regions and more people.
    pub fn grow(&mut self, scene: &mut Scene<'_>, briefs: &[Brief], at: usize) -> EventId {
        let conflict = self.conflicts[at].clone();
        let event = scene.write(
            News::of(EventKind::ConflictBegan, conflict.place)
                .because(Because::Event(conflict.event))
                .because(Because::Of(Topic::War))
                .about(Topic::War)
                .with(EffectKind::Conflict, i64::from(kind::WAR))
                .with(EffectKind::Country, i64::from(conflict.sides[0].map_or(0, |id| id.0))),
        );
        let (share, ..) = hardness(kind::WAR);
        let people =
            conflict.sides.map(|id| id.map_or(1_000, |id| self.postures[id.index()].forces.all() * share / 1000));
        if let Some(dispute) = self.disputes.iter().find(|one| one.number == conflict.dispute).cloned() {
            let more = self.fronts_of(scene, &dispute, kind::WAR, conflict.place, conflict.sides[0]);
            let line = &mut self.conflicts[at];
            for front in more {
                if !line.fronts.iter().any(|old| old.region == front.region) {
                    line.fronts.push(front);
                }
            }
        }
        let friends = match conflict.sides {
            [Some(first), Some(second)] => self.friends_of(briefs, second, first),
            _ => Vec::new(),
        };
        let line = &mut self.conflicts[at];
        (line.kind, line.people, line.talks, line.event) = (kind::WAR, people, 0, event);
        line.allies[1] = friends;
        if let Some(dispute) = self.disputes.iter_mut().find(|one| one.number == conflict.dispute) {
            dispute.link(event);
        }
        event
    }

    pub fn truce(&mut self, scene: &mut Scene<'_>, at: usize, cause: Option<EventId>) -> EventId {
        let line = &mut self.conflicts[at];
        line.phase = phase::TRUCE;
        line.until = Some(scene.day.plus_days(182));
        let (place, event, what, number) = (line.place, line.event, line.kind, line.dispute);
        let event = scene.write(
            News::of(EventKind::ConflictTruce, place)
                .because(Because::Event(event))
                .because(cause.map_or(Because::Of(Topic::Diplomacy), Because::Event))
                .about(Topic::War)
                .with(EffectKind::Conflict, i64::from(what)),
        );
        if let Some(dispute) = self.disputes.iter_mut().find(|one| one.number == number) {
            dispute.link(event);
        }
        event
    }

    /// The end, and what is different after it.
    pub fn end_conflict(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        briefs: &[Brief],
        at: usize,
        how: u8,
    ) -> Vec<Duty> {
        let line = &mut self.conflicts[at];
        line.phase = phase::ENDED;
        line.ended = Some(scene.day);
        line.outcome = how;
        line.until = None;
        let conflict = line.clone();
        let event = scene.write(
            News::of(EventKind::ConflictEnded, conflict.place)
                .because(Because::Event(conflict.event))
                .because(Because::Of(Topic::War))
                .about(Topic::War)
                .about(Topic::Diplomacy)
                .with(EffectKind::Conflict, i64::from(conflict.kind))
                .with(EffectKind::Choice, i64::from(how))
                .with(EffectKind::Dead, conflict.all_dead())
                .with(EffectKind::Refugees, conflict.refugees),
        );
        for id in conflict.sides.iter().flatten().filter(|&&id| id != conflict.place) {
            scene.memory.note(Some(*id), Topic::War, event);
        }
        if let Some(dispute) = self.disputes.iter_mut().find(|one| one.number == conflict.dispute) {
            dispute.link(event);
            dispute.tension = 260;
            if how != outcome::PEACE || conflict.kind == kind::TRADE_WAR {
                dispute.ended = Some(scene.day);
            }
        }
        if let [Some(first), Some(second)] = conflict.sides {
            let others = self
                .conflicts
                .iter()
                .any(|one| one.is_open() && one.sides.contains(&Some(first)) && one.sides.contains(&Some(second)));
            self.ties.set(first, second, flag::TARIFF, false);
            self.ties.set(first, second, flag::WAR, others);
            self.ties.note(first, second, event);
            let line = pair(first, second);
            self.ties.tension[line] = self.ties.tension[line].min(240);
            if conflict.kind == kind::BLOCKADE {
                for flags in [flag::EMBARGO, flag::SANCTION] {
                    self.ties.set(first, second, flags[0] | flags[1], false);
                }
            }
            // Who won a war keeps the region they argued about, if they still hold it.
            // Only who does not care what others say keeps it.
            let alone = briefs[first.index()].beliefs[3] < 46;
            let ground = conflict.kind == kind::WAR && how == outcome::FIRST_WON && alone;
            if let Some(front) = conflict.fronts.first().filter(|front| ground && front.held > 820) {
                self.take_region(scene, briefs, front.region, Some(first), String::new(), event);
            }
            return Vec::new();
        }
        let id = conflict.place;
        self.postures[id.index()].strain =
            self.postures[id.index()].strain.min(if how == outcome::PEACE { 330 } else { 300 });
        match (conflict.kind, how) {
            // A new country needs the ground under it, and not only a tired government.
            (kind::SEPARATISM, outcome::SECOND_WON) if conflict.fronts.first().is_some_and(|front| front.held < 90) => {
                if let Some(front) = conflict.fronts.first() {
                    let name = scene.geography.regions[front.region as usize].name.clone();
                    self.take_region(scene, briefs, front.region, None, name, event);
                }
                Vec::new()
            }
            (kind::CIVIL_WAR | kind::PROXY, outcome::SECOND_WON) => {
                self.change_regime(scene, governments, id, regime::JUNTA, event);
                self.postures[id.index()].until = Some(scene.day.plus_days(900));
                vec![Duty::Fall(id, event)]
            }
            _ => Vec::new(),
        }
    }

    /// Another government over a region. Who accepts it depends on who they are close to.
    pub fn take_region(
        &mut self,
        scene: &mut Scene<'_>,
        briefs: &[Brief],
        region: u32,
        by: Option<CountryId>,
        name: String,
        cause: EventId,
    ) {
        let from = scene.geography.regions[region as usize].country;
        // Who gets back what was theirs ends the difference.
        if by == Some(from) {
            self.controls.retain(|control| control.region != region);
        }
        let what = if by.is_some() { EventKind::BorderChanged } else { EventKind::StateDeclared };
        let mut news = News::of(what, from)
            .because(Because::Event(cause))
            .because(Because::Of(Topic::War))
            .about(Topic::Diplomacy)
            .about(Topic::Government)
            .with(EffectKind::Region, i64::from(region));
        if let Some(by) = by {
            news = news.with(EffectKind::Country, i64::from(by.0));
        }
        let event = scene.write(news);
        self.changes.push(Change {
            kind: 1,
            country: from,
            what: region,
            before: by.map_or(u32::MAX, |id| id.0),
            day: scene.day,
            event,
        });
        if by == Some(from) {
            return;
        }
        let accepted: Vec<CountryId> = (0..briefs.len())
            .map(|at| CountryId(at as u32))
            .filter(|&id| briefs[id.index()].lived && id != from && !briefs[id.index()].mine)
            .filter(|&id| match by {
                Some(by) => id == by || self.ties.trust(id, by) > self.ties.trust(id, from) + 170,
                None => self.ties.trust(id, from) < 400,
            })
            .collect();
        self.controls.retain(|control| control.region != region);
        self.controls.push(Control { region, by, name, since: scene.day, accepted, event });
    }

    /// New countries are accepted little by little, or not.
    pub fn move_recognition(&mut self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        for at in 0..self.controls.len() {
            let control = &self.controls[at];
            let from = scene.geography.regions[control.region as usize].country;
            let mut random = scene.random(stream::DIPLOMACY, control.region | 1 << 26);
            let years = i64::from(scene.day.days() - control.since.days()) / 365;
            let who = random.below(briefs.len() as u32);
            let id = CountryId(who);
            let brief = &briefs[id.index()];
            if !brief.lived || brief.mine || id == from || control.accepted.contains(&id) {
                continue;
            }
            // Time makes it normal, and friends of who lost do not accept it.
            if self.ties.trust(id, from) < 420 + years * 9 {
                let before = control.accepted.len();
                let (event, region) = (control.event, control.region);
                let control = &mut self.controls[at];
                let place = control.accepted.partition_point(|&other| other < id);
                control.accepted.insert(place, id);
                // It is news every ten countries.
                if (before + 1) % 10 == 0 {
                    scene.write(
                        News::of(EventKind::StateRecognized, from)
                            .because(Because::Event(event))
                            .about(Topic::Diplomacy)
                            .with(EffectKind::Region, i64::from(region))
                            .with(EffectKind::People, before as i64 + 1),
                    );
                }
            }
        }
    }

    /// Money of the conflicts enters the budget of defence, and leaves it when they end.
    fn pay_for_wars(&mut self, scene: &mut Scene<'_>) {
        let mut wanted = vec![0; self.postures.len()];
        for conflict in self.conflicts.iter().filter(|one| one.is_open()) {
            for side in 0..2 {
                if let Some(id) = conflict.sides[side] {
                    wanted[id.index()] += conflict.monthly[side] * 12;
                }
            }
        }
        for (at, posture) in self.postures.iter_mut().enumerate() {
            let nation = &mut scene.economy.nations[at];
            if !nation.active {
                continue;
            }
            // Nobody can spend more than an eighth of what a country makes on it.
            let wanted = wanted[at].min(nation.year() / 8);
            let step = wanted - posture.war;
            if step != 0 {
                let line = &mut nation.areas[Area::Defence.index()];
                let step = step.max(-*line * 9 / 10);
                *line += step;
                posture.war = wanted;
            }
        }
    }

    /// What was destroyed is built again, slowly, and more slowly while there is still war.
    fn rebuild(&mut self, scene: &mut Scene<'_>) {
        for (at, posture) in self.postures.iter_mut().enumerate() {
            if posture.ruined <= 0 {
                continue;
            }
            let fighting = self
                .conflicts
                .iter()
                .any(|one| one.phase == phase::ACTIVE && one.place.index() == at && has_fronts(one.kind));
            let back = (posture.ruined / if fighting { 360 } else { 70 }).max(1).min(posture.ruined);
            posture.ruined -= back;
            scene.economy.nations[at].capacity += back;
        }
    }

    /// Who runs, from where, and who receives them. It opens and closes the doors that migration uses.
    pub fn move_refugees(&mut self, scene: &mut Scene<'_>) {
        let count = self.postures.len();
        let mut flight = vec![1000_i64; count];
        // Where the land gave nothing, a part of who lived from it leaves, and somebody else has to open the door.
        for (of, nation) in flight.iter_mut().zip(&scene.economy.nations) {
            *of += i64::from(nation.drought) * 45;
        }
        for conflict in self.conflicts.iter().filter(|one| one.phase == phase::ACTIVE && has_fronts(one.kind)) {
            let (_, _, of_people, _) = hardness(conflict.kind);
            let people: u64 = conflict
                .fronts
                .iter()
                .map(|front| {
                    scene.population.of_towns(scene.geography.municipalities_of_region(RegionId(front.region)))
                })
                .sum();
            let all = scene.population.of_towns(scene.geography.municipalities_of(conflict.place)).max(1);
            let share = (people * 1000 / all) as i64;
            flight[conflict.place.index()] += of_people * share * 13 / 100;
        }
        for at in 0..count {
            let doors = self.postures[at].doors.map(i64::from);
            // The border counts the most, then refuge, and who becomes a citizen or finds work in their trade stays.
            let open = 1000 + (doors[0] - 50) * 9 + (doors[1] - 50) * 4 + (doors[2] - 50) * 2 + (doors[3] - 50) * 3;
            let door = &mut scene.society.doors[at];
            door.open = open.clamp(120, 2_200) as u16;
            let now = i64::from(door.flight);
            door.flight = toward(now, flight[at].clamp(1000, 24_000), 3).clamp(1000, 24_000) as u16;
        }
        // Of who left a country at war, the ones who would not have left are refugees where they arrived.
        for from in 0..count {
            let flight = i64::from(scene.society.doors[from].flight);
            if flight <= 1_150 {
                continue;
            }
            let climate = &scene.society.climates[from];
            let (month, _) = (scene.day.parts().1, 0);
            let left = climate.crossed[1] as i64 / i64::from(month.max(1));
            let ran = left * (flight - 1000) / flight;
            let line = &scene.society.corridors[from * count..][..count];
            let all: i64 = line.iter().map(|&people| i64::from(people)).sum::<i64>().max(1);
            let shares: Vec<(usize, i64)> = line
                .iter()
                .enumerate()
                .filter(|(_, people)| **people > 0)
                .map(|(to, &people)| (to, ran * i64::from(people) / all))
                .collect();
            for (to, people) in shares {
                self.postures[to].refugees += people;
            }
            if let Some(conflict) = self.conflicts.iter_mut().find(|one| one.is_open() && one.place.index() == from) {
                conflict.refugees += ran / 8;
            }
        }
        for posture in &mut self.postures {
            // Most go back or become part of the place in some years.
            posture.refugees -= posture.refugees / (90 - i64::from(posture.doors[2]) / 2).max(20);
        }
    }

    /// How tense a country is with everybody, from 0 to 1000: the worst of its disputes.
    pub fn tension_of(&self, id: CountryId) -> i64 {
        self.disputes
            .iter()
            .filter(|one| one.ended.is_none() && one.sides.contains(&id))
            .map(|one| one.tension)
            .max()
            .unwrap_or(0)
    }
}

/// The middle of a region: its largest place.
fn middle(scene: &Scene<'_>, region: usize) -> (i64, i64) {
    let geography = scene.geography;
    let places = &geography.localities;
    geography
        .municipalities_of_region(RegionId::from_index(region))
        .flat_map(|town| geography.localities_of(sp_core::MunicipalityId::from_index(town)))
        .max_by_key(|&place| (places.populations[place], std::cmp::Reverse(place)))
        .map_or((0, 0), |place| (i64::from(places.latitudes[place]), i64::from(places.longitudes[place])))
}

fn away(one: (i64, i64), other: (i64, i64)) -> i64 {
    crate::ties::kilometres(one, other)
}

/// The region of a country that is closest to another one.
pub fn closest_region(scene: &Scene<'_>, of: CountryId, to: CountryId) -> Option<u32> {
    let geography = scene.geography;
    let lived = |id: CountryId| -> Vec<usize> {
        geography
            .regions_of(id)
            .filter(|&region| {
                scene.population.of_towns(geography.municipalities_of_region(RegionId::from_index(region))) > 0
            })
            .collect()
    };
    let theirs: Vec<(i64, i64)> = lived(to).into_iter().map(|region| middle(scene, region)).collect();
    lived(of)
        .into_iter()
        .map(|region| {
            let here = middle(scene, region);
            (theirs.iter().map(|&there| away(here, there)).min().unwrap_or(i64::MAX), region)
        })
        .min()
        .map(|(_, region)| region as u32)
}

/// A share of a whole in millionths, kept between nothing and everything.
pub fn share_of(amount: i64, whole: i64) -> i64 {
    if whole <= 0 { 0 } else { sp_core::scale(amount, ONE, whole).clamp(0, ONE) }
}
