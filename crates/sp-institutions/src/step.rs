//! What the player does with cases, courts, the network, groups, linked bodies and the service of intelligence.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, EventId, EventKind, News, PersonId, Topic, scale};
use sp_government::Refusal;

use crate::acts::{self, NO_BODY};
use crate::cases::outcome;
use crate::lobby::answer;
use crate::network::{ABOUTS, Account, LIVE, Live, Post, answer_rumour, rumour};
use crate::rules::{institution_rules, watcher};
use crate::{Fraud, Hands, Institutions};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "watch", rename_all = "camelCase", deny_unknown_fields)]
pub enum Measure {
    /// Gives to a case everything the government has.
    Cooperate {
        case: u32,
    },
    /// Speaks for who is accused.
    Defend {
        case: u32,
    },
    /// Tries to stop a case. It may be found, and then it is worse.
    Hush {
        case: u32,
    },
    /// Pays members of the parliament for their support. It is a crime.
    BuySupport,
    /// Takes a rule in force to the highest court.
    Contest {
        law: u16,
    },
    /// Asks to look for fraud in a vote that was lost.
    Fraud,
    /// Chooses a judge among three names.
    Judge {
        choice: usize,
    },
    /// Writes in the network, today or some days later.
    Post {
        kind: u8,
        tone: u8,
        about: u8,
        days: u8,
    },
    /// Takes back what is waiting to go out.
    Unpost {
        number: u32,
    },
    /// Answers what people ask live: 0 with the heart, 1 with numbers and 2 about something else.
    Answer {
        choice: u8,
    },
    EndLive,
    /// 0 like, 1 reply, 2 comment, 3 share.
    React {
        post: u64,
        how: u8,
    },
    Follow {
        person: u32,
        on: bool,
    },
    /// 0 denies with numbers, and 1 asks somebody serious to check.
    Rumour {
        number: u32,
        how: u8,
    },
    Receive {
        group: u8,
    },
    Refuse {
        group: u8,
    },
    /// Says yes to what a group wants, and takes what it offers.
    Promise {
        group: u8,
    },
    /// Takes a gift, or gives it back.
    Gift {
        take: bool,
    },
    /// Tells everybody who was received.
    Agenda {
        open: bool,
    },
    /// Puts somebody at the head of a linked body: close to the government, or who knows the work.
    Director {
        agency: u8,
        close: bool,
    },
    Operate {
        target: u32,
        goal: u8,
    },
    /// Stops something abroad before the end.
    CallBack {
        number: u32,
    },
    /// Part of the money of defence for the service, in thousandths.
    Service {
        money: i64,
    },
    /// Watches who may be talking too much.
    Watch,
    /// Watches the opposition. It is a crime.
    WatchOpposition,
    /// Shares what is known with a friendly country, or not.
    Share {
        accept: bool,
    },
    NewDirector,
}

impl Measure {
    /// How much strength it takes, out of 100.
    pub fn price(&self) -> i64 {
        match self {
            Self::Cooperate { .. } | Self::Fraud | Self::NewDirector => 6,
            Self::Defend { .. } | Self::Director { .. } => 8,
            Self::Hush { .. } | Self::BuySupport => 14,
            Self::Contest { .. } | Self::Operate { .. } => 10,
            Self::Post { .. } | Self::Rumour { .. } | Self::Receive { .. } => 2,
            Self::Judge { .. } | Self::Promise { .. } | Self::Watch | Self::WatchOpposition => 5,
            _ => 0,
        }
    }

    /// What only who governs the country can do.
    fn governs(&self) -> bool {
        !matches!(
            self,
            Self::Contest { .. }
                | Self::Fraud
                | Self::Post { .. }
                | Self::Unpost { .. }
                | Self::Answer { .. }
                | Self::EndLive
                | Self::React { .. }
                | Self::Follow { .. }
                | Self::Rumour { .. }
        )
    }
}

type Done = Result<EventId, Refusal>;

impl Institutions {
    /// The chance, from 0 to 100, that somebody finds out who tried to stop a case.
    pub fn hush_risk(&self, hands: &Hands<'_, '_>, country: CountryId) -> i64 {
        let courts = self.courts_of(country);
        let tidy = hands.home_person().map_or(50, |person| i64::from(hands.scene.traits(person).skills[5]));
        (14 + courts.independence / 3 + self.press(country) / 5 - (tidy - 50) / 5).clamp(8, 85)
    }

    /// Does something. What cannot be done is refused, and nothing changes.
    pub fn act(&mut self, hands: &mut Hands<'_, '_>, measure: &Measure) -> Done {
        let career = hands.elections.career.as_ref().ok_or(Refusal::NoOffice)?;
        let (me, strength) = (career.person, career.strength);
        if hands.lives.waiting || !hands.scene.people.is_alive(me) {
            return Err(Refusal::Gone);
        }
        let country = career.country(hands.scene.geography);
        if measure.governs() && !hands.governments.is_mine(country) {
            return Err(Refusal::NotYourPower);
        }
        if strength < measure.price() * 1000 {
            return Err(Refusal::NoCapital);
        }
        let event = self.carry_out(hands, country, me, measure)?;
        if let Some(career) = &mut hands.elections.career {
            career.strength = (career.strength - measure.price() * 1000).max(0);
        }
        Ok(event)
    }

    fn carry_out(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, me: PersonId, measure: &Measure) -> Done {
        let origin = hands.scene.people.origin(me);
        let decided = |hands: &mut Hands<'_, '_>, cause: EventId| {
            hands.scene.write(News::of(EventKind::PlayerDecided, country).because(Because::Event(cause)).person(me))
        };
        match *measure {
            Measure::Cooperate { case } | Measure::Defend { case } | Measure::Hush { case } => {
                self.answer_case(hands, country, me, case, measure)
            }
            Measure::BuySupport => {
                self.next += 1;
                let act = acts::commit(hands, self.next, country, me, 8, NO_BODY, origin);
                acts::gain(hands, &act, true);
                self.acts.push(act);
                Ok(decided(hands, origin))
            }
            Measure::Contest { law } => {
                let courts = self.courts_of(country);
                if courts.challenges.iter().any(|one| one.law == law) || courts.rulings.iter().any(|one| one.law == law)
                {
                    return Err(Refusal::Already);
                }
                let line = hands.governments.nations[country.index()]
                    .laws
                    .iter()
                    .find(|line| line.law == law)
                    .map(|line| (line.law, line.kind, line.event))
                    .ok_or(Refusal::Gone)?;
                self.challenge(hands, country, line, 2);
                Ok(decided(hands, line.2))
            }
            Measure::Fraud => {
                if self.fraud.is_some() {
                    return Err(Refusal::Already);
                }
                let race = hands.elections.lost(hands.scene.day).ok_or(Refusal::NotNow)?;
                let event = decided(hands, race.1);
                self.fraud = Some(Fraud { race: race.0, due: hands.scene.day.plus_days(20), event });
                Ok(event)
            }
            Measure::Judge { choice } => {
                let courts = self.courts_of(country);
                if courts.vacancy.is_none() {
                    return Err(Refusal::Gone);
                }
                if choice >= courts.names.len() {
                    return Err(Refusal::OutOfLimits);
                }
                Ok(self.name_judge(hands, country, choice))
            }
            Measure::Post { kind, tone, about, days } => {
                let rules = institution_rules();
                if usize::from(kind) >= rules.posts.len()
                    || usize::from(tone) >= rules.tones.len()
                    || usize::from(about) >= ABOUTS
                    || days > 14
                {
                    return Err(Refusal::OutOfLimits);
                }
                self.write_post(hands, country, (kind, tone, about, days), origin)
            }
            Measure::Unpost { number } => {
                let account = self.account.as_mut().ok_or(Refusal::NoOffice)?;
                let at = account
                    .posts
                    .iter()
                    .position(|post| post.number == number && post.event.is_none())
                    .ok_or(Refusal::Gone)?;
                account.posts.remove(at);
                Ok(origin)
            }
            Measure::Answer { choice } => self.answer_live(hands, country, me, choice, origin),
            Measure::EndLive => {
                let account = self.account.as_mut().ok_or(Refusal::NoOffice)?;
                account.live.take().ok_or(Refusal::Gone)?;
                Ok(origin)
            }
            Measure::React { post, how } => {
                if how > 3 {
                    return Err(Refusal::OutOfLimits);
                }
                let account = self.account.as_mut().ok_or(Refusal::NoOffice)?;
                if account.reacted.contains(&(post, how)) {
                    return Err(Refusal::Already);
                }
                account.reacted.insert(0, (post, how));
                account.reacted.truncate(80);
                // Who answers people is seen as close, a little at a time.
                account.followers += [2, 40, 30, 12][usize::from(how)];
                Ok(origin)
            }
            Measure::Follow { person, on } => {
                let person = PersonId(person);
                if person.index() >= hands.scene.people.count() || person == me {
                    return Err(Refusal::Gone);
                }
                let account = self.account.as_mut().ok_or(Refusal::NoOffice)?;
                account.follows.retain(|&other| other != person);
                if on {
                    account.follows.insert(0, person);
                    account.follows.truncate(60);
                }
                Ok(origin)
            }
            Measure::Rumour { number, how } => self.answer_talk(hands, country, number, how),
            Measure::Receive { group } | Measure::Refuse { group } | Measure::Promise { group } => {
                self.answer_group(hands, country, me, group, measure)
            }
            Measure::Gift { take } => {
                let gift = self.gifts.iter_mut().find(|one| one.answer == 0).ok_or(Refusal::Gone)?;
                gift.answer = if take { 2 } else { 1 };
                let gift = *gift;
                let event = decided(hands, origin);
                if let Some(group) = self.groups.iter_mut().find(|one| one.kind == gift.group) {
                    group.bond = (group.bond + if take { 22 } else { -4 }).clamp(-100, 100);
                }
                if take {
                    if gift.kind == 1
                        && let Some(career) = &mut hands.elections.career
                    {
                        career.savings = career.savings.saturating_add(gift.amount);
                    }
                    self.next += 1;
                    let mut act = acts::commit(hands, self.next, country, me, 10, NO_BODY, origin);
                    act.amount = gift.amount;
                    if self.agenda {
                        // What is written in a public list is easy to find.
                        act.trail = (act.trail + 180).min(980);
                    }
                    self.acts.push(act);
                }
                Ok(event)
            }
            Measure::Agenda { open } => {
                if self.agenda == open {
                    return Err(Refusal::Already);
                }
                self.agenda = open;
                let government = &mut hands.governments.nations[country.index()];
                government.trust = (government.trust + if open { 4 } else { -9 }).clamp(-150, 150);
                Ok(decided(hands, origin))
            }
            Measure::Director { agency, close } => {
                let rules = institution_rules();
                let rule = rules.agency(agency).ok_or(Refusal::Gone)?;
                let now = self.agencies.iter().find(|one| one.number == agency).ok_or(Refusal::Gone)?;
                // A term cannot be cut by who governs.
                if rules.agency_kind(rule).term > 0 && now.director.is_some() {
                    return Err(Refusal::NotNow);
                }
                self.name_director(hands, country, agency, close).ok_or(Refusal::Gone)
            }
            Measure::Operate { target, goal } => {
                let target = CountryId(target);
                if target.index() >= hands.scene.geography.countries.len()
                    || target == country
                    || !hands.scene.is_lived(target)
                {
                    return Err(Refusal::Gone);
                }
                if usize::from(goal) >= institution_rules().goals.len() {
                    return Err(Refusal::OutOfLimits);
                }
                let own: Vec<_> = self.operations.iter().filter(|one| one.by == country).collect();
                if own.len() >= 9 || own.iter().any(|one| one.target == target && one.goal == goal) {
                    return Err(Refusal::Already);
                }
                Ok(self.begin(hands, country, target, goal))
            }
            Measure::CallBack { number } => {
                let at = self
                    .operations
                    .iter()
                    .position(|one| one.number == number && one.by == country)
                    .ok_or(Refusal::Gone)?;
                Ok(self.operations.remove(at).event)
            }
            Measure::Service { money } => {
                if !(2..=60).contains(&money) {
                    return Err(Refusal::OutOfLimits);
                }
                self.services[country.index()].money = money;
                Ok(origin)
            }
            Measure::Watch => {
                if self.agents.as_ref().is_none_or(|agents| agents.suspect.is_none()) {
                    return Err(Refusal::Gone);
                }
                if self.agents.as_ref().is_some_and(|agents| agents.watched) {
                    return Err(Refusal::Already);
                }
                self.watch(hands, country).ok_or(Refusal::Gone)
            }
            Measure::WatchOpposition => {
                let agents = self.agents.as_mut().ok_or(Refusal::NotNow)?;
                if agents.illegal {
                    return Err(Refusal::Already);
                }
                agents.illegal = true;
                // It shows who is thinking of leaving, for as long as nobody finds it.
                for party in hands.governments.nations[country.index()]
                    .parliament
                    .parties
                    .iter_mut()
                    .filter(|party| !party.inside)
                {
                    party.bond = (party.bond + 30).min(900);
                }
                Ok(decided(hands, origin))
            }
            Measure::Share { accept } => {
                let agents = self.agents.as_mut().ok_or(Refusal::NotNow)?;
                let (friend, _) = agents.friend.take().ok_or(Refusal::Gone)?;
                if accept {
                    agents.sharing = Some(friend);
                    hands.affairs.ties.change(country, friend, 25);
                }
                Ok(decided(hands, origin))
            }
            Measure::NewDirector => {
                let mut random = hands.scene.random(stream::SPIES, 1 << 22);
                let agents = self.agents.as_mut().ok_or(Refusal::NotNow)?;
                agents.director = hands.scene.people.invent(
                    hands.scene.geography,
                    country,
                    (42, 64),
                    hands.scene.day,
                    origin,
                    &mut random,
                );
                agents.loyalty = 52 + i64::from(random.below(40));
                let service = &mut self.services[country.index()];
                service.skill = (service.skill - 4).max(5);
                Ok(decided(hands, origin))
            }
        }
    }

    fn answer_case(
        &mut self,
        hands: &mut Hands<'_, '_>,
        country: CountryId,
        me: PersonId,
        number: u32,
        measure: &Measure,
    ) -> Done {
        let at = self
            .cases
            .iter()
            .position(|case| case.number == number && case.act.country == country && case.is_open())
            .ok_or(Refusal::Gone)?;
        if self.cases[at].stance != 0 {
            return Err(Refusal::Already);
        }
        let risk = self.hush_risk(hands, country);
        let cause = self.cases[at].event;
        let government = &mut hands.governments.nations[country.index()];
        match measure {
            Measure::Cooperate { .. } => {
                self.cases[at].stance = 1;
                government.trust = (government.trust + 8).min(150);
                government.said = government.said.map(|said| (said + 4).min(150));
                // Allies who have something to hide do not like it.
                for party in government.parliament.parties.iter_mut().filter(|party| party.inside) {
                    party.bond = (party.bond - 14).max(10);
                }
            }
            Measure::Defend { .. } => {
                self.cases[at].stance = 2;
                government.said = government.said.map(|said| (said - 4).max(-150));
                let accused = self.cases[at].act.person;
                for ministry in government.ministries.iter_mut() {
                    let more = if ministry.minister == accused { 24 } else { 5 };
                    ministry.loyalty = ministry.loyalty.saturating_add(more).min(99);
                }
            }
            _ => {
                let mut random = hands.scene.random(stream::CASES, number | 1 << 22);
                if i64::from(random.below(100)) < risk {
                    self.cases[at].stance = 4;
                    let event = hands.scene.write(
                        News::of(EventKind::CoverUpFound, country)
                            .because(Because::Event(cause))
                            .about(Topic::Justice)
                            .about(Topic::Press)
                            .person(me)
                            .with(EffectKind::Practice, self.cases[at].act.kind.into()),
                    );
                    self.hurt(hands, country, me, 0, 16);
                    self.next += 1;
                    let act = acts::commit(hands, self.next, country, me, 4, NO_BODY, event);
                    self.discover(hands, act, watcher::PROSECUTORS, None);
                    return Ok(event);
                }
                let case = &mut self.cases[at];
                case.stance = 3;
                case.act.trail = case.act.trail * 6 / 10;
                if case.evidence.len() > 1 {
                    let best = (0..case.evidence.len()).max_by_key(|&one| case.evidence[one].strength).unwrap_or(0);
                    case.evidence.remove(best);
                }
                if case.strength() < 20 {
                    self.close_case(hands, at, outcome::ARCHIVED);
                }
            }
        }
        Ok(hands.scene.write(News::of(EventKind::PlayerDecided, country).because(Because::Event(cause)).person(me)))
    }

    fn write_post(
        &mut self,
        hands: &mut Hands<'_, '_>,
        country: CountryId,
        (kind, tone, about, days): (u8, u8, u8, u8),
        origin: EventId,
    ) -> Done {
        self.next += 1;
        let number = self.next;
        let today = hands.scene.day;
        let people = hands.scene.economy.nations[country.index()].people;
        let account = self.account.as_mut().ok_or(Refusal::NoOffice)?;
        if account.posts.iter().filter(|post| post.day == today && post.event.is_some()).count() >= 3 {
            return Err(Refusal::NotNow);
        }
        if account.posts.iter().filter(|post| post.event.is_none()).count() >= 6 {
            return Err(Refusal::Already);
        }
        account.posts.insert(
            0,
            Post {
                number,
                day: today.plus_days(i32::from(days)),
                kind,
                tone,
                about,
                moods: [0; 8],
                likes: 0,
                shares: 0,
                replies: 0,
                twisted: false,
                event: None,
            },
        );
        if days > 0 {
            return Ok(origin);
        }
        if kind == LIVE {
            let mut random = hands.scene.random(stream::NETWORK, number | 1 << 28);
            let watching = scale(account.followers.max(20), i64::from(60 + random.below(120)), 1000).min(people / 6);
            let asks = std::array::from_fn(|_| random.below(ABOUTS as u32) as u8);
            account.live = Some(Live { day: today, watching, asks, said: 0 });
        }
        self.publish(hands, country, 0).ok_or(Refusal::NoOffice)
    }

    fn answer_live(
        &mut self,
        hands: &mut Hands<'_, '_>,
        country: CountryId,
        me: PersonId,
        choice: u8,
        origin: EventId,
    ) -> Done {
        if choice > 2 {
            return Err(Refusal::OutOfLimits);
        }
        let speaking = i64::from(hands.scene.traits(me).skills[0]);
        let truths = crate::network::truth(&hands.scene.view(), country);
        let account = self.account.as_mut().ok_or(Refusal::NoOffice)?;
        let live = account.live.as_mut().ok_or(Refusal::Gone)?;
        let about = *live.asks.get(usize::from(live.said)).ok_or(Refusal::Gone)?;
        live.said += 1;
        let good = truths[usize::from(about)];
        // The heart always helps a little. Numbers help when they are good. Talking about something else never does.
        let points = match choice {
            0 => 2 + (speaking - 40) / 12,
            1 => good / 9 + 1,
            _ => -4,
        };
        let watching = live.watching;
        if usize::from(live.said) == live.asks.len() {
            account.live = None;
        }
        account.followers += scale(watching, points.max(0), 900);
        let moods = [points.clamp(-9, 9); 8];
        hands.governments.hear_answer(country, &moods, 0);
        if let Some(career) = &mut hands.elections.career {
            career.think(&moods.map(|points| points / 2));
        }
        Ok(origin)
    }

    fn answer_talk(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, number: u32, how: u8) -> Done {
        if how > 1 {
            return Err(Refusal::OutOfLimits);
        }
        let trust = hands.scene.society.climates[country.index()].trust;
        let account = self.account.as_mut().ok_or(Refusal::NoOffice)?;
        let one = account
            .rumours
            .iter_mut()
            .find(|one| one.number == number && one.state == rumour::GROWING)
            .ok_or(Refusal::Gone)?;
        if one.check.is_some() {
            return Err(Refusal::Already);
        }
        if how == 1 {
            // Slower, and people believe it.
            one.check = Some(hands.scene.day.plus_days(9));
            return Ok(one.event);
        }
        let mut random = hands.scene.random(stream::NETWORK, number | 1 << 27);
        let worked = i64::from(random.below(100)) < 30 + trust / 16;
        if worked {
            one.state = rumour::DENIED;
        } else {
            // Speaking of it made more people hear it.
            one.shares = one.shares * 3 / 2;
        }
        let one = *one;
        Ok(answer_rumour(hands, country, &one, worked))
    }

    fn answer_group(
        &mut self,
        hands: &mut Hands<'_, '_>,
        country: CountryId,
        me: PersonId,
        kind: u8,
        measure: &Measure,
    ) -> Done {
        let origin = hands.scene.people.origin(me);
        let group = self.groups.iter_mut().find(|one| one.kind == kind).ok_or(Refusal::Gone)?;
        let (said, bond) = match (measure, group.answer) {
            (Measure::Receive { .. }, answer::WAITING) => (answer::RECEIVED, 6),
            (Measure::Refuse { .. }, answer::WAITING | answer::RECEIVED) => (answer::REFUSED, -14),
            (Measure::Promise { .. }, answer::WAITING | answer::RECEIVED) => (answer::PROMISED, 24),
            _ => return Err(Refusal::Already),
        };
        group.answer = said;
        group.bond = (group.bond + bond).clamp(-100, 100);
        let group = *group;
        let event = hands.scene.write(
            News::of(EventKind::GroupAnswered, country)
                .because(Because::Event(origin))
                .because(Because::Of(Topic::Laws))
                .person(me)
                .person(group.person)
                .with(EffectKind::Group, kind.into())
                .with(EffectKind::Choice, said.into())
                .with(EffectKind::Law, group.law.into()),
        );
        if said == answer::PROMISED {
            self.take_offer(hands, country, me, group.offer, event);
        }
        Ok(event)
    }

    /// What a group gives for a yes.
    fn take_offer(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, me: PersonId, offer: u8, event: EventId) {
        let nation = &mut hands.scene.economy.nations[country.index()];
        let government = &mut hands.governments.nations[country.index()];
        match offer {
            0 => nation.confidence = (nation.confidence + 14_000).min(1_200_000),
            1 => nation.confidence = (nation.confidence + 8_000).min(1_200_000),
            2 => {
                for party in government.parliament.parties.iter_mut() {
                    party.bond = (party.bond + 26).min(960);
                }
            }
            3 => {
                // Money for the party in exchange for a decision is what the law calls hidden money.
                self.next += 1;
                let act = acts::commit(hands, self.next, country, me, 5, NO_BODY, event);
                acts::gain(hands, &act, true);
                self.acts.push(act);
            }
            4 => government.said = government.said.map(|said| (said + 7).min(150)),
            _ => {
                for other in hands.scene.geography.country_ids().filter(|&other| other != country) {
                    if hands.affairs.ties.trust(country, other) > 480 {
                        hands.affairs.ties.change(country, other, 5);
                    }
                }
            }
        }
    }
}

/// The account of somebody who begins, by how many know them.
pub(crate) fn open_account(hands: &Hands<'_, '_>, country: CountryId) -> Option<Account> {
    let career = hands.elections.career.as_ref()?;
    let people = hands.scene.economy.nations[country.index()].people;
    let regions = career.regions.len().max(1) as i64;
    let known = career.regions.iter().map(|&one| i64::from(one)).sum::<i64>() / regions;
    Some(Account::new(scale(people, known, 5_200).max(i64::from(career.town) * 6 + 120)))
}
