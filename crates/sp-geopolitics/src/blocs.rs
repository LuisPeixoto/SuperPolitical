//! The ten organizations: who is in, how each one decides and how little it can do without its members (GEO-05).

use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, EventId, EventKind, News, ONE, Topic, part, scale};
use sp_economy::{Area, Flow, Holder};
use sp_government::{Scene, View};

use crate::brief::Brief;
use crate::rules::{MotionKind, Organization, Voting, WorldRules, world_rules};
use crate::state::{Affairs, Bloc, Change, Mission, Motion, phase};

/// Something to propose: how much it is worth now, about which country and conflict, and what it comes from.
type Idea<'a> = (i64, &'a MotionKind, Option<CountryId>, Option<u32>, EventId);

/// Days between a proposal and its vote.
const DAYS: i32 = 32;
/// Motions that were counted are kept for this many days.
const KEPT: i32 = 900;

/// How a country sees something, from -100 to 100, and what it does: 1 yes, 0 abstains, -1 no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stand {
    pub points: i64,
    pub vote: i64,
}

fn standing(points: i64) -> Stand {
    Stand {
        points: points.clamp(-100, 100),
        vote: if points > 7 {
            1
        } else if points < -9 {
            -1
        } else {
            0
        },
    }
}

impl Affairs {
    pub fn found_blocs(scene: &View<'_>, rules: &WorldRules) -> Vec<Bloc> {
        rules
            .organizations
            .iter()
            .map(|one| {
                let members = one.first_members(scene.geography);
                let turn = i64::from(scene.seed.number() as u32 % 97) as usize;
                let chair = if members.is_empty() { CountryId(0) } else { members[turn % members.len()] };
                Bloc { number: one.number, members, money: 0, doubts: Vec::new(), chair }
            })
            .collect()
    }

    /// How a member stands on something that is being voted.
    pub fn stand(&self, briefs: &[Brief], motion: &Motion, kind: &MotionKind, country: CountryId) -> Stand {
        let brief = &briefs[country.index()];
        if country == motion.by {
            return standing(100);
        }
        let said = motion.said_by(country);
        if brief.mine && said > 0 {
            return standing([0, 100, 0, -100][usize::from(said.min(3))]);
        }
        let beliefs =
            brief.beliefs.iter().zip(kind.position).map(|(own, wanted)| (own - 50) * wanted).sum::<i64>() / 60;
        let friend = (self.ties.trust(country, motion.by) - 470) / 7;
        let mut points = 9 + beliefs + friend + i64::from(motion.softer) * 6;
        // Nobody votes against themselves, and it is hard to punish a friend.
        if let Some(about) = motion.about {
            let trust = self.ties.trust(country, about);
            match kind.id.as_str() {
                "sanctions" => {
                    points += if about == country { -200 } else { (430 - trust) / 5 };
                }
                "aid" | "loan" | "project" => points += if about == country { 120 } else { (trust - 460) / 12 + 6 },
                "case" => points += if about == country { -160 } else { (480 - trust) / 10 },
                "mission" | "statement" => {
                    points += 10;
                    let fights =
                        motion.conflict.and_then(|number| self.conflict(number)).and_then(|one| one.side_of(country));
                    if fights.is_some() {
                        points -= 70;
                    }
                }
                _ => {}
            }
        }
        match kind.id.as_str() {
            "climate" => points += if brief.fuel > 60 { -(brief.fuel.min(400) / 7) } else { 8 },
            "defence" => points += if brief.power > 250 { 8 } else { -4 },
            "tariff" | "trade" => points += (brief.food.max(brief.ore)).clamp(0, 60) / 5,
            "rules" => points -= if brief.recession { 22 } else { 0 },
            _ => {}
        }
        points +=
            motion.pushed.iter().filter(|(who, _)| *who == country).map(|(_, points)| i64::from(*points)).sum::<i64>();
        standing(points)
    }

    /// What each vote weighs: one, or what the rule of the organization says.
    pub fn weight_of(one: &Organization, briefs: &[Brief], country: CountryId) -> i64 {
        let brief = &briefs[country.index()];
        match one.rule {
            Voting::Weighted => (brief.product / 100_000_000_000).max(1),
            Voting::Qualified => (brief.people / 1000).max(1),
            Voting::TwoThirds | Voting::Consensus => 1,
        }
    }

    /// Counts a vote by the rule of the organization: yes, abstentions, no, whether it passes and who stopped it alone.
    pub fn count_motion(
        &self,
        scene: &View<'_>,
        briefs: &[Brief],
        motion: &Motion,
    ) -> ([i64; 3], bool, Option<CountryId>) {
        let rules = world_rules();
        let (Some(bloc), Some(one), Some(kind)) =
            (self.bloc(motion.bloc), rules.organization(motion.bloc), rules.motion(motion.kind))
        else {
            return ([0; 3], false, None);
        };
        let mut votes = [0; 3];
        let mut weights = [0; 3];
        let mut stopped = None;
        for &member in bloc.members.iter().filter(|member| briefs[member.index()].lived) {
            let stand = self.stand(briefs, motion, kind, member);
            let line = (1 - stand.vote) as usize;
            votes[line] += 1;
            weights[line] += Self::weight_of(one, briefs, member);
            let code = &scene.geography.country(member).code;
            let alone = one.rule == Voting::Consensus || (kind.force && one.veto.contains(code));
            // It takes more than a small doubt to stop everybody else.
            if stand.vote < 0 && alone && stand.points < -24 && stopped.is_none() {
                stopped = Some(member);
            }
        }
        let all: i64 = weights.iter().sum();
        let passes = match one.rule {
            // Two thirds of who votes yes or no.
            Voting::TwoThirds => votes[0] * 3 >= (votes[0] + votes[2]) * 2 && votes[0] > 0,
            Voting::Consensus => votes[0] > votes[1] && votes[0] > 0,
            // 55% of the countries with 65% of the people.
            Voting::Qualified => votes[0] * 100 >= votes.iter().sum::<i64>() * 55 && weights[0] * 100 >= all * 65,
            Voting::Weighted => weights[0] * 100 >= all * 70,
        };
        (votes, passes && stopped.is_none(), stopped)
    }

    /// How many votes a proposal needs.
    pub fn needed(&self, briefs: &[Brief], motion: &Motion) -> i64 {
        let Some(one) = world_rules().organization(motion.bloc) else { return 0 };
        let members = self
            .bloc(motion.bloc)
            .map_or(0, |bloc| bloc.members.iter().filter(|member| briefs[member.index()].lived).count() as i64);
        match one.rule {
            Voting::TwoThirds => members * 2 / 3 + 1,
            Voting::Consensus => members,
            Voting::Qualified => members * 55 / 100 + 1,
            Voting::Weighted => members * 7 / 10,
        }
    }

    /// Somebody brings something to a vote.
    #[expect(clippy::too_many_arguments, reason = "each one is a part of the proposal")]
    pub fn propose(
        &mut self,
        scene: &Scene<'_>,
        bloc: u8,
        kind: u8,
        by: CountryId,
        about: Option<CountryId>,
        conflict: Option<u32>,
        cause: EventId,
    ) -> Option<u32> {
        let one = world_rules().organization(bloc)?;
        let motion = world_rules().motion(kind)?;
        let member = self.bloc(bloc)?.members.binary_search(&by).is_ok();
        let again = self.motions.iter().any(|old| old.bloc == bloc && old.kind == kind && old.passed.is_none());
        if !member || again || !one.motions.contains(&motion.id) {
            return None;
        }
        let number = self.number();
        self.motions.push(Motion {
            number,
            bloc,
            kind,
            by,
            about,
            conflict,
            since: scene.day,
            due: scene.day.plus_days(DAYS),
            pushed: Vec::new(),
            softer: 0,
            said: Vec::new(),
            votes: [0; 3],
            passed: None,
            vetoed: None,
            event: cause,
        });
        Some(number)
    }

    /// Votes that end today.
    pub fn vote_motions(&mut self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        for at in 0..self.motions.len() {
            if self.motions[at].passed.is_some() || self.motions[at].due > scene.day {
                continue;
            }
            let (votes, passes, vetoed) = self.count_motion(&scene.view(), briefs, &self.motions[at]);
            let motion = &mut self.motions[at];
            (motion.votes, motion.passed, motion.vetoed) = (votes, Some(passes), vetoed);
            let (kind, bloc, by, about, cause) = (motion.kind, motion.bloc, motion.by, motion.about, motion.event);
            let what = if passes { EventKind::ResolutionPassed } else { EventKind::ResolutionRejected };
            let mut news = News::of(what, by)
                .because(Because::Event(cause))
                .because(Because::Of(Topic::Diplomacy))
                .with(EffectKind::Organization, i64::from(bloc))
                .with(EffectKind::Motion, i64::from(kind))
                .with(EffectKind::Yes, votes[0])
                .with(EffectKind::No, votes[2]);
            if let Some(about) = about {
                news = news.with(EffectKind::Country, i64::from(about.0));
            }
            let event = scene.write(news);
            self.motions[at].event = event;
            if passes {
                self.carry_out(scene, briefs, at, event);
            }
        }
        let old = scene.day.plus_days(-KEPT);
        self.motions.retain(|motion| motion.passed.is_none() || motion.due > old);
    }

    /// What a decision changes. An organization has only what its members give it.
    fn carry_out(&mut self, scene: &mut Scene<'_>, briefs: &[Brief], at: usize, event: EventId) {
        let motion = self.motions[at].clone();
        let Some(kind) = world_rules().motion(motion.kind) else { return };
        let members = self.bloc(motion.bloc).map(|bloc| bloc.members.clone()).unwrap_or_default();
        match kind.id.as_str() {
            "statement" => {
                if let Some(conflict) =
                    motion.conflict.and_then(|number| self.conflicts.iter_mut().find(|one| one.number == number))
                {
                    conflict.talks += 90;
                }
            }
            "mission" => {
                if let Some(number) = motion.conflict {
                    self.send_mission(scene, briefs, motion.bloc, number, event);
                }
            }
            "sanctions" => {
                let Some(on) = motion.about else { return };
                for member in members {
                    let brief = &briefs[member.index()];
                    // Who voted against it does not do it, and the player decides alone.
                    let does = member != on && !brief.mine && self.stand(briefs, &motion, kind, member).vote > 0;
                    if does && brief.lived && brief.product > briefs[on.index()].product / 60 {
                        let at = crate::ties::side(member, on);
                        self.ties.set(member, on, crate::ties::flag::SANCTION[at], true);
                        self.ties.change(member, on, -40);
                    }
                }
                scene.memory.note(Some(on), Topic::Trade, event);
            }
            "aid" | "loan" | "project" | "bank" => {
                let Some(to) = motion.about else { return };
                let amount = part(briefs[to.index()].product, if kind.id == "loan" { 11_000 } else { 4_000 });
                self.give_from_bloc(scene, motion.bloc, to, amount, event);
                if kind.id == "loan" {
                    let nation = &mut scene.economy.nations[to.index()];
                    nation.confidence = (nation.confidence + 45_000).min(1_200_000);
                }
            }
            "climate" => {
                for member in
                    members.iter().filter(|member| briefs[member.index()].lived && !briefs[member.index()].mine)
                {
                    let choice = &mut self.postures[member.index()].energy.choices;
                    choice[1] = (choice[1] + 60).min(1000);
                    choice[2] = (choice[2] + 40).min(1000);
                }
            }
            "defence" => {
                for member in members.iter().filter(|member| briefs[member.index()].lived) {
                    let nation = &mut scene.economy.nations[member.index()];
                    let more = nation.areas[Area::Defence.index()] / 25;
                    nation.areas[Area::Defence.index()] += more;
                }
            }
            "exercise" => {
                for member in &members {
                    for ready in &mut self.postures[member.index()].forces.ready {
                        *ready = (*ready + 18).min(960);
                    }
                }
            }
            "tariff" | "trade" | "rules" => {
                for (at, &one) in members.iter().enumerate() {
                    for &other in &members[at + 1..] {
                        self.ties.change(one, other, 6);
                    }
                    let nation = &mut scene.economy.nations[one.index()];
                    if nation.active {
                        nation.confidence = (nation.confidence + 4_000).min(1_200_000);
                    }
                }
            }
            "case" => {
                if let Some(on) = motion.about {
                    self.ties.change(motion.by, on, 25);
                    if let Some(dispute) = self.disputes.iter_mut().find(|one| {
                        one.ended.is_none()
                            && one.kind == 4
                            && one.sides.contains(&on)
                            && one.sides.contains(&motion.by)
                    }) {
                        dispute.tension -= 160;
                        dispute.link(event);
                    }
                }
            }
            _ => {}
        }
    }

    /// Money that members put together goes to one country. Who gives it loses it.
    pub fn give_from_bloc(&mut self, scene: &mut Scene<'_>, bloc: u8, to: CountryId, amount: i64, cause: EventId) {
        let Some(line) = self.blocs.iter_mut().find(|one| one.number == bloc) else { return };
        let given = amount.min(line.money).max(0);
        if given < 100_000 {
            return;
        }
        line.money -= given;
        // Each member pays its part now, by the size of its economy. No money waits outside the accounts of the world.
        let payers: Vec<CountryId> =
            line.members.iter().copied().filter(|&id| id != to && scene.economy.nations[id.index()].active).collect();
        let sizes: Vec<u64> = payers
            .iter()
            .map(|id| {
                let nation = &scene.economy.nations[id.index()];
                (scale(nation.year(), ONE, nation.worth.max(1)) / 100_000_000).max(1) as u64
            })
            .collect();
        if payers.is_empty() {
            return;
        }
        for (id, paid) in payers.iter().zip(sp_core::apportion(given as u64, &sizes)) {
            let nation = &mut scene.economy.nations[id.index()];
            nation.book.from_abroad(Flow::Support, Holder::Nation, -(paid as i64), -part(paid as i64, nation.worth));
        }
        let nation = &mut scene.economy.nations[to.index()];
        nation.book.from_abroad(Flow::Support, Holder::Nation, given, part(given, nation.worth));
        // What is given is spent on the people who need it.
        scene.write(
            News::of(EventKind::AidSent, to)
                .because(Because::Event(cause))
                .about(Topic::Budget)
                .with(EffectKind::Organization, i64::from(bloc))
                .with(EffectKind::Cents, given),
        );
    }

    /// What members promised for a year, in January. It is paid when something is decided, and what nobody used for five years is forgotten.
    pub fn renew_quotas(&mut self, briefs: &[Brief]) {
        let rules = world_rules();
        for bloc in &mut self.blocs {
            let Some(one) = rules.organization(bloc.number) else { continue };
            let year: i64 = bloc.members.iter().map(|member| quota(one, &briefs[member.index()])).sum();
            bloc.money = (bloc.money + year).min(year * 5);
        }
    }

    /// What an organization would talk about this month, by what happens in the world.
    pub fn plan_motions(&mut self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        let rules = world_rules();
        for one in &rules.organizations {
            let Some(bloc) = self.bloc(one.number) else { continue };
            let members: Vec<CountryId> = bloc
                .members
                .iter()
                .copied()
                .filter(|id| briefs[id.index()].lived && !briefs[id.index()].mine)
                .collect();
            if members.is_empty() || self.motions.iter().any(|old| old.bloc == one.number && old.passed.is_none()) {
                continue;
            }
            let mut random = scene.random(stream::ORGANIZATIONS, u32::from(one.number));
            if !random.chance(1, 4) {
                continue;
            }
            // Whoever is strong or open to the world speaks first.
            let weights: Vec<u64> = members
                .iter()
                .map(|id| (20 + briefs[id.index()].power / 5 + briefs[id.index()].beliefs[3]) as u64)
                .collect();
            let Some(by) = sp_government::parliament::pick(&weights, &mut random).map(|at| members[at]) else {
                continue;
            };
            let inside =
                |id: CountryId| self.bloc(one.number).is_some_and(|bloc| bloc.members.binary_search(&id).is_ok());
            // The worst conflict that nobody answered yet.
            let fight = self
                .conflicts
                .iter()
                .filter(|conflict| {
                    conflict.phase == phase::ACTIVE && inside(conflict.place) && !conflict.fronts.is_empty()
                })
                .max_by_key(|conflict| {
                    (conflict.all_dead() / (1 + i64::from(conflict.mission.is_some()) * 20), conflict.number)
                });
            let broke = members
                .iter()
                .copied()
                .filter(|id| briefs[id.index()].recession || scene.economy.nations[id.index()].notch > 14)
                .max_by_key(|id| (scene.economy.nations[id.index()].notch, std::cmp::Reverse(id.0)));
            let poor = members.iter().copied().min_by_key(|id| {
                let brief = &briefs[id.index()];
                (brief.product / brief.people.max(1) / 20_000 + i64::from(random.below(8)), id.0)
            });
            let choice = |id: &String| -> Option<Idea<'_>> {
                let kind = rules.motions.iter().find(|kind| kind.id == *id)?;
                // What was just voted waits for some years.
                let lately =
                    self.motions.iter().filter(|old| old.bloc == one.number && old.kind == kind.number).count() as i64;
                let luck = i64::from(random_of(scene, one.number, kind.number)) - lately * 45;
                let mood = scene.memory.of(Some(by), Topic::Diplomacy);
                // Without somebody in trouble, the same subject comes back only after some years.
                let general =
                    !matches!(id.as_str(), "statement" | "mission" | "aid" | "sanctions" | "loan" | "project" | "case");
                if general && lately > 0 {
                    return None;
                }
                Some(match id.as_str() {
                    "statement" | "mission" | "aid" => {
                        let fight = fight?;
                        if id == "mission" && (fight.mission.is_some() || fight.all_dead() < 1_500) {
                            return None;
                        }
                        (80 + luck, kind, Some(fight.place), Some(fight.number), fight.event)
                    }
                    "sanctions" => {
                        let fight = fight.filter(|fight| fight.sides[1].is_some())?;
                        (70 + luck, kind, fight.sides[0], Some(fight.number), fight.event)
                    }
                    "loan" => (75 + luck, kind, Some(broke?), None, scene.memory.of(broke, Topic::Production)),
                    "project" => (50 + luck, kind, Some(poor?), None, scene.memory.of(poor, Topic::Works)),
                    "case" => {
                        let dispute = self.disputes.iter().find(|dispute| {
                            dispute.ended.is_none()
                                && dispute.kind == 4
                                && dispute.sides.iter().all(|&side| inside(side))
                        })?;
                        (80 + luck, kind, Some(dispute.sides[1]), None, *dispute.chain.last()?)
                    }
                    "bank" => (45 + luck, kind, poor, None, mood),
                    _ => (40 + luck, kind, None, None, mood),
                })
            };
            let best = one.motions.iter().filter_map(choice).max_by_key(|&(score, kind, ..)| (score, kind.number));
            if let Some((_, kind, about, conflict, cause)) = best {
                // Only somebody of the dispute can bring its case.
                let by = match (kind.id.as_str(), about) {
                    ("case", Some(on)) => self
                        .disputes
                        .iter()
                        .find(|dispute| dispute.ended.is_none() && dispute.kind == 4 && dispute.sides[1] == on)
                        .map_or(by, |dispute| dispute.sides[0]),
                    _ => by,
                };
                self.propose(scene, one.number, kind.number, by, about, conflict, cause);
            }
        }
    }

    /// Who wants to enter and who wants to leave. It takes many months of the same will, so no draw decides it alone (MUN-06).
    pub fn move_members(&mut self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        let rules = world_rules();
        for one in &rules.organizations {
            // Groups of almost everybody do not change here.
            if one.bond < 5 || one.id == "un" {
                continue;
            }
            let Some(at) = self.blocs.iter().position(|bloc| bloc.number == one.number) else { continue };
            let members = self.blocs[at].members.clone();
            if members.len() < 3 {
                continue;
            }
            let mut continents: Vec<(&str, usize)> = Vec::new();
            for member in &members {
                let continent = scene.geography.country(*member).continent.as_str();
                match continents.iter_mut().find(|(name, _)| *name == continent) {
                    Some(line) => line.1 += 1,
                    None => continents.push((continent, 1)),
                }
            }
            let anywhere = one.id == "brics";
            let local = |id: CountryId| {
                let own = scene.geography.country(id).continent.as_str();
                anywhere || continents.iter().any(|(name, count)| *name == own && *count * 4 >= members.len())
            };
            let average = |ties: &crate::ties::Ties, id: CountryId| {
                let others = members.iter().filter(|&&other| other != id && briefs[other.index()].lived);
                let (sum, count) = others.fold((0, 0), |sum, &other| (sum.0 + ties.trust(id, other), sum.1 + 1));
                if count == 0 { 500 } else { sum / count }
            };
            let mut doubts = std::mem::take(&mut self.blocs[at].doubts);
            let mut moved: Vec<(CountryId, bool)> = Vec::new();
            for id in scene.geography.country_ids() {
                let brief = &briefs[id.index()];
                if !brief.lived || scene.geography.country(id).standing != sp_geo::Standing::Sovereign {
                    continue;
                }
                let inside = members.binary_search(&id).is_ok();
                if brief.mine || (!inside && !local(id)) {
                    continue;
                }
                let trust = average(&self.ties, id);
                let wants = if inside {
                    trust < 445 && brief.beliefs[3] < 34
                } else {
                    trust > 505 && brief.beliefs[3] > 62 && (!anywhere || brief.product > 15_000_000_000_000)
                };
                match (doubts.iter_mut().find(|(who, _)| *who == id), wants) {
                    (Some(line), true) => line.1 = line.1.saturating_add(1),
                    (Some(line), false) => line.1 = line.1.saturating_sub(2),
                    (None, true) => doubts.push((id, 1)),
                    (None, false) => {}
                }
                if doubts.iter().any(|&(who, months)| who == id && months >= 30) {
                    moved.push((id, !inside));
                }
            }
            doubts.retain(|&(who, months)| months > 0 && !moved.iter().any(|(id, _)| *id == who));
            self.blocs[at].doubts = doubts;
            for (id, joins) in moved {
                self.move_member(scene, one.number, id, joins);
            }
        }
    }

    /// Who belongs to an organization when a world begins, when it is not as today. Nobody is an organization that does not exist yet.
    pub fn set_members(&mut self, bloc: u8, mut members: Vec<CountryId>) {
        members.sort_unstable();
        members.dedup();
        if let Some(line) = self.blocs.iter_mut().find(|one| one.number == bloc) {
            line.chair = members.first().copied().unwrap_or(line.chair);
            (line.members, line.doubts) = (members, Vec::new());
        }
    }

    pub fn move_member(&mut self, scene: &mut Scene<'_>, bloc: u8, id: CountryId, joins: bool) -> Option<EventId> {
        let line = self.blocs.iter_mut().find(|one| one.number == bloc)?;
        match (line.members.binary_search(&id), joins) {
            (Err(place), true) => line.members.insert(place, id),
            (Ok(place), false) => {
                line.members.remove(place);
            }
            _ => return None,
        }
        let members = line.members.clone();
        let event = scene.write(
            News::of(if joins { EventKind::BlocJoined } else { EventKind::BlocLeft }, id)
                .because(Because::Of(Topic::Diplomacy))
                .because(Because::Of(Topic::Government))
                .about(Topic::Diplomacy)
                .about(Topic::Trade)
                .with(EffectKind::Organization, i64::from(bloc)),
        );
        for other in members {
            self.ties.change(id, other, if joins { 25 } else { -60 });
        }
        self.changes.push(Change {
            kind: 2,
            country: id,
            what: u32::from(bloc),
            before: u32::from(!joins),
            day: scene.day,
            event,
        });
        Some(event)
    }

    /// Troops of who voted for it go to separate who fights (DEF-09).
    pub fn send_mission(
        &mut self,
        scene: &mut Scene<'_>,
        briefs: &[Brief],
        bloc: u8,
        conflict: u32,
        cause: EventId,
    ) -> Option<u32> {
        let members = self.bloc(bloc)?.members.clone();
        let place = self.conflict(conflict).filter(|one| one.is_open())?.place;
        if self.missions.iter().any(|one| one.conflict == conflict && one.ended.is_none()) {
            return None;
        }
        let mut able: Vec<(i64, CountryId)> = members
            .into_iter()
            .filter(|&id| {
                let brief = &briefs[id.index()];
                brief.lived
                    && !brief.mine
                    && id != place
                    && brief.beliefs[3] > 38
                    && self.conflicts_of(id).next().is_none()
            })
            .map(|id| {
                let mut random = scene.random(stream::ORGANIZATIONS, id.0 | 1 << 20);
                (self.postures[id.index()].forces.all().min(400_000) / 1_000 + i64::from(random.below(400)), id)
            })
            .collect();
        able.sort_unstable_by_key(|&(score, id)| (std::cmp::Reverse(score), id.0));
        let troops: Vec<(CountryId, i64)> = able
            .into_iter()
            .take(12)
            .map(|(_, id)| {
                let all = self.postures[id.index()].forces.all();
                (id, (all / 120).clamp(60, 1_800) / 10 * 10)
            })
            .collect();
        let people: i64 = troops.iter().map(|(_, people)| people).sum();
        if people < 400 {
            return None;
        }
        let event = scene.write(
            News::of(EventKind::MissionBegan, place)
                .because(Because::Event(cause))
                .about(Topic::War)
                .with(EffectKind::Organization, i64::from(bloc))
                .with(EffectKind::People, people),
        );
        let number = self.number();
        self.missions.push(Mission {
            number,
            bloc,
            conflict,
            place,
            troops,
            since: scene.day,
            until: scene.day.plus_days(548),
            // About four thousand dollars a month for each one.
            monthly: people * 400_000,
            dead: 0,
            hold: (people / 20).clamp(60, 480),
            ended: None,
            event,
        });
        if let Some(one) = self.conflicts.iter_mut().find(|one| one.number == conflict) {
            one.mission = Some(number);
        }
        Some(number)
    }

    /// A month of the missions: what they cost, who they lose and when they come home.
    pub fn move_missions(&mut self, scene: &mut Scene<'_>) {
        for at in 0..self.missions.len() {
            if self.missions[at].ended.is_some() {
                continue;
            }
            let number = self.missions[at].conflict;
            let ended = self.conflict(number).and_then(|one| one.ended);
            let mission = &mut self.missions[at];
            let people: i64 = mission.troops.iter().map(|(_, people)| people).sum();
            for &(country, sent) in &mission.troops {
                let nation = &mut scene.economy.nations[country.index()];
                let dollars = scale(mission.monthly, sent, people.max(1));
                if nation.active {
                    // It is paid to the people who live there, and spent there.
                    nation.book.from_abroad(Flow::Support, Holder::Nation, -dollars, -part(dollars, nation.worth));
                    let there = &mut scene.economy.nations[mission.place.index()];
                    there.book.from_abroad(Flow::Support, Holder::Companies, dollars, part(dollars, there.worth));
                }
            }
            let mut random = scene.random(stream::CONFLICTS, mission.number | 1 << 20);
            if ended.is_none() {
                mission.dead += i64::from(random.below((people / 260).max(1) as u32 + 1));
            }
            // It stays for some months after the end.
            let over = ended.is_some_and(|day| scene.day.days() - day.days() > 240) || mission.until <= scene.day;
            if over {
                if ended.is_none() && random.chance(2, 3) {
                    mission.until = scene.day.plus_days(365);
                    continue;
                }
                mission.ended = Some(scene.day);
                let (place, event, dead, bloc) = (mission.place, mission.event, mission.dead, mission.bloc);
                scene.write(
                    News::of(EventKind::MissionEnded, place)
                        .because(Because::Event(event))
                        .because(Because::Of(Topic::War))
                        .with(EffectKind::Organization, i64::from(bloc))
                        .with(EffectKind::Dead, dead)
                        .with(EffectKind::Worked, i64::from(ended.is_some())),
                );
                if let Some(one) = self.conflicts.iter_mut().find(|one| one.number == number) {
                    one.mission = None;
                }
            }
        }
    }
}

fn random_of(scene: &Scene<'_>, bloc: u8, kind: u8) -> u32 {
    scene.random(stream::ORGANIZATIONS, u32::from(bloc) << 8 | u32::from(kind) | 1 << 24).below(60)
}

/// What a member puts in an organization in a year, in cents of dollar.
pub fn quota(one: &Organization, brief: &Brief) -> i64 {
    part(brief.product, one.fee)
}

/// The influence of a country in an organization, from 0 to 100: how much its vote weighs, who trusts it and whether it is inside.
pub fn influence(affairs: &Affairs, one: &Organization, briefs: &[Brief], country: CountryId) -> i64 {
    let Some(bloc) = affairs.bloc(one.number) else { return 0 };
    let others: Vec<CountryId> =
        bloc.members.iter().copied().filter(|&id| id != country && briefs[id.index()].lived).collect();
    if others.is_empty() {
        return 0;
    }
    let trust = others.iter().map(|&id| affairs.ties.trust(country, id)).sum::<i64>() / others.len() as i64;
    let own = Affairs::weight_of(one, briefs, country);
    let all: i64 = others.iter().map(|&id| Affairs::weight_of(one, briefs, id)).sum::<i64>() + own;
    let share = own * ONE / all.max(1);
    let inside = bloc.members.binary_search(&country).is_ok();
    let chair = i64::from(bloc.chair == country) * 8;
    let weight = (share / 5_000).min(30);
    ((trust - 330) / 4 + weight + chair + briefs[country.index()].power / 40 - if inside { 0 } else { 25 }).clamp(1, 99)
}
