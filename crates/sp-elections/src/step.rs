//! What the player can do outside an office, or to win one. Each step says no with the same reasons as the acts of a government.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, Date, EffectKind, EventId, EventKind, News, PersonId, Place, Topic, part, scale};
use sp_government::act::Candidate as Name;
use sp_government::parliament::FOUNDED;
use sp_government::{Governments, Party, Refusal, Scene, View};
use sp_politics::system::system;

use crate::career::{Campaign, FallKind, Founding, Offer, Press, Said, Stop, Transition};
use crate::movement;
use crate::race::{Candidate, Seat};
use crate::rules::{CROWDS, Moods, Reply, election_rules};
use crate::{Elections, Order};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Step {
    /// Runs for an office where they live.
    Run {
        office: String,
    },
    Withdraw,
    Style {
        tone: u8,
        color: u8,
    },
    Slogan {
        text: String,
    },
    /// Looks for people for a role of the team.
    Names {
        role: u8,
    },
    Hire {
        role: u8,
        person: u32,
    },
    /// Somebody of an allied party to run beside them.
    Vice {
        person: u32,
    },
    Promise {
        at: u8,
        on: bool,
    },
    Split {
        shares: [u8; 4],
    },
    Plan {
        day: i32,
        kind: u8,
        region: u32,
    },
    Unplan {
        day: i32,
        kind: u8,
    },
    Auto {
        on: bool,
    },
    Effort {
        region: u32,
        level: u8,
    },
    Donation {
        offer: u32,
        yes: bool,
    },
    Poll,
    Debate {
        choice: u8,
    },
    /// Asks who is out for their votes in the second round.
    Ally {
        candidate: u8,
    },
    Contest,
    Join {
        party: u8,
    },
    Leave,
    Lead,
    #[serde(rename_all = "camelCase")]
    Found {
        name: String,
        short: String,
        motto: String,
        symbol: u8,
        color: u8,
        economy: u8,
        customs: u8,
        flags: Vec<u8>,
        monthly: i64,
    },
    /// Changes how much the street costs, or gives up the party that is being made.
    Street {
        monthly: i64,
    },
    Press,
    Reply {
        choice: u8,
    },
    EndPress,
    /// 0 speaks for it, 1 talks to it, 2 gives money, 3 leads it, 4 receives its leaders, 5 answers against it.
    Movement {
        number: u32,
        how: u8,
    },
    Create {
        cause: u8,
        name: String,
    },
    Rally {
        number: u32,
        region: u32,
        money: i64,
    },
    /// Looks for somebody for the next government.
    LookFor {
        body: u8,
    },
    Pick {
        body: u8,
        person: u32,
    },
    Priority {
        law: u16,
        on: bool,
    },
    /// Asks who leaves for what they know.
    AskMore,
    Resign,
    /// The end of something was read.
    Seen,
}

impl Step {
    /// How much strength it takes, out of 100.
    pub fn price(&self) -> i64 {
        match self {
            Self::Ally { .. } => 10,
            Self::Lead => 30,
            Self::Create { .. } => 25,
            Self::Rally { .. } => 12,
            Self::Movement { .. } => 8,
            Self::Press => 8,
            Self::Join { .. } | Self::AskMore => 10,
            _ => 0,
        }
    }
}

type Done = Result<EventId, Refusal>;

/// Earlier than this nobody runs, in days.
const EARLY: i32 = 300;
/// Later than this it is too late.
const LATE: i32 = 12;
/// The most promises people believe.
const PROMISES: usize = 6;
/// Fewest days between two press conferences.
const QUIET: i32 = 14;

fn text(text: &str, most: usize) -> Result<String, Refusal> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > most || text.chars().any(char::is_control) {
        return Err(Refusal::OutOfLimits);
    }
    Ok(text.to_owned())
}

/// Moods, moved by how well somebody speaks.
pub(crate) fn told(moods: &Moods, skill: i64, over: i64) -> [i64; CROWDS] {
    moods.0.map(|points| {
        let points = if points > 0 { points * (50 + skill) / 100 } else { points * (150 - skill) / 100 };
        points / over
    })
}

impl Elections {
    pub fn step(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        step: &Step,
    ) -> Result<(EventId, Vec<Order>), Refusal> {
        let career = self.career.as_ref().ok_or(Refusal::NoOffice)?;
        if !scene.people.is_alive(career.person) {
            return Err(Refusal::Gone);
        }
        if career.strength < step.price() * 1000 {
            return Err(Refusal::NoCapital);
        }
        let mut orders = Vec::new();
        let event = self.carry(scene, governments, step, &mut orders)?;
        if let Some(career) = &mut self.career {
            career.strength -= step.price() * 1000;
        }
        Ok((event, orders))
    }

    fn carry(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        step: &Step,
        orders: &mut Vec<Order>,
    ) -> Done {
        let rules = election_rules();
        let geography = scene.geography;
        let career = self.career.as_mut().ok_or(Refusal::NoOffice)?;
        let country = career.country(geography);
        let quiet = scene.memory.of(Some(country), Topic::Votes);
        let regions = geography.regions_of(country);
        match step {
            Step::Run { office } => return self.run(scene, governments, Seat::read(office).ok_or(Refusal::Gone)?),
            Step::Withdraw => {
                let campaign = career.campaign.take().ok_or(Refusal::Gone)?;
                if let Some(race) = self.races.iter_mut().find(|race| race.number == campaign.race) {
                    race.give_up(governments);
                }
            }
            Step::Join { .. } | Step::Leave | Step::Lead | Step::Found { .. } | Step::Street { .. } => {
                return self.party(scene, governments, step);
            }
            Step::Press | Step::Reply { .. } | Step::EndPress => return self.press(scene, governments, step),
            Step::Movement { .. } | Step::Create { .. } | Step::Rally { .. } => {
                return self.cause(scene, governments, step);
            }
            Step::LookFor { .. } | Step::Pick { .. } | Step::Priority { .. } | Step::AskMore => {
                return self.prepare(scene, governments, step);
            }
            Step::Resign => {
                let me = governments.me.take().ok_or(Refusal::NoOffice)?;
                if me.governs(scene.rules) {
                    orders.push(Order::Vacate(me.place));
                }
                career.left = Some(FallKind::Resigned as u8);
            }
            Step::Seen => career.falls.iter_mut().for_each(|fall| fall.seen = true),
            Step::Debate { choice } => return self.answer_debate(scene, usize::from(*choice)),
            Step::Ally { candidate } => return self.ally(scene, *candidate),
            Step::Contest => {
                let (event, elected) = self.contest(scene, governments)?;
                orders.extend(elected.map(|(place, person)| Order::Elect(place, person)));
                return Ok(event);
            }
            _ => {
                let campaign = career.campaign.as_mut().ok_or(Refusal::Gone)?;
                match step {
                    Step::Style { tone, color } => {
                        if usize::from(*tone) >= rules.campaign.tones.len() || *color > 5 {
                            return Err(Refusal::OutOfLimits);
                        }
                        (campaign.tone, campaign.color) = (*tone, *color);
                    }
                    Step::Slogan { text: words } => campaign.slogan = text(words, 60)?,
                    Step::Names { role } => {
                        let rule = rules.campaign.roles.get(usize::from(*role)).ok_or(Refusal::Gone)?;
                        let mut random = scene.random(stream::CAREER, 1 << 20 | u32::from(*role));
                        campaign.names.retain(|one| one.body != *role);
                        for _ in 0..3 {
                            let person =
                                scene.people.invent(geography, country, (26, 64), scene.day, quiet, &mut random);
                            campaign.names.push(Name { body: *role, person, party: None });
                        }
                        let skill = rule.skill;
                        campaign.names.sort_by_key(|one| {
                            (
                                one.body,
                                std::cmp::Reverse(scene.people.traits(geography, scene.seed, one.person).skills[skill]),
                            )
                        });
                    }
                    Step::Hire { role, person } => {
                        let one = *campaign
                            .names
                            .iter()
                            .find(|one| one.body == *role && one.person.0 == *person)
                            .ok_or(Refusal::Gone)?;
                        let cost = campaign.limit / 60;
                        if campaign.cash < cost {
                            return Err(Refusal::NoMoney);
                        }
                        (campaign.cash, campaign.spent) = (campaign.cash - cost, campaign.spent + cost);
                        campaign.team[usize::from(*role)] = Some(one.person);
                        campaign.names.retain(|one| one.body != *role);
                    }
                    Step::Vice { person } => {
                        let parliament = &governments.nations[country.index()].parliament;
                        let at = parliament
                            .parties
                            .iter()
                            .position(|party| party.leader.is_some_and(|leader| leader.0 == *person))
                            .ok_or(Refusal::Gone)?;
                        let own = career.party.map(usize::from);
                        let close = own.map_or(50, |own| parliament.parties[at].close_to(&parliament.parties[own]));
                        if Some(at) == own || close < 58 {
                            return Err(Refusal::NotWanted);
                        }
                        campaign.vice = Some(Name { body: 0, person: PersonId(*person), party: Some(at as u8) });
                    }
                    Step::Promise { at, on } => {
                        if usize::from(*at) >= rules.campaign.promises.len() {
                            return Err(Refusal::Gone);
                        }
                        campaign.promises.retain(|one| one != at);
                        if *on {
                            if campaign.promises.len() >= PROMISES {
                                return Err(Refusal::OutOfLimits);
                            }
                            campaign.promises.push(*at);
                        }
                    }
                    Step::Split { shares } => {
                        if shares.iter().map(|&share| u32::from(share)).sum::<u32>() != 100 {
                            return Err(Refusal::OutOfLimits);
                        }
                        campaign.split = *shares;
                    }
                    Step::Plan { day, kind, region } => {
                        let day = Date::from_days(*day);
                        if usize::from(*kind) >= rules.campaign.stops.len() || (*region as usize) >= regions.len() {
                            return Err(Refusal::Gone);
                        }
                        let busy = campaign.agenda.iter().filter(|stop| stop.day == day).count();
                        if day < scene.day || day > scene.day.plus_days(14) || busy >= 2 {
                            return Err(Refusal::OutOfLimits);
                        }
                        campaign.agenda.push(Stop { day, kind: *kind, region: *region });
                        campaign.agenda.sort_by_key(|stop| (stop.day, stop.kind, stop.region));
                    }
                    Step::Unplan { day, kind } => {
                        campaign.agenda.retain(|stop| stop.day.days() != *day || stop.kind != *kind);
                    }
                    Step::Auto { on } => campaign.auto = *on,
                    Step::Effort { region, level } => {
                        let effort = campaign.effort.get_mut(*region as usize).ok_or(Refusal::Gone)?;
                        *effort = (*level).min(3);
                    }
                    Step::Donation { offer, yes } => {
                        let at = campaign.offers.iter().position(|one| one.number == *offer).ok_or(Refusal::Gone)?;
                        let offer = campaign.offers.remove(at);
                        if *yes {
                            campaign.cash += offer.amount;
                            campaign.raised[[1, 3, 2, 3][usize::from(offer.kind.min(3))]] += offer.amount;
                            if !offer.legal {
                                campaign.hidden += offer.amount;
                                career.hidden += 1;
                            }
                        } else if !offer.legal {
                            // Saying no in public is worth something.
                            career.think(&[1; CROWDS]);
                        }
                    }
                    Step::Poll => {
                        let cost = campaign.limit / 200;
                        if campaign.cash < cost {
                            return Err(Refusal::NoMoney);
                        }
                        (campaign.cash, campaign.spent) = (campaign.cash - cost, campaign.spent + cost);
                        let number = campaign.race;
                        let own = rules.campaign.institutes.len() as u8 - 1;
                        self.dress(&scene.view(), governments);
                        if let Some(race) = self.races.iter_mut().find(|race| race.number == number) {
                            if race.polls.last().is_some_and(|poll| poll.day == scene.day && poll.institute == own) {
                                return Err(Refusal::Already);
                            }
                            race.ask(&scene.view(), own);
                        }
                    }
                    _ => return Err(Refusal::Gone),
                }
            }
        }
        Ok(quiet)
    }

    /// Whether the player could run for an office, and when people vote for it.
    pub fn may_run(&self, view: &View<'_>, governments: &Governments, seat: Seat) -> Result<(Date, Date), Refusal> {
        let geography = view.geography;
        let career = self.career.as_ref().ok_or(Refusal::NoOffice)?;
        if career.campaign.is_some() {
            return Err(Refusal::Already);
        }
        let (country, place) = (career.country(geography), seat.place(view, career.home));
        let office = sp_government::rules().office(seat.id()).ok_or(Refusal::Gone)?;
        let rule = seat.tier().rule(&geography.country(country).offices);
        let day = rule.vote.ok_or(Refusal::NotNow)?.after(view.day);
        let holder =
            view.offices.holder(geography, place).filter(|(person, ..)| seat.governs() && *person == career.person);
        if holder.is_some_and(|(.., terms)| rule.limit > 0 && terms >= rule.limit) {
            return Err(Refusal::NoMoreTerms);
        }
        if view.people.age(career.person, rule.starts_after(day)) < office.least {
            return Err(Refusal::TooYoung);
        }
        if career.barred.is_some_and(|until| until > view.day) {
            return Err(Refusal::Barred);
        }
        career.party.ok_or(Refusal::NoParty)?;
        let known = career.known(geography, place, &self.weights(view, country));
        if holder.is_none() && !career.leads && known + i64::from(career.hold) / 4 < seat.known() {
            return Err(Refusal::NotWanted);
        }
        if seat == Seat::Senator && governments.nations[country.index()].parliament.members(1) == 0 {
            return Err(Refusal::Gone);
        }
        if !(LATE..=EARLY).contains(&(day.days() - view.day.days())) {
            return Err(Refusal::NotNow);
        }
        Ok((day, rule.starts_after(day)))
    }

    fn run(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, seat: Seat) -> Done {
        let geography = scene.geography;
        let (day, starts) = self.may_run(&scene.view(), governments, seat)?;
        let career = self.career.as_ref().ok_or(Refusal::NoOffice)?;
        let (country, place) = (career.country(geography), seat.place(&scene.view(), career.home));
        let party = career.party.ok_or(Refusal::NoParty)?;
        let holds = seat.governs()
            && scene.offices.holder(geography, place).is_some_and(|(person, ..)| person == career.person);
        let number = match self
            .races
            .iter()
            .find(|race| race.seat == seat as u8 && race.place == place && race.is_open(scene.day))
        {
            Some(race) => race.number,
            None => self.open(scene, governments, (country, seat, place), (day, starts)).ok_or(Refusal::NotNow)?,
        };
        let voters: i64 = self
            .race(number)
            .map_or(0, |race| race.units(&scene.view(), false).iter().map(crate::voters::Unit::all).sum());
        let career = self.career.as_mut().ok_or(Refusal::NoOffice)?;
        let beliefs = scene.traits(career.person).beliefs;
        let regions = geography.regions_of(country).len();
        let race = self.races.iter_mut().find(|race| race.number == number).ok_or(Refusal::Gone)?;
        let parliament = &governments.nations[country.index()].parliament;
        let own = &parliament.parties[usize::from(party)];
        let mine = Candidate {
            person: career.person,
            party: Some(party),
            economy: beliefs[0],
            customs: beliefs[1],
            base: own.liked,
            record: if holds { 100 } else { -20 },
            fame: 300,
            push: vec![0; CROWDS],
            local: vec![0; regions],
            money: 0,
            spent: 0,
        };
        let at = match race.candidates.iter().position(|one| one.party == Some(party)) {
            Some(at) if seat.governs() => {
                race.candidates[at] = mine;
                at
            }
            Some(at) => at,
            None => {
                race.candidates.push(mine);
                race.candidates.len() - 1
            }
        };
        race.you = Some(at as u8);
        let cents = match seat {
            Seat::Head => 11,
            Seat::Governor | Seat::Senator => 22,
            Seat::Mayor => 60,
            Seat::Legislator | Seat::Assembly => 5,
            Seat::Councillor => 7,
        };
        let limit = voters * cents + 400_000;
        let from_party = (own.funds / 6).min(limit * 35 / 100) * (400 + i64::from(career.hold)) / 1_000;
        let left = day.days() - scene.day.days();
        let days: Vec<i32> =
            if seat.governs() { [45, 21, 4].into_iter().filter(|&before| before < left).collect() } else { vec![] };
        let debates =
            days.into_iter().map(|before| self.next_debate(&scene.view(), number, day.plus_days(-before))).collect();
        let career = self.career.as_mut().ok_or(Refusal::NoOffice)?;
        career.campaign = Some(Campaign {
            race: number,
            since: scene.day,
            tone: 0,
            color: 0,
            slogan: String::new(),
            vice: None,
            team: vec![None; election_rules().campaign.roles.len()],
            names: Vec::new(),
            promises: Vec::new(),
            split: [40, 25, 25, 10],
            cash: from_party,
            raised: [from_party, 0, 0, 0],
            spent: 0,
            limit,
            hidden: 0,
            fined: 0,
            offers: Vec::new(),
            agenda: Vec::new(),
            auto: true,
            tired: 0,
            effort: vec![1; regions],
            push: [0; CROWDS],
            local: vec![0; regions],
            debates,
            contested: None,
        });
        let person = career.person;
        self.dress(&scene.view(), governments);
        let mut news = News::of(EventKind::CandidacyDeclared, country)
            .because(Because::Of(Topic::Votes))
            .person(person)
            .about(Topic::Votes)
            .with(EffectKind::Seat, seat as i64);
        news.place = place;
        Ok(scene.write(news))
    }

    fn party(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, step: &Step) -> Done {
        let geography = scene.geography;
        let career = self.career.as_ref().ok_or(Refusal::NoOffice)?;
        let country = career.country(geography);
        let weights = self.weights(&scene.view(), country);
        let career = self.career.as_mut().ok_or(Refusal::NoOffice)?;
        let known = career.known(geography, Place::Country(country), &weights);
        let beliefs = scene.traits(career.person).beliefs;
        let government = &mut governments.nations[country.index()];
        let person = career.person;
        let news = |kind: EventKind| {
            News::of(kind, country).because(Because::Of(Topic::Votes)).about(Topic::Votes).person(person)
        };
        match step {
            Step::Join { party } => {
                let one = government.parliament.parties.get(usize::from(*party)).ok_or(Refusal::Gone)?;
                if career.party == Some(*party) {
                    return Err(Refusal::Already);
                }
                if career.campaign.is_some() {
                    return Err(Refusal::NotNow);
                }
                if one.distance(beliefs[0].into(), beliefs[1].into()) > 42 {
                    return Err(Refusal::NotWanted);
                }
                let event = scene.write(news(EventKind::PartySwitched).with(EffectKind::Party, one.kind.into()));
                let before = career.party;
                // Who changes sides loses part of who believed in them.
                if before.is_some() {
                    career.think(&[-4; CROWDS]);
                }
                (career.party, career.leads, career.hold, career.joined) = (Some(*party), false, 90, scene.day);
                career.close(crate::career::LEADS_PARTY, scene.day);
                if let Some(me) = &mut governments.me {
                    me.party = Some(*party);
                }
                Ok(event)
            }
            Step::Leave => {
                let party = career.party.take().ok_or(Refusal::NoParty)?;
                if career.campaign.is_some() {
                    career.party = Some(party);
                    return Err(Refusal::NotNow);
                }
                (career.leads, career.hold) = (false, 0);
                career.close(crate::career::LEADS_PARTY, scene.day);
                if let Some(me) = &mut governments.me {
                    me.party = None;
                }
                Ok(scene.memory.of(Some(country), Topic::Votes))
            }
            Step::Lead => {
                let party = usize::from(career.party.ok_or(Refusal::NoParty)?);
                if career.leads {
                    return Err(Refusal::Already);
                }
                if scene.day.days() - career.joined.days() < 180 {
                    return Err(Refusal::NotNow);
                }
                let mut random = scene.random(stream::CAREER, 2);
                let mine = i64::from(career.hold) + known / 2 + i64::from(random.below(161)) - 80;
                career.joined = scene.day;
                if mine < 520 {
                    career.hold = (career.hold - 60).max(0);
                    return Err(Refusal::NotWanted);
                }
                career.leads = true;
                career.hold = career.hold.max(560);
                government.parliament.parties[party].leader = Some(career.person);
                career.hold_office(crate::career::LEADS_PARTY, Place::Country(country), scene.day, 0);
                Ok(scene.write(
                    news(EventKind::PartyLed).with(EffectKind::Party, government.parliament.parties[party].kind.into()),
                ))
            }
            Step::Found { name, short, motto, symbol, color, economy, customs, flags, monthly } => {
                if career.founding.is_some() || career.founded.is_some() {
                    return Err(Refusal::Already);
                }
                let promises = election_rules().campaign.promises.len();
                if *symbol > 11
                    || *color > 5
                    || *economy > 100
                    || *customs > 100
                    || flags.len() > 3
                    || flags.iter().any(|&at| usize::from(at) >= promises)
                {
                    return Err(Refusal::OutOfLimits);
                }
                let rule = system(&geography.country(country).code);
                let adults: i64 = scene.society.climates[country.index()].sizes.iter().sum();
                let cost = adults / 40 + 100_000;
                if career.savings < cost {
                    return Err(Refusal::NoMoney);
                }
                career.savings -= cost;
                career.founding = Some(Founding {
                    name: text(name, 40)?,
                    short: text(short, 6)?.to_uppercase(),
                    motto: motto.trim().chars().filter(|c| !c.is_control()).take(60).collect(),
                    symbol: *symbol,
                    color: *color,
                    economy: *economy,
                    customs: *customs,
                    flags: flags.clone(),
                    monthly: (*monthly).max(0),
                    signed: 0,
                    needed: (adults * rule.signatures / 1000).max(300),
                    since: scene.day,
                });
                Ok(scene.memory.of(Some(country), Topic::Votes))
            }
            Step::Street { monthly } => {
                if *monthly < 0 {
                    career.founding.take().ok_or(Refusal::Gone)?;
                } else {
                    career.founding.as_mut().ok_or(Refusal::Gone)?.monthly = *monthly;
                }
                Ok(scene.memory.of(Some(country), Topic::Votes))
            }
            _ => Err(Refusal::Gone),
        }
    }

    /// The day a new party has enough names.
    pub(crate) fn found(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) {
        let Some(career) = self.career.as_mut() else { return };
        let country = career.country(scene.geography);
        let Some(founding) = career.founding.take_if(|one| one.signed >= one.needed) else { return };
        let government = &mut governments.nations[country.index()];
        let parliament = &mut government.parliament;
        let average: i64 =
            career.regions.iter().map(|&known| i64::from(known)).sum::<i64>() / career.regions.len().max(1) as i64;
        let liked = (6_000 + average * 90).min(120_000);
        let before = career.party.map(usize::from);
        parliament.parties.push(Party {
            kind: FOUNDED,
            economy: founding.economy,
            customs: founding.customs,
            founded: scene.day.year(),
            leader: Some(career.person),
            members: founding.signed / 3,
            funds: founding.monthly * 4,
            liked,
            bond: 500,
            inside: false,
            past: vec![(scene.day.year(), 0)],
        });
        // Some of the old friends come too.
        for house in &mut parliament.seats {
            let come = before.map_or(0, |at| (i64::from(house[at]) * average / 4_000) as u16);
            if let Some(at) = before {
                house[at] -= come;
            }
            house.push(come);
        }
        let at = parliament.parties.len() as u8 - 1;
        if let Some(elected) = &mut government.elected {
            elected.iter_mut().for_each(|house| house.push(0));
        }
        (career.party, career.leads, career.hold, career.joined) = (Some(at), true, 820, scene.day);
        career.hold_office(crate::career::LEADS_PARTY, Place::Country(country), scene.day, 0);
        if let Some(me) = &mut governments.me {
            me.party = Some(at);
            if let Some(council) = &mut me.council {
                council.parties = parliament.parties.clone();
                council.seats.iter_mut().for_each(|house| house.push(0));
            }
        }
        career.founded = Some(founding);
        scene.write(
            News::of(EventKind::PartyFounded, country)
                .because(Because::Of(Topic::Votes))
                .about(Topic::Votes)
                .person(career.person)
                .with(EffectKind::Party, FOUNDED.into()),
        );
    }

    fn press(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, step: &Step) -> Done {
        let career = self.career.as_mut().ok_or(Refusal::NoOffice)?;
        let country = career.country(scene.geography);
        let cause = scene.memory.of(Some(country), Topic::Votes);
        let governs = governments.me.is_some();
        match step {
            Step::Press => {
                if career.press.as_ref().is_some_and(|press| scene.day.days() - press.day.days() < QUIET) {
                    return Err(Refusal::NotNow);
                }
                if !governs && career.campaign.is_none() {
                    return Err(Refusal::NoOffice);
                }
                if career.journalists.is_empty() {
                    let mut random = scene.random(stream::CAREER, 3);
                    for _ in 0..election_rules().campaign.press.len() {
                        career.journalists.push(scene.people.invent(
                            scene.geography,
                            country,
                            (28, 60),
                            scene.day,
                            cause,
                            &mut random,
                        ));
                    }
                }
                let questions = choose(&scene.view(), 5, 4, |question| governs || question.office == 0);
                career.press = Some(Press { day: scene.day, questions, said: Vec::new(), tension: 420, done: false });
                Ok(cause)
            }
            Step::Reply { choice } => {
                let speaking = i64::from(scene.traits(career.person).skills[0]);
                let press = career.press.as_mut().filter(|press| !press.done).ok_or(Refusal::Gone)?;
                let number = *press.questions.get(press.said.len()).ok_or(Refusal::Gone)?;
                let reply = reply(number, *choice)?;
                let said = say(&scene.view(), number, *choice, reply, 40 + press.said.len() as u32);
                let mut points = told(&reply.moods, speaking, 4);
                if !said.right {
                    points.iter_mut().for_each(|points| *points -= 3);
                }
                press.tension =
                    (press.tension + if reply.kind == "honest" { -70 } else { 60 } + if said.right { 0 } else { 160 })
                        .clamp(0, 1000);
                press.said.push(said);
                press.done = press.said.len() == press.questions.len();
                let done = press.done;
                career.think(&points);
                career.show(
                    scene.geography,
                    governments.me.as_ref().map_or(Place::Municipality(career.home), |me| me.place),
                    4,
                );
                governments.hear_answer(country, &points, reply.base);
                if done { Ok(self.close_press(scene)) } else { Ok(cause) }
            }
            _ => {
                let press =
                    career.press.as_mut().filter(|press| !press.done && !press.said.is_empty()).ok_or(Refusal::Gone)?;
                press.done = true;
                Ok(self.close_press(scene))
            }
        }
    }

    fn close_press(&self, scene: &mut Scene<'_>) -> EventId {
        let Some(career) = &self.career else { return EventId(0) };
        let country = career.country(scene.geography);
        let points: i64 = career.press.iter().flat_map(|press| &press.said).map(|said| i64::from(said.points)).sum();
        scene.write(
            News::of(EventKind::PressHeard, country)
                .because(Because::Of(Topic::Government))
                .person(career.person)
                .with(EffectKind::Worked, i64::from(points > 0)),
        )
    }

    fn cause(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, step: &Step) -> Done {
        let career = self.career.as_mut().ok_or(Refusal::NoOffice)?;
        let country = career.country(scene.geography);
        let rules = election_rules();
        let traits = scene.traits(career.person);
        let speaking = i64::from(traits.skills[0]);
        let home = scene.geography.municipalities.regions[career.home.index()];
        match step {
            Step::Movement { number, how } => {
                let one = self
                    .movements
                    .iter_mut()
                    .find(|one| one.number == *number && one.country == country)
                    .ok_or(Refusal::Gone)?;
                let cause = rules.cause(one.cause).ok_or(Refusal::Gone)?;
                let close = movement::closeness(cause, &traits.beliefs);
                let crowd = cause.crowd();
                let mut points = [0; CROWDS];
                match how {
                    0 => {
                        // Who does not believe in it is not believed.
                        one.bond = (one.bond + close / 9 - 30).clamp(0, 1000);
                        one.strength = (one.strength + 15 + speaking / 5).min(1000);
                        points[crowd] = if close > 400 { 5 } else { -2 };
                        career.show(scene.geography, Place::Region(home), 2 + one.strength / 200);
                    }
                    1 => one.bond = (one.bond + 40 + i64::from(traits.skills[1]) / 3).min(1000),
                    2 => {
                        let cost = career.savings / 10;
                        if cost < 5_000 {
                            return Err(Refusal::NoMoney);
                        }
                        career.savings -= cost;
                        one.bond = (one.bond + 70).min(1000);
                        one.strength = (one.strength + 25).min(1000);
                    }
                    3 => {
                        if one.led {
                            return Err(Refusal::Already);
                        }
                        if one.bond < 620 || close < 380 {
                            return Err(Refusal::NotWanted);
                        }
                        self.movements.iter_mut().for_each(|one| one.led = false);
                        if let Some(one) = self.movements.iter_mut().find(|one| one.number == *number) {
                            one.led = true;
                        }
                        career.hold_office(crate::career::LEADS_MOVEMENT, Place::Country(country), scene.day, 0);
                    }
                    4 => {
                        let me = governments.me.as_ref().ok_or(Refusal::NoOffice)?;
                        if !me.governs(scene.rules) {
                            return Err(Refusal::NotYourPower);
                        }
                        one.bond = (one.bond + 90).min(1000);
                        one.strength = one.strength * 82 / 100;
                        points[crowd] = 4;
                    }
                    _ => {
                        one.bond = (one.bond - 220).max(0);
                        one.strength = (one.strength + if close < 300 { 10 } else { 35 }).min(1000);
                        points = [2; CROWDS];
                        points[crowd] = -8;
                    }
                }
                career.think(&points);
                Ok(scene.memory.of(Some(country), Topic::Mood))
            }
            Step::Create { cause, name } => {
                let cause = rules.cause(*cause).ok_or(Refusal::Gone)?;
                if self.movements.iter().any(|one| one.country == country && (one.led || one.cause == cause.number)) {
                    return Err(Refusal::Already);
                }
                let strength = 90 + movement::reason(&scene.view(), country, cause) * 2 + i64::from(career.town) / 6;
                let event = movement::begin(
                    scene,
                    &mut self.movements,
                    &mut self.next,
                    country,
                    cause,
                    strength,
                    text(name, 40)?,
                    900,
                );
                if let Some(one) = self.movements.last_mut() {
                    one.led = true;
                }
                career.hold_office(crate::career::LEADS_MOVEMENT, Place::Country(country), scene.day, 0);
                Ok(event)
            }
            Step::Rally { number, region, money } => {
                let one = self
                    .movements
                    .iter_mut()
                    .find(|one| one.number == *number && one.country == country)
                    .ok_or(Refusal::Gone)?;
                let cause = rules.cause(one.cause).ok_or(Refusal::Gone)?;
                let known = i64::from(*career.regions.get(*region as usize).ok_or(Refusal::Gone)?);
                if *money < 0 || *money > career.savings {
                    return Err(Refusal::NoMoney);
                }
                career.savings -= money;
                let people = crowd_of(&scene.view(), country, *region as usize, one, known, *money);
                let mut random = scene.random(stream::CAREER, one.number | 1 << 21);
                let came = people * (70 + i64::from(random.below(61))) / 100;
                let first = scene.geography.regions_of(country).start;
                let place = Place::Region(sp_core::RegionId::from_index(first + *region as usize));
                one.strength = (one.strength + 30 + (came / 2_000).min(60)).min(1000);
                one.bond = (one.bond + 40).min(1000);
                one.shown = scene.day;
                let why = one.event;
                career.show(scene.geography, place, 8 + (came / 1_500).min(45));
                let mut points = [0; CROWDS];
                points[cause.crowd()] = 6;
                career.think(&points);
                let event = movement::march(scene, country, cause, came, why);
                if governments.me.as_ref().is_none_or(|me| me.place != Place::Country(country)) {
                    let said = &mut governments.nations[country.index()].said[cause.crowd()];
                    *said = (*said - 5).max(-150);
                }
                Ok(event)
            }
            _ => Err(Refusal::Gone),
        }
    }

    fn prepare(&mut self, scene: &mut Scene<'_>, governments: &Governments, step: &Step) -> Done {
        let career = self.career.as_mut().ok_or(Refusal::NoOffice)?;
        let country = career.country(scene.geography);
        let event = scene.memory.of(Some(country), Topic::Votes);
        let transition = career.transition.as_mut().ok_or(Refusal::Gone)?;
        match step {
            Step::LookFor { body } => {
                scene.rules.body(*body).ok_or(Refusal::Gone)?;
                transition.names.retain(|one| one.body != *body);
                let mut random = scene.random(stream::CAREER, 1 << 22 | u32::from(*body));
                let parties = governments.nations[country.index()].parliament.parties.len() as u32;
                for at in 0..4 {
                    let person = scene.people.invent(scene.geography, country, (32, 68), scene.day, event, &mut random);
                    let party = match at {
                        0 => None,
                        1 => career.party,
                        _ => Some(random.below(parties) as u8),
                    };
                    transition.names.push(Name { body: *body, person, party });
                }
            }
            Step::Pick { body, person } => {
                let one = *transition
                    .names
                    .iter()
                    .find(|one| one.body == *body && one.person.0 == *person)
                    .ok_or(Refusal::Gone)?;
                transition.picks.retain(|one| one.body != *body);
                transition.picks.push(one);
                transition.names.retain(|one| one.body != *body);
            }
            Step::Priority { law, on } => {
                scene.rules.law(*law).ok_or(Refusal::Gone)?;
                transition.first.retain(|one| one != law);
                if *on {
                    if transition.first.len() >= 3 {
                        return Err(Refusal::OutOfLimits);
                    }
                    transition.first.push(*law);
                }
            }
            _ => {
                if transition.asked >= 3 {
                    return Err(Refusal::Already);
                }
                transition.asked += 1;
                transition.helps = (transition.helps + 90).min(1000);
            }
        }
        Ok(event)
    }

    fn ally(&mut self, scene: &mut Scene<'_>, candidate: u8) -> Done {
        let career = self.career.as_mut().ok_or(Refusal::NoOffice)?;
        let campaign = career.campaign.as_mut().ok_or(Refusal::Gone)?;
        let race = self.races.iter_mut().find(|race| race.number == campaign.race).ok_or(Refusal::Gone)?;
        let (Some(_), Some(you)) = (race.runoff, race.you) else { return Err(Refusal::NotNow) };
        if race.standing().contains(&candidate) || race.allies.contains(&candidate) {
            return Err(Refusal::Already);
        }
        let other = race.candidates.get(usize::from(candidate)).ok_or(Refusal::Gone)?.clone();
        let mine = &race.candidates[usize::from(you)];
        let far = (i64::from(other.economy) - i64::from(mine.economy)).abs() * 6 / 10
            + (i64::from(other.customs) - i64::from(mine.customs)).abs() * 4 / 10;
        let bargaining = i64::from(scene.traits(career.person).skills[1]);
        race.allies.push(candidate);
        if far * 2 > 55 + bargaining / 2 {
            return Err(Refusal::NotWanted);
        }
        // Part of who voted for them follows, and the ones closest in ideas more.
        let share = race.share(candidate);
        race.candidates[usize::from(you)].base += part(share, 550_000);
        Ok(scene.memory.of(Some(race.country), Topic::Votes))
    }

    /// Asks to count again. Whoever wins with it takes the office on the day it begins.
    fn contest(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
    ) -> Result<(EventId, Option<(Place, PersonId)>), Refusal> {
        let (number, _) = self.lost(scene.day).ok_or(Refusal::NotNow)?;
        let race = self.races.iter_mut().find(|race| race.number == number).ok_or(Refusal::Gone)?;
        if race.recount.is_some() {
            return Err(Refusal::Already);
        }
        let (Some(you), Some(winner)) = (race.you, race.winner) else { return Err(Refusal::NotNow) };
        let gap = race.share(winner) - race.share(you);
        // A recount moves a few votes in a thousand. Only a very close vote changes.
        let mut random = scene.random(stream::RACES, race.number | 1 << 28);
        let moved = i64::from(random.below(2_400)) - 1_100;
        race.recount = Some(moved > gap);
        let (country, cause) = (race.country, race.event);
        let mut news = News::of(EventKind::VoteContested, country)
            .because(Because::Event(cause))
            .about(Topic::Votes)
            .with(EffectKind::Worked, i64::from(moved > gap));
        if let Some(career) = &self.career {
            news = news.person(career.person);
        }
        let event = scene.write(news);
        let elected = if moved > gap { self.overturn(scene, governments, number) } else { None };
        Ok((event, elected))
    }

    /// The last race the player lost, while there is still time to say something about it.
    pub fn lost(&self, today: Date) -> Option<(u32, EventId)> {
        let fall = self.career.as_ref()?.falls.last().filter(|fall| fall.kind == FallKind::Lost as u8)?;
        (today.days() - fall.day.days() <= 15).then_some(())?;
        fall.race.map(|race| (race, fall.event))
    }

    /// A race that was lost is won after all.
    pub fn overturn(
        &mut self,
        scene: &Scene<'_>,
        governments: &mut Governments,
        number: u32,
    ) -> Option<(Place, PersonId)> {
        let race = self.races.iter_mut().find(|race| race.number == number)?;
        let you = race.you?;
        if race.starts <= scene.day {
            return None;
        }
        race.winner = Some(you);
        let person = race.candidates[usize::from(you)].person;
        if race.seat() == Seat::Head {
            governments.nations[race.country.index()].coming = race.candidates[usize::from(you)].party;
        }
        let (seat, place, starts) = (race.seat, race.place, race.starts);
        let career = self.career.as_mut()?;
        career.falls.retain(|fall| fall.race != Some(number));
        if career.held.last().is_some_and(|held| !held.won && held.place == place && held.seat == seat) {
            career.held.pop();
        }
        let leaves = scene.offices.holder(scene.geography, place).map(|(person, ..)| person);
        career.transition = Some(Transition {
            race: number,
            seat,
            starts,
            leaves: leaves.filter(|&other| other != person),
            names: Vec::new(),
            picks: Vec::new(),
            first: Vec::new(),
            helps: 250,
            asked: 0,
        });
        Some((place, person))
    }
}

/// How many would come to an act of a movement in a region.
pub fn crowd_of(
    scene: &View<'_>,
    country: sp_core::CountryId,
    region: usize,
    one: &movement::Movement,
    known: i64,
    money: i64,
) -> i64 {
    let first = scene.geography.regions_of(country).start;
    let people = scene
        .population
        .of_towns(scene.geography.municipalities_of_region(sp_core::RegionId::from_index(first + region)))
        as i64;
    let drawn = one.strength * 2 + known + (money / 1_000).isqrt() * 6;
    (scale(people, drawn, 4_500_000)).max(20)
}

pub(crate) fn reply(number: u8, choice: u8) -> Result<&'static Reply, Refusal> {
    election_rules()
        .question(number)
        .and_then(|question| question.answers.get(usize::from(choice)))
        .ok_or(Refusal::Gone)
}

/// Whether what was said is found right, and what it moved in general.
pub(crate) fn say(scene: &View<'_>, number: u8, choice: u8, reply: &Reply, entity: u32) -> Said {
    let mut random = scene.random(stream::CAREER, 1 << 23 | entity << 8 | u32::from(number));
    let right = !random.chance(reply.risk as u32, 100);
    let mean = reply.moods.0.iter().sum::<i64>() / CROWDS as i64;
    Said { question: number, choice, right, points: (mean - if right { 0 } else { 12 }) as i16 }
}

/// Different questions, by chance.
pub(crate) fn choose(
    scene: &View<'_>,
    count: usize,
    entity: u32,
    fits: impl Fn(&crate::rules::Question) -> bool,
) -> Vec<u8> {
    let mut all: Vec<u8> =
        election_rules().questions.iter().filter(|question| fits(question)).map(|question| question.number).collect();
    let mut random = scene.random(stream::CAREER, 1 << 24 | entity);
    for at in (1..all.len()).rev() {
        all.swap(at, random.below(at as u32 + 1) as usize);
    }
    all.truncate(count);
    all
}

/// Money that arrives with the week.
pub(crate) fn offer(scene: &View<'_>, number: u32, limit: i64, fame: i64) -> Offer {
    let mut random = scene.random(stream::CAREER, 1 << 25 | number);
    let kind = [0, 0, 1, 2, 3][random.below(5) as usize];
    let size = i64::from(20 + random.below(60)) * (400 + fame) / 1_000;
    let amount = match kind {
        0 => scale(limit, size, 2_600),
        2 => scale(limit, size, 2_000),
        _ => scale(limit, size, 900),
    };
    // One person can give a part of what they earn, and companies nothing at all in most places.
    let legal = match kind {
        0 | 2 => true,
        1 => random.chance(1, 2),
        _ => false,
    };
    Offer { number, kind, amount, legal, until: scene.day.plus_days(10) }
}
