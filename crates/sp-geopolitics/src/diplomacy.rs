//! Trust and tension between each two countries, what they sign and what they do when they are angry (GEO-01 to GEO-04, GEO-08).
//!
//! Every number here comes from what is true today: what both live from, who they sit with, what they believe and what they argue about. No pair of
//! countries is written anywhere as a friend or an enemy.

use rayon::prelude::*;
use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, Random, Seed, Topic};
use sp_government::Scene;

use crate::brief::Brief;
use crate::rules::{Clause, WorldRules, world_rules};
use crate::state::{Affairs, Dispute, Treaty, regime};
use crate::ties::{Ties, flag, pair, side};

/// What two countries argue about, in the order of the rules, with how hard each one presses.
pub type Pressures = [i64; 7];
pub const BORDER: usize = 0;
pub const RESOURCES: usize = 1;
pub const WATER: usize = 2;
pub const TRADE: usize = 3;
pub const PEOPLE: usize = 4;
pub const INFLUENCE: usize = 5;
pub const REGIME: usize = 6;

/// Something that never changes between two countries: how their history left them, without saying who was right. From 0 to 1000.
pub fn history(seed: Seed, at: usize, what: u32) -> i64 {
    let first = Date::from_days(0);
    i64::from(Random::new(seed, stream::DIPLOMACY, at as u32 | what << 24, first).below(1001))
}

/// The organizations each country is in, one bit for each.
pub fn memberships(affairs: &Affairs, countries: usize) -> Vec<u16> {
    let mut bits = vec![0; countries];
    for bloc in &affairs.blocs {
        for member in &bloc.members {
            bits[member.index()] |= 1 << bloc.number;
        }
    }
    bits
}

/// Whether two countries promised to defend each other, or share one market.
pub fn sit_close(rules: &WorldRules, a: u16, b: u16) -> bool {
    rules
        .organizations
        .iter()
        .any(|one| matches!(one.id.as_str(), "nato" | "eu" | "mercosur") && a & b & (1 << one.number) != 0)
}

/// How much sitting together brings two countries closer, and how many of the smaller groups they share.
pub fn shared(rules: &WorldRules, a: u16, b: u16) -> (i64, i64) {
    let both = a & b;
    let mut sum = (0, 0);
    for one in &rules.organizations {
        if both & (1 << one.number) != 0 {
            sum.0 += one.bond;
            sum.1 += i64::from(one.bond >= 15);
        }
    }
    sum
}

/// What a pair has to argue about today.
pub fn pressures(seed: Seed, ties: &Ties, briefs: &[Brief], (a, b): (usize, usize), at: usize) -> Pressures {
    let (one, other) = (&briefs[a], &briefs[b]);
    let near = ties.near[at];
    let trade = i64::from(ties.trade[at]);
    let mut of = [0; 7];
    if !one.whole || !other.whole {
        return of;
    }
    if near == 2 {
        // Most borders are quiet. A few are not drawn in the same way on both sides.
        let line = history(seed, at, 1);
        of[BORDER] = if line > 880 { 340 + (line - 880) * 3 } else { line / 9 };
        if one.drought || other.drought {
            of[WATER] = 210 + history(seed, at, 2) / 4;
        }
    }
    // Two countries that do not touch each other argue only when both can be heard from far.
    let heard = one.product.min(other.product) > 4_000_000_000_000;
    if near == 2 || (near == 1 && heard) {
        let rich = |brief: &Brief| brief.fuel.max(brief.ore);
        let wants = |brief: &Brief| (-brief.fuel).max(0);
        let gap = (rich(one).min(300) + wants(other).min(120)).max(rich(other).min(300) + wants(one).min(120));
        of[RESOURCES] = gap * history(seed, at, 3) / 1000;
        if one.power > 300 && other.power > 300 {
            of[INFLUENCE] = 130 + (one.power.min(other.power) - 300) / 3 + history(seed, at, 4) / 8;
        }
        if (one.regime == regime::VOTES) != (other.regime == regime::VOTES) {
            of[REGIME] = 90 + 110 * i64::from(one.regime == regime::JUNTA || other.regime == regime::JUNTA);
        }
    } else if one.power > 520 && other.power > 520 {
        // The strongest meet everywhere.
        of[INFLUENCE] = 150 + history(seed, at, 4) / 5;
    }
    if trade > 12 {
        let hard = i64::from(one.recession) + i64::from(other.recession);
        let closed = (100 - one.beliefs[0] + 100 - other.beliefs[0]) / 3;
        let whole = trade.min(90) + hard * 75 + closed + history(seed, at, 6) / 6;
        // A giant does not argue about tariffs with somebody who sells it almost nothing: the smaller economy has to matter.
        let size = one.product.min(other.product) / 1_000_000_000;
        of[TRADE] = whole * size.min(30_000) / 30_000;
    }
    of
}

/// How tense two countries would be if nothing else happened: the largest reason, half of the second, and who governs each one.
pub fn wanted_tension(of: &Pressures, one: &Brief, other: &Brief, trust: i64, friends: i64) -> i64 {
    let mut sorted = *of;
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    if sorted[0] == 0 {
        return 0;
    }
    // Who thinks that a country does better alone, and who needs a distraction, speaks louder.
    let proud = |brief: &Brief| {
        (55 - brief.beliefs[3]) * 3 + (50 - brief.nature[3]) + if brief.approval < 330_000 { 45 } else { 0 }
    };
    let people = (proud(one) + proud(other)).clamp(-160, 260);
    (sorted[0] + sorted[1] / 2 + people - (trust - 450) / 2 - friends).clamp(0, 1000)
}

impl Affairs {
    /// A month of all the pairs. Returns the pairs whose tension became too much, with what presses most.
    pub fn settle_ties(&mut self, scene: &Scene<'_>, briefs: &[Brief]) -> Vec<(CountryId, CountryId, usize)> {
        let rules = world_rules();
        let count = briefs.len();
        let bits = memberships(self, count);
        let mut treaties = vec![0_u8; count * count.saturating_sub(1) / 2];
        for treaty in self.treaties.iter().filter(|treaty| treaty.holds()) {
            treaties[pair(treaty.sides[0], treaty.sides[1])] += 1;
        }
        let mut arguing = vec![0_i64; treaties.len()];
        for dispute in self.disputes.iter().filter(|dispute| dispute.ended.is_none() && !dispute.is_inside()) {
            let line = &mut arguing[pair(dispute.sides[0], dispute.sides[1])];
            *line = dispute.tension.max(*line);
        }
        let (seed, ties) = (scene.seed, &self.ties);
        let next: Vec<Option<(i64, i64, usize)>> = (1..count)
            .into_par_iter()
            .flat_map_iter(|high| (0..high).map(move |low| (low, high)))
            .map(|(low, high)| {
                let (one, other) = (&briefs[low], &briefs[high]);
                if !one.lived || !other.lived {
                    return None;
                }
                let at = high * (high - 1) / 2 + low;
                let (sat, groups) = shared(rules, bits[low], bits[high]);
                let signed = i64::from(treaties[at]).min(4);
                let far = [0, 8, 20][usize::from(ties.near[at])];
                let alike = -((one.beliefs[3] - other.beliefs[3]).abs() + (one.beliefs[0] - other.beliefs[0]).abs())
                    / 3
                    + (one.beliefs[3] + other.beliefs[3] - 100) / 2;
                let family = if one.culture == other.culture { 45 } else { 0 };
                let odd = if (one.regime == regime::VOTES) == (other.regime == regime::VOTES) { 12 } else { -28 };
                let past = history(seed, at, 0) / 9 - 55;
                let bonds = sat + signed * 48 + far + alike + family + odd + past;
                let of = pressures(seed, ties, briefs, (low, high), at);
                let trust = i64::from(ties.trust[at]);
                let tension = wanted_tension(&of, one, other, trust, signed * 45 + groups * 60).max(arguing[at]);
                let most = (0..7).max_by_key(|&what| (of[what], std::cmp::Reverse(what))).unwrap_or(0);
                Some((bonds, tension, most))
            })
            .collect();
        let mut hot = Vec::new();
        let mut at = 0;
        for high in 1..count {
            for low in 0..high {
                if let Some((bonds, tension, most)) = next[at] {
                    let before = self.ties.tension[at];
                    self.ties.settle(at, bonds, tension);
                    if before < 400 && self.ties.tension[at] >= 400 && arguing[at] == 0 {
                        hot.push((CountryId(low as u32), CountryId(high as u32), most));
                    }
                }
                at += 1;
            }
        }
        hot
    }

    /// Tells the economy how freely each country sells to each other today.
    pub fn open_markets(&self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        let count = briefs.len();
        let mut trading = vec![0_u8; self.ties.flags.len()];
        for treaty in self.treaties.iter().filter(|treaty| treaty.holds()) {
            let opens = treaty.clauses.iter().filter(|(number, _)| {
                world_rules().clause(*number).is_some_and(|clause| {
                    matches!(clause.id.as_str(), "tariffZero" | "quota" | "standards" | "port" | "fuel" | "minerals")
                })
            });
            trading[pair(treaty.sides[0], treaty.sides[1])] += opens.count() as u8;
        }
        let bits = memberships(self, count);
        let groups: u16 = world_rules()
            .organizations
            .iter()
            .filter(|one| matches!(one.id.as_str(), "eu" | "mercosur"))
            .map(|one| 1 << one.number)
            .sum();
        for high in 1..count {
            for low in 0..high {
                let at = high * (high - 1) / 2 + low;
                // Groups of trade were already there on the first day, so only who entered or left is counted elsewhere.
                let same = i64::from(bits[low] & bits[high] & groups != 0) / 2;
                let terms = self.ties.terms(at, i64::from(trading[at]).min(3) + same);
                let table = &mut scene.economy.trade.terms;
                table[high * count + low] = terms;
                table[low * count + high] = terms;
            }
        }
    }

    /// How much a clause is worth for each side, in points: for who gives it and for who receives it.
    pub fn worth(&self, clause: &Clause, giver: &Brief, taker: &Brief) -> (i64, i64) {
        let (mut gives, mut gets) = (clause.gives, clause.gets);
        // What somebody has in excess costs less to give, and what somebody needs is worth more.
        match clause.id.as_str() {
            "fuel" => {
                gives += giver.fuel.clamp(-60, 200) / 25;
                gets += (-taker.fuel).clamp(-20, 80) / 8;
            }
            "minerals" => {
                gives += giver.ore.clamp(-60, 200) / 25;
                gets += (-taker.ore).clamp(-20, 60) / 8;
            }
            "defend" | "bases" => gets += (giver.power - taker.power) / 60,
            "arms" | "transfer" | "labs" | "credit" | "railway" | "factory" | "port" => {
                // Only who has money or knowledge can give it.
                let richer = giver.product / giver.people.max(1) - taker.product / taker.people.max(1);
                gives -= if richer > 0 { 0 } else { 6 };
                gets += if richer > 0 { 3 } else { -7 };
            }
            "tariffZero" | "standards" => {
                gives += (giver.beliefs[0] - 50) / 8;
                gets += (taker.beliefs[0] - 40) / 10;
            }
            _ => {}
        }
        (gives.min(-1), gets.max(0))
    }

    /// The clauses two countries would put on a table for a kind of treaty: the ones that give more than what they cost, for both.
    pub fn deal(&self, kind: &str, briefs: &[Brief], sides: [CountryId; 2]) -> Vec<(u8, u8)> {
        let rules = world_rules();
        let mut found: Vec<(i64, u8, u8)> = Vec::new();
        for clause in rules.clauses.iter().filter(|clause| clause.kinds.iter().any(|one| one == kind)) {
            let best = (0..2)
                .map(|at| {
                    let (gives, gets) = self.worth(clause, &briefs[sides[at].index()], &briefs[sides[1 - at].index()]);
                    (gives + gets, at as u8)
                })
                .max_by_key(|&(sum, at)| (sum, std::cmp::Reverse(at)));
            if let Some((sum, at)) = best.filter(|&(sum, _)| sum > 0) {
                found.push((sum, clause.number, at));
            }
        }
        found.sort_unstable_by_key(|&(sum, number, _)| (std::cmp::Reverse(sum), number));
        found.into_iter().take(4).map(|(_, number, at)| (number, at)).collect()
    }

    /// Points of a proposal for each side.
    pub fn balance(&self, clauses: &[(u8, u8)], briefs: &[Brief], sides: [CountryId; 2]) -> [i64; 2] {
        let mut points = [0; 2];
        for &(number, giver) in clauses {
            let Some(clause) = world_rules().clause(number) else { continue };
            let giver = usize::from(giver);
            let (gives, gets) = self.worth(clause, &briefs[sides[giver].index()], &briefs[sides[1 - giver].index()]);
            points[giver] += gives;
            points[1 - giver] += gets;
        }
        points
    }

    /// Two countries sign something.
    pub fn sign(
        &mut self,
        scene: &mut Scene<'_>,
        kind: u8,
        sides: [CountryId; 2],
        clauses: Vec<(u8, u8)>,
        cause: Option<EventId>,
    ) -> EventId {
        let head = scene.head(sides[0]);
        let mut news = News::of(EventKind::TreatySigned, sides[0])
            .because(cause.map_or(Because::Of(Topic::Diplomacy), Because::Event))
            .because(Because::Of(if kind == 2 { Topic::War } else { Topic::Trade }))
            .because(Because::Abroad(sides[1], Topic::Diplomacy))
            .about(Topic::Diplomacy)
            .with(EffectKind::Country, i64::from(sides[1].0))
            .with(EffectKind::Treaty, i64::from(kind));
        news.people = [head, scene.head(sides[1])].into_iter().flatten().collect();
        let event = scene.write(news);
        scene.memory.note(Some(sides[1]), Topic::Diplomacy, event);
        let number = self.number();
        let years = [8, 10, 10, 6, 12][usize::from(kind.clamp(1, 5)) - 1];
        self.treaties.push(Treaty {
            number,
            kind,
            sides,
            clauses,
            since: scene.day,
            until: scene.day.plus_years(years),
            ended: None,
            event,
        });
        self.ties.change(sides[0], sides[1], 35);
        self.ties.note(sides[0], sides[1], event);
        event
    }

    /// A treaty ends. `broken` is before its time.
    pub fn end_treaty(&mut self, scene: &mut Scene<'_>, at: usize, by: CountryId) -> EventId {
        let treaty = &mut self.treaties[at];
        treaty.ended = Some(scene.day);
        let (other, kind, signed) = (treaty.other(by), treaty.kind, treaty.event);
        let event = scene.write(
            News::of(EventKind::TreatyBroken, by)
                .because(Because::Event(signed))
                .because(Because::Of(Topic::Diplomacy))
                .about(Topic::Diplomacy)
                .with(EffectKind::Country, i64::from(other.0))
                .with(EffectKind::Treaty, i64::from(kind)),
        );
        self.ties.change(by, other, -90);
        self.ties.note(by, other, event);
        event
    }

    /// Treaties that end, are renewed or are broken, and the ones that governments look for alone.
    pub fn move_treaties(&mut self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        for at in 0..self.treaties.len() {
            let treaty = &self.treaties[at];
            if !treaty.holds() {
                continue;
            }
            let [a, b] = treaty.sides;
            let trust = self.ties.trust(a, b);
            if self.ties.is(a, b, flag::WAR | flag::BROKEN) || trust < 235 {
                // Whoever trusts the world less leaves first.
                let by = if briefs[a.index()].beliefs[3] <= briefs[b.index()].beliefs[3] { a } else { b };
                self.end_treaty(scene, at, by);
            } else if treaty.until <= scene.day {
                if trust >= 430 {
                    self.treaties[at].until = scene.day.plus_years(6);
                } else {
                    self.treaties[at].ended = Some(scene.day);
                }
            }
        }
        let old = scene.day.plus_years(-12);
        self.treaties.retain(|treaty| treaty.ended.is_none_or(|ended| ended > old));

        let rules = world_rules();
        let lived: Vec<CountryId> =
            scene.geography.country_ids().filter(|id| briefs[id.index()].whole && !briefs[id.index()].mine).collect();
        for &id in &lived {
            let mut random = scene.random(stream::DIPLOMACY, id.0 | 1 << 20);
            let own = &briefs[id.index()];
            // Larger economies and open governments look for more treaties.
            let will = 14 + own.beliefs[3] / 3 + own.power / 40;
            if !random.chance(will as u32, 1_300) || self.treaties_of(id).count() >= 14 {
                continue;
            }
            let goal = self.postures[id.index()].goals[usize::from(random.chance(1, 3))];
            let kind = match rules.goals[usize::from(goal)].id.as_str() {
                "energy" => 3,
                "sell" | "food" => 1,
                "border" | "peace" => 2,
                "money" | "minerals" => 5,
                _ => [1, 4, 5][random.below(3) as usize],
            };
            let Some(kind) = rules.treaties.iter().find(|one| one.number == kind) else { continue };
            let best = lived
                .iter()
                .filter(|&&other| other != id && !self.ties.is(id, other, flag::HARSH))
                .filter(|&&other| !self.between(id, other).any(|treaty| treaty.kind == kind.number))
                .map(|&other| {
                    let brief = &briefs[other.index()];
                    let close = i64::from(self.ties.near[pair(id, other)]) * 45
                        + i64::from(self.ties.trade[pair(id, other)]).min(150) / 2;
                    let useful = match kind.id.as_str() {
                        "energy" => (brief.fuel - own.fuel).clamp(-50, 300) / 2,
                        "defence" => brief.power / 8,
                        "technology" => (brief.product / brief.people.max(1) / 200_000).min(40),
                        // Who has a large economy is worth more as a partner.
                        _ => (brief.product / 10_000_000_000_000).min(60),
                    };
                    let luck = i64::from(random.below(90));
                    (self.ties.trust(id, other) / 3 + close + useful + luck, other)
                })
                .max_by_key(|&(score, other)| (score, std::cmp::Reverse(other.0)));
            let Some((_, other)) = best.filter(|&(_, other)| self.ties.trust(id, other) >= 440) else { continue };
            let sides = [id, other];
            let clauses = self.deal(&kind.id, briefs, sides);
            let points = self.balance(&clauses, briefs, sides);
            // Both have to win something, and trust makes up for a little.
            let patience = (self.ties.trust(id, other) - 440) / 40;
            if clauses.len() >= 2 && points.iter().all(|&points| points + patience > 0) {
                self.sign(scene, kind.number, sides, clauses, None);
            }
        }
    }

    /// Who stops buying and selling, and says why.
    pub fn sanction(
        &mut self,
        scene: &mut Scene<'_>,
        by: CountryId,
        on: CountryId,
        embargo: bool,
        cause: Option<EventId>,
    ) -> Option<EventId> {
        let flags = if embargo { flag::EMBARGO } else { flag::SANCTION };
        let own = flags[side(by, on)];
        if self.ties.is(by, on, own) {
            return None;
        }
        self.ties.set(by, on, own, true);
        let event = scene.write(
            News::of(EventKind::SanctionsImposed, by)
                .because(cause.map_or(Because::Of(Topic::Diplomacy), Because::Event))
                .because(Because::Abroad(on, Topic::War))
                .about(Topic::Diplomacy)
                .about(Topic::Trade)
                .with(EffectKind::Country, i64::from(on.0))
                .with(EffectKind::Choice, i64::from(embargo)),
        );
        scene.memory.note(Some(on), Topic::Trade, event);
        self.ties.change(by, on, -120);
        self.ties.note(by, on, event);
        Some(event)
    }

    pub fn lift(&mut self, scene: &mut Scene<'_>, by: CountryId, on: CountryId) -> Option<EventId> {
        let at = side(by, on);
        let own = flag::SANCTION[at] | flag::EMBARGO[at];
        if !self.ties.is(by, on, own) {
            return None;
        }
        self.ties.set(by, on, own, false);
        let cause = self.ties.last(by, on).unwrap_or(EventId(0));
        let event = scene.write(
            News::of(EventKind::SanctionsLifted, by)
                .because(Because::Event(cause))
                .because(Because::Of(Topic::Diplomacy))
                .about(Topic::Diplomacy)
                .about(Topic::Trade)
                .with(EffectKind::Country, i64::from(on.0)),
        );
        self.ties.change(by, on, 60);
        self.ties.note(by, on, event);
        Some(event)
    }

    pub fn expel(
        &mut self,
        scene: &mut Scene<'_>,
        by: CountryId,
        on: CountryId,
        cause: Option<EventId>,
    ) -> Option<EventId> {
        if self.ties.is(by, on, flag::EXPELLED | flag::BROKEN) {
            return None;
        }
        self.ties.set(by, on, flag::EXPELLED, true);
        let event = scene.write(
            News::of(EventKind::DiplomatsExpelled, by)
                .because(cause.map_or(Because::Of(Topic::Diplomacy), Because::Event))
                .about(Topic::Diplomacy)
                .with(EffectKind::Country, i64::from(on.0)),
        );
        self.ties.change(by, on, -70);
        self.ties.note(by, on, event);
        Some(event)
    }

    /// Embassies close, and with them everything that needs somebody to talk to.
    pub fn cut(
        &mut self,
        scene: &mut Scene<'_>,
        by: CountryId,
        on: CountryId,
        cause: Option<EventId>,
    ) -> Option<EventId> {
        if self.ties.is(by, on, flag::BROKEN) {
            return None;
        }
        self.ties.set(by, on, flag::BROKEN, true);
        self.ties.set(by, on, flag::EMBASSY | flag::EXPELLED, false);
        let event = scene.write(
            News::of(EventKind::RelationsBroken, by)
                .because(cause.map_or(Because::Of(Topic::Diplomacy), Because::Event))
                .because(Because::Abroad(on, Topic::Diplomacy))
                .about(Topic::Diplomacy)
                .with(EffectKind::Country, i64::from(on.0)),
        );
        scene.memory.note(Some(on), Topic::Diplomacy, event);
        self.ties.change(by, on, -200);
        self.ties.note(by, on, event);
        Some(event)
    }

    pub fn restore(&mut self, scene: &mut Scene<'_>, by: CountryId, on: CountryId) -> Option<EventId> {
        if !self.ties.is(by, on, flag::BROKEN) || self.ties.is(by, on, flag::WAR) {
            return None;
        }
        self.ties.set(by, on, flag::BROKEN | flag::EXPELLED, false);
        self.ties.set(by, on, flag::EMBASSY, true);
        let cause = self.ties.last(by, on).unwrap_or(EventId(0));
        let event = scene.write(
            News::of(EventKind::RelationsRestored, by)
                .because(Because::Event(cause))
                .because(Because::Of(Topic::Government))
                .about(Topic::Diplomacy)
                .with(EffectKind::Country, i64::from(on.0)),
        );
        self.ties.change(by, on, 90);
        self.ties.note(by, on, event);
        Some(event)
    }

    /// What was done in anger is undone when nobody argues any more.
    pub fn calm_down(&mut self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        let harsh: Vec<(CountryId, CountryId)> = (1..briefs.len())
            .flat_map(|high| (0..high).map(move |low| (CountryId(low as u32), CountryId(high as u32))))
            .filter(|&(low, high)| {
                self.ties.is(low, high, flag::HARSH | flag::EXPELLED | flag::TARIFF)
                    && !self.ties.is(low, high, flag::WAR)
            })
            .collect();
        for (low, high) in harsh {
            let arguing = self.disputes.iter().any(|one| {
                one.ended.is_none() && one.sides.contains(&low) && one.sides.contains(&high) && one.tension > 330
            });
            let tension = self.ties.tension[pair(low, high)];
            if arguing || tension > 300 {
                continue;
            }
            let mut random = scene.random(stream::DIPLOMACY, pair(low, high) as u32 | 1 << 22);
            for (by, on) in [(low, high), (high, low)] {
                // The player decides alone when to forgive.
                if !briefs[by.index()].mine && random.chance(1, 14) {
                    self.lift(scene, by, on);
                }
            }
            if random.chance(1, 20) {
                self.ties.set(low, high, flag::TARIFF | flag::EXPELLED, false);
            }
            let mine = briefs[low.index()].mine || briefs[high.index()].mine;
            if !mine && random.chance(1, 30) {
                let by = if briefs[low.index()].beliefs[3] >= briefs[high.index()].beliefs[3] { low } else { high };
                self.restore(scene, by, if by == low { high } else { low });
            }
        }
    }

    /// The open disagreement of two countries, if there is one.
    pub fn arguing(&self, a: CountryId, b: CountryId) -> Option<&Dispute> {
        self.disputes
            .iter()
            .find(|one| one.ended.is_none() && !one.is_inside() && one.sides.contains(&a) && one.sides.contains(&b))
    }
}

/// What a country wants the most, by what it lacks and who governs it.
pub fn goals_of(brief: &Brief, rules: &WorldRules, poor: bool, safe: bool) -> [u8; 2] {
    let score = |id: &str| match id {
        "energy" => (-brief.fuel).clamp(0, 90) * 2 + if poor { 20 } else { 0 },
        "sell" => 45 + brief.beliefs[0] / 2,
        "influence" => brief.power / 6 + brief.nature[0] / 2,
        "border" => (100 - brief.beliefs[3]) / 2 + if safe { 0 } else { 70 },
        "money" => (if poor { 95 } else { 30 }) + brief.beliefs[0] / 5,
        "peace" => brief.beliefs[3] / 2 + brief.nature[2] / 4 + if safe { 0 } else { 25 },
        "minerals" => (-brief.ore).clamp(0, 60) + brief.power / 20,
        "food" => (-brief.food).clamp(0, 90) + if brief.drought { 45 } else { 0 },
        _ => 0,
    };
    let mut scored: Vec<(i64, u8)> =
        rules.goals.iter().enumerate().map(|(at, goal)| (score(&goal.id), at as u8)).collect();
    scored.sort_unstable_by_key(|&(score, at)| (std::cmp::Reverse(score), at));
    [scored[0].1, scored[1].1]
}
