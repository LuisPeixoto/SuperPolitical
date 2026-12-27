//! Investigations, trials, inquiries of a parliament and the vote that ends a government (LEI-07, LEI-10, LEI-11, LEI-14).

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventId, EventKind, News, PersonId, Place, Topic, codec, ratio, scale,
};
use sp_elections::career::FallKind;

use crate::acts::{Act, NO_BODY, rank, topic_of};
use crate::rules::{institution_rules, watcher};
use crate::{Duty, Hands, Institutions};

pub mod stage {
    pub const COMPLAINT: u8 = 0;
    pub const INQUIRY: u8 = 1;
    pub const EVIDENCE: u8 = 2;
    pub const CHARGE: u8 = 3;
    pub const TRIAL: u8 = 4;
    pub const APPEAL: u8 = 5;
    pub const COUNT: u8 = 6;
}

pub mod outcome {
    pub const OPEN: u8 = 0;
    pub const ARCHIVED: u8 = 1;
    pub const ACQUITTED: u8 = 2;
    pub const CONVICTED: u8 = 3;
}

/// Years without running for an office after being condemned.
pub const BARRED: i32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub kind: u8,
    /// From 0 to 100.
    pub strength: u8,
    pub day: Date,
}

codec!(Evidence { kind, strength, day });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub number: u32,
    pub act: Act,
    /// Who began it.
    pub by: u8,
    /// Where the person was when it began, by `acts::rank`.
    pub rank: u8,
    pub stage: u8,
    pub opened: Date,
    pub due: Date,
    pub evidence: Vec<Evidence>,
    pub outcome: u8,
    pub closed: Option<Date>,
    /// Years of prison and money to give back, when it ended in that.
    pub years: u8,
    pub fine: i64,
    /// What the player did about it: 0 nothing, 1 cooperated, 2 defended in public, 3 tried to stop it, 4 was found trying.
    pub stance: u8,
    /// The last event of the case, where the next one comes from.
    pub event: EventId,
}

codec!(Case { number, act, by, rank, stage, opened, due, evidence, outcome, closed, years, fine, stance, event });

impl Case {
    /// How strong everything together is, from 0 to 100.
    pub fn strength(&self) -> i64 {
        let doubt =
            self.evidence.iter().fold(1_000_000_i64, |doubt, one| doubt * (100 - i64::from(one.strength)) / 100);
        (1_000_000 - doubt) / 10_000
    }

    pub fn is_open(&self) -> bool {
        self.outcome == outcome::OPEN
    }

    /// Years of prison it can bring, the least and the most.
    pub fn sentence(&self) -> (i64, i64) {
        let heavy = institution_rules().practices[usize::from(self.act.kind)].size.min(18);
        (1 + heavy / 6, 4 + heavy / 2)
    }

    /// How bad it can get, from 0 to 2.
    pub fn danger(&self) -> u8 {
        let weight = self.strength() + i64::from(self.stage) * 9 + if self.rank < 2 { 12 } else { 0 };
        u8::from(weight > 50) + u8::from(weight > 85)
    }
}

/// A parliament that thinks of ending a government.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Impeachment {
    pub country: CountryId,
    pub asked: Date,
    pub vote: Date,
    /// How many times it was asked for in this government.
    pub requests: u16,
    pub event: EventId,
}

codec!(Impeachment { country, asked, vote, requests, event });

/// The last vote about the end of a government: for it, undecided and against it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voted {
    pub country: CountryId,
    pub votes: [i64; 3],
    pub event: EventId,
}

codec!(Voted { country, votes, event });

/// An inquiry of a parliament: which case it looks at and until when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inquiry {
    pub country: CountryId,
    pub case: u32,
    pub until: Date,
    pub event: EventId,
}

codec!(Inquiry { country, case, until, event });

/// The parliament today if it voted for the end of the government: for it, undecided and against it, in the lower house (0) or in the upper one (1).
pub fn count(hands: &sp_government::state::Government, house: usize, shame: i64, approval: i64) -> [i64; 3] {
    let mut votes = [0; 3];
    for (at, (party, &seats)) in hands.parliament.parties.iter().zip(&hands.parliament.seats[house]).enumerate() {
        let seats = i64::from(seats);
        if Some(at as u8) == hands.head {
            votes[2] += seats;
            continue;
        }
        // Friends hold while it is worth it. Shame and empty streets change that.
        let hold = party.bond / 10 + if party.inside { 34 } else { 0 } + (approval / 10_000 - 38) - shame;
        let against = scale(seats, (118 - hold * 2).clamp(0, 100), 100);
        let with = scale(seats, (hold * 2 - 82).clamp(0, 100), 100).min(seats - against);
        votes[0] += against;
        votes[2] += with;
        votes[1] += seats - against - with;
    }
    votes
}

/// Votes that end a government: two thirds where people choose who governs, and half where the parliament does.
pub fn needed(presidential: bool, members: i64) -> i64 {
    if presidential { (members * 2 + 2) / 3 } else { members / 2 + 1 }
}

impl Institutions {
    /// How much the open cases weigh on a government, from 0 to about 60.
    pub fn shame(&self, hands: &Hands<'_, '_>, country: CountryId) -> i64 {
        let head = hands.scene.head(country);
        self.cases
            .iter()
            .filter(|case| case.act.country == country && (case.is_open() || case.outcome == outcome::CONVICTED))
            .filter(|case| hands.scene.day.days() - case.closed.unwrap_or(hands.scene.day).days() < 400)
            .map(|case| {
                let own = Some(case.act.person) == head;
                let weight = i64::from(case.stage) * 3 + case.strength() / 12;
                if own {
                    weight * 2
                } else if case.rank == 1 {
                    weight / 3
                } else {
                    weight / 8
                }
            })
            .sum::<i64>()
            .min(60)
    }

    /// Somebody found it. It is news when a newspaper did, and a case anyway.
    pub fn discover(&mut self, hands: &mut Hands<'_, '_>, act: Act, by: u8, outlet: Option<(u8, Option<PersonId>)>) {
        let country = act.country;
        let place = rank(hands, country, act.person);
        let mut cause = act.cause;
        if by == watcher::PRESS {
            let mut news = News::of(EventKind::ScandalBroke, country)
                .because(Because::Event(act.cause))
                .because(Because::Of(topic_of(&act)))
                .about(Topic::Press)
                .about(Topic::Justice)
                .person(act.person)
                .with(EffectKind::Practice, act.kind.into())
                .with(EffectKind::Cents, hands.dollars(country, act.amount));
            if act.body != NO_BODY {
                news = news.with(EffectKind::Body, act.body.into());
            }
            if let Some((name, reporter)) = outlet {
                news = news.with(EffectKind::Outlet, name.into());
                if let Some(reporter) = reporter {
                    news = news.person(reporter);
                }
            }
            cause = hands.scene.write(news);
            self.hurt(hands, country, act.person, place, 10);
        }
        let mut random = hands.scene.random(stream::CASES, act.number);
        let rule = &institution_rules().practices[usize::from(act.kind)];
        let mut news = News::of(EventKind::CaseOpened, country)
            .because(Because::Event(cause))
            .because(Because::Of(topic_of(&act)))
            .about(Topic::Justice)
            .person(act.person)
            .with(EffectKind::Practice, act.kind.into())
            .with(EffectKind::Watcher, i64::from(if by == watcher::PRESS { watcher::PROSECUTORS } else { by }))
            .with(EffectKind::Cents, hands.dollars(country, act.amount));
        if act.body != NO_BODY {
            news = news.with(EffectKind::Body, act.body.into());
        }
        if let Some(company) = act.company {
            news = news.with(EffectKind::Company, company.into());
        }
        let event = hands.scene.write(news);
        let first = Evidence {
            kind: random.below(institution_rules().evidence.len() as u32) as u8,
            strength: (act.trail / 14 + i64::from(random.below(22)) - 8).clamp(8, 80) as u8,
            day: hands.scene.day,
        };
        self.hurt(hands, country, act.person, place, 4 + rule.size / 5);
        self.next += 1;
        self.cases.push(Case {
            number: self.next,
            act,
            by,
            rank: place,
            stage: stage::COMPLAINT,
            opened: hands.scene.day,
            due: hands.scene.day.plus_days(15 + random.below(40) as i32),
            evidence: vec![first],
            outcome: outcome::OPEN,
            closed: None,
            years: 0,
            fine: 0,
            stance: 0,
            event,
        });
    }

    /// What people and allies think of a government after something like this. It hurts more the closer it is to the head.
    pub fn hurt(&self, hands: &mut Hands<'_, '_>, country: CountryId, person: PersonId, rank: u8, points: i64) {
        let close = [100, 45, 14, 5, 8, 4][usize::from(rank.min(5))];
        let points = points * close / 100;
        let government = &mut hands.governments.nations[country.index()];
        government.trust = (government.trust - points * 2).max(-150);
        government.said = government.said.map(|said| (said - points).max(-150));
        let party = government.ministries.iter().find(|one| one.minister == person).and_then(|one| one.party);
        for (at, party_of) in government.parliament.parties.iter_mut().enumerate() {
            if rank == 0 && Some(at as u8) != government.head {
                party_of.bond = (party_of.bond - points * 2).max(10);
            } else if party == Some(at as u8) && Some(at as u8) != government.head {
                party_of.bond = (party_of.bond - points).max(10);
            }
        }
        let climate = &mut hands.scene.society.climates[country.index()];
        climate.trust = (climate.trust - points / 2).max(20);
        // Who is known for something bad is known by everybody.
        if hands.is_me(person)
            && let Some(career) = &mut hands.elections.career
        {
            for opinion in &mut career.opinion {
                *opinion = opinion.saturating_sub((points / 2) as _);
            }
        }
    }

    /// A day of every case that has something to do today.
    pub fn move_cases(&mut self, hands: &mut Hands<'_, '_>) {
        for at in 0..self.cases.len() {
            if self.cases[at].is_open() && self.cases[at].due <= hands.scene.day {
                self.step_case(hands, at);
            }
        }
        // Closed cases are remembered for some years.
        let today = hands.scene.day;
        self.cases.retain(|case| case.closed.is_none_or(|day| today < day.plus_years(6)));
        self.inquiries.retain(|one| one.until > today);
    }

    fn step_case(&mut self, hands: &mut Hands<'_, '_>, at: usize) {
        let country = self.cases[at].act.country;
        let courts = self.courts_of(country);
        let (independence, speed) = (courts.independence, courts.speed);
        let looking = self.inquiries.iter().any(|one| one.country == country && one.case == self.cases[at].number);
        let today = hands.scene.day;
        let case = &mut self.cases[at];
        let mut random = hands.scene.random(stream::CASES, case.number | 1 << 28);
        // A hundred days with half of the speed, and less with a parliament that looks at it.
        let wait = |random: &mut sp_core::Random, days: i64| {
            let days = days * 100 / (40 + speed + if looking { 40 } else { 0 });
            today.plus_days((days + i64::from(random.below(days.max(2) as u32 / 2 + 1))) as i32)
        };
        if !hands.scene.people.is_alive(case.act.person) {
            (case.outcome, case.closed) = (outcome::ARCHIVED, Some(today));
            return;
        }
        match case.stage {
            stage::COMPLAINT => {
                case.stage = stage::INQUIRY;
                case.due = wait(&mut random, 60);
            }
            stage::INQUIRY | stage::EVIDENCE => {
                let good = case.act.trail / 12 + independence / 4 + if looking { 12 } else { 0 }
                    - if case.stance == 3 { 18 } else { 0 }
                    + if case.stance == 1 { 10 } else { 0 };
                let more = random.chance((good + 22).clamp(10, 92) as u32, 100);
                if more {
                    let one = Evidence {
                        kind: random.below(institution_rules().evidence.len() as u32) as u8,
                        strength: (good * 6 / 10 + i64::from(random.below(34)) - 8).clamp(6, 92) as u8,
                        day: today,
                    };
                    case.evidence.push(one);
                    let news = News::of(EventKind::EvidenceFound, country)
                        .because(Because::Event(case.event))
                        .about(Topic::Justice)
                        .person(case.act.person)
                        .with(EffectKind::Practice, case.act.kind.into())
                        .with(EffectKind::Evidence, one.kind.into())
                        .with(EffectKind::Score, one.strength.into());
                    case.event = hands.scene.write(news);
                }
                let (strength, months) = (case.strength(), (today.days() - case.opened.days()) / 30);
                // It is harder to accuse who names the judges.
                let bar = 62 + if case.rank == 0 { (70 - independence).max(0) / 2 } else { 0 };
                if strength >= bar {
                    self.charge(hands, at);
                } else if months > 20 || (!more && strength < 24 && months > 5) {
                    self.close_case(hands, at, outcome::ARCHIVED);
                } else {
                    case.stage = stage::EVIDENCE;
                    case.due = wait(&mut random, 55);
                }
            }
            stage::CHARGE => {
                case.stage = stage::TRIAL;
                case.due = wait(&mut random, 130);
            }
            stage::TRIAL => {
                let chance = (case.strength() * 9 / 10 + independence / 10 - 12).clamp(8, 95);
                if random.chance(chance as u32, 100) {
                    let (least, most) = case.sentence();
                    case.years = (least + i64::from(random.below((most - least + 1) as u32))) as u8;
                    case.fine = case.act.amount / 2 + case.act.amount / 100 * i64::from(random.below(60));
                    case.stage = stage::APPEAL;
                    case.due = wait(&mut random, 150);
                    let news = News::of(EventKind::CaseDecided, country)
                        .because(Because::Event(case.event))
                        .about(Topic::Justice)
                        .person(case.act.person)
                        .with(EffectKind::Practice, case.act.kind.into())
                        .with(EffectKind::Worked, 1)
                        .with(EffectKind::Years, case.years.into())
                        .with(EffectKind::Cents, hands.dollars(country, case.fine))
                        .with(EffectKind::Level, 1);
                    case.event = hands.scene.write(news);
                    let (person, place) = (case.act.person, case.rank);
                    self.hurt(hands, country, person, place, 12);
                } else {
                    self.close_case(hands, at, outcome::ACQUITTED);
                }
            }
            _ => {
                // The second court agrees most of the times, and what is weak falls there.
                let chance = (58 + case.strength() * 4 / 10).clamp(40, 96);
                let holds = random.chance(chance as u32, 100);
                self.close_case(hands, at, if holds { outcome::CONVICTED } else { outcome::ACQUITTED });
            }
        }
    }

    /// A court accepts to judge somebody. Ministers leave, most of the times.
    fn charge(&mut self, hands: &mut Hands<'_, '_>, at: usize) {
        let case = &mut self.cases[at];
        let (country, person) = (case.act.country, case.act.person);
        let mut random = hands.scene.random(stream::CASES, case.number | 1 << 27);
        case.stage = stage::CHARGE;
        case.due = hands.scene.day.plus_days(20 + random.below(50) as i32);
        let news = News::of(EventKind::Charged, country)
            .because(Because::Event(case.event))
            .about(Topic::Justice)
            .about(Topic::Government)
            .person(person)
            .with(EffectKind::Practice, case.act.kind.into())
            .with(EffectKind::Score, case.strength());
        case.event = hands.scene.write(news);
        let (event, place) = (case.event, case.rank);
        self.hurt(hands, country, person, place, 12);
        let government = &mut hands.governments.nations[country.index()];
        if let Some(post) = government.ministries.iter().position(|one| one.minister == person)
            && (hands.governments.me.is_none() || !hands.governments.is_mine(country) || random.chance(2, 3))
        {
            hands.governments.nations[country.index()].resign(hands.scene, country, post, event);
        }
    }

    pub(crate) fn close_case(&mut self, hands: &mut Hands<'_, '_>, at: usize, how: u8) {
        let case = &mut self.cases[at];
        let (country, person, today) = (case.act.country, case.act.person, hands.scene.day);
        (case.outcome, case.closed) = (how, Some(today));
        if how == outcome::ARCHIVED && case.stage < stage::CHARGE {
            return;
        }
        if how != outcome::CONVICTED {
            (case.years, case.fine) = (0, 0);
        }
        let news = News::of(EventKind::CaseDecided, country)
            .because(Because::Event(case.event))
            .about(Topic::Justice)
            .person(person)
            .with(EffectKind::Practice, case.act.kind.into())
            .with(EffectKind::Worked, i64::from(how == outcome::CONVICTED))
            .with(EffectKind::Years, case.years.into())
            .with(EffectKind::Cents, hands.dollars(country, case.fine))
            .with(EffectKind::Level, 2);
        case.event = hands.scene.write(news);
        let (event, fine, years, amount) = (case.event, case.fine, case.years, case.act.amount);
        let company = case.act.company;
        let government = &mut hands.governments.nations[country.index()];
        if how != outcome::CONVICTED {
            government.trust = (government.trust + 4).min(150);
            return;
        }
        self.barred.push((person, today.plus_years(BARRED)));
        if years >= 4 {
            self.jailed.push((person, today.plus_years(i32::from(years) / 2)));
        }
        if hands.is_me(person)
            && let Some(career) = &mut hands.elections.career
        {
            career.savings = (career.savings - fine).max(career.savings / 10);
            career.barred = Some(today.plus_years(BARRED));
            career.left = Some(FallKind::Convicted as u8);
        }
        match hands.scene.offices.post(hands.scene.geography, person) {
            Some(Place::Country(country)) => hands.duties.push(Duty::Fall(country, event)),
            Some(place) => hands.duties.push(Duty::Vacate(place, event)),
            None => {}
        }
        // Courts that condemn who has power are trusted more.
        let climate = &mut hands.scene.society.climates[country.index()];
        climate.trust = (climate.trust + 5).min(980);
        self.punish_abroad(hands, country, amount, company, event);
    }

    /// Large cases close doors abroad: the World Bank and who lends stop for a while.
    fn punish_abroad(
        &mut self,
        hands: &mut Hands<'_, '_>,
        country: CountryId,
        amount: i64,
        company: Option<u32>,
        cause: EventId,
    ) {
        let mut random = hands.scene.random(stream::CASES, country.0 | 1 << 26);
        if !random.chance(self.sanction_risk(hands, country, amount) as u32, 100) {
            return;
        }
        let mut news = News::of(EventKind::WorldPunished, country)
            .because(Because::Event(cause))
            .about(Topic::Diplomacy)
            .about(Topic::Debt)
            .with(EffectKind::Cents, hands.dollars(country, amount));
        if let Some(company) = company {
            news = news.with(EffectKind::Company, company.into());
        }
        hands.scene.write(news);
        let nation = &mut hands.scene.economy.nations[country.index()];
        nation.confidence = (nation.confidence - 25_000).max(600_000);
        for other in hands.scene.geography.country_ids().filter(|&other| other != country) {
            if hands.affairs.ties.trust(country, other) > 520 {
                hands.affairs.ties.change(country, other, -14);
            }
        }
    }

    /// The chance, from 0 to 100, that a case ends with sanctions from abroad.
    pub fn sanction_risk(&self, hands: &Hands<'_, '_>, country: CountryId, amount: i64) -> i64 {
        let year = hands.scene.economy.nations[country.index()].year().max(1);
        (4 + ratio(amount, year) / 90).clamp(2, 60)
    }

    /// Parliaments look into governments, and sometimes end them.
    pub fn watch_governments(&mut self, hands: &mut Hands<'_, '_>) {
        for country in hands.scene.lived() {
            let Some(head) = hands.scene.head(country) else { continue };
            let shame = self.shame(hands, country);
            let approval = hands.scene.approval(country);
            let government = &hands.governments.nations[country.index()];
            let members = i64::from(government.parliament.members(0));
            if members == 0 || government.suspended {
                continue;
            }
            let mut random = hands.scene.random(stream::CASES, country.0 | 1 << 25);
            let [against, ..] = count(government, 0, shame, approval);
            // A third of the members can open an inquiry.
            let open = self
                .cases
                .iter()
                .filter(|case| case.act.country == country && case.is_open() && case.rank < 2)
                .max_by_key(|case| (case.strength(), std::cmp::Reverse(case.number)))
                .map(|case| (case.number, case.event, case.act.person));
            if let Some((number, event, person)) = open
                && against * 3 >= members
                && !self.inquiries.iter().any(|one| one.country == country)
                && random.chance(1, 5)
            {
                let news = News::of(EventKind::InquiryOpened, country)
                    .because(Because::Event(event))
                    .about(Topic::Justice)
                    .person(person)
                    .with(EffectKind::Yes, against);
                let event = hands.scene.write(news);
                let until = hands.scene.day.plus_days(180);
                self.inquiries.push(Inquiry { country, case: number, until, event });
                self.hurt(hands, country, person, 1, 8);
            }
            let known = self.impeachments.iter().position(|one| one.country == country);
            let angry = shame > 16 || (shame > 6 && approval < 260_000);
            let cause = self
                .cases
                .iter()
                .filter(|case| case.act.country == country && case.rank < 2)
                .max_by_key(|case| (case.act.person == head, case.stage, case.number))
                .map(|case| case.event);
            if let (true, Some(cause)) = (angry && random.chance(1, 4), cause) {
                match known {
                    Some(at) => self.impeachments[at].requests += 1,
                    None if against * 2 >= members => {
                        let news = News::of(EventKind::ImpeachmentAsked, country)
                            .because(Because::Event(cause))
                            .because(Because::Of(Topic::Mood))
                            .about(Topic::Government)
                            .person(head)
                            .with(EffectKind::Yes, against)
                            .with(EffectKind::No, members - against);
                        let event = hands.scene.write(news);
                        let vote = hands.scene.day.plus_days(45 + random.below(60) as i32);
                        self.impeachments.push(Impeachment {
                            country,
                            asked: hands.scene.day,
                            vote,
                            requests: 1,
                            event,
                        });
                    }
                    None => {}
                }
            }
        }
    }

    /// The votes that are today.
    pub fn vote_impeachments(&mut self, hands: &mut Hands<'_, '_>) {
        let today = hands.scene.day;
        let due: Vec<Impeachment> = self.impeachments.iter().copied().filter(|one| one.vote <= today).collect();
        self.impeachments.retain(|one| one.vote > today);
        for one in due {
            let country = one.country;
            let Some(head) = hands.scene.head(country) else { continue };
            // Whoever began after it was asked for has nothing to answer for.
            let since =
                hands.scene.offices.holder(hands.scene.geography, Place::Country(country)).map(|(_, since, _)| since);
            if since.is_none_or(|since| since > one.asked) {
                continue;
            }
            let presidential = hands.scene.geography.country(country).offices.head.vote.is_some();
            let (shame, approval) = (self.shame(hands, country), hands.scene.approval(country));
            let government = &hands.governments.nations[country.index()];
            let mut random = hands.scene.random(stream::CASES, country.0 | 1 << 24);
            let mut passes = true;
            let mut last = [0; 3];
            for house in 0..2 {
                let members = i64::from(government.parliament.members(house));
                if members == 0 || !passes {
                    continue;
                }
                let mut votes = count(government, house, shame, approval);
                // Who was in doubt decides on the day.
                let turn = votes[1] * i64::from(20 + random.below(60)) / 100;
                votes = [votes[0] + turn, 0, votes[2] + votes[1] - turn];
                passes = votes[0] >= needed(presidential, members);
                last = votes;
            }
            let news = News::of(EventKind::ImpeachmentVoted, country)
                .because(Because::Event(one.event))
                .about(Topic::Government)
                .person(head)
                .with(EffectKind::Yes, last[0])
                .with(EffectKind::No, last[2])
                .with(EffectKind::Worked, i64::from(passes));
            let event = hands.scene.write(news);
            self.votes.retain(|vote| vote.country != country);
            self.votes.push(Voted { country, votes: last, event });
            if passes {
                self.barred.push((head, today.plus_years(BARRED)));
                if hands.is_me(head)
                    && let Some(career) = &mut hands.elections.career
                {
                    career.barred = Some(today.plus_years(BARRED));
                    career.left = Some(FallKind::Removed as u8);
                }
                hands.duties.push(Duty::Fall(country, event));
            } else {
                let government = &mut hands.governments.nations[country.index()];
                government.trust = (government.trust + 8).min(150);
            }
        }
    }
}
