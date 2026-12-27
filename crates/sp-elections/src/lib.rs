//! Voters, races and campaigns: how somebody gets an office, keeps it or loses it, and what people organize for without one.

pub mod career;
pub mod movement;
pub mod race;
pub mod rules;
pub mod step;
pub mod voters;

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, Event, EventId, EventKind, News, PersonId, Place, Topic, part, toward,
};
use sp_geo::Geography;
use sp_government::{Governments, Scene, View};
use sp_politics::Tier;
use sp_politics::system::Outcome;

pub use career::Career;
use career::{Debate, Fall, FallKind, Held, LEADS_MOVEMENT, Stop, Transition};
pub use movement::Movement;
pub use race::{Race, Seat};
pub use rules::{CROWDS, election_rules};
pub use step::Step;
use step::{choose, offer, reply, say, told};

/// Candidates are known this many days before the vote.
const OPENS: i32 = 160;
/// Days between the two rounds, when the calendar allows it.
const BETWEEN: i32 = 28;
/// Races of the country of the player that are kept.
const KEPT: usize = 24;

/// What somebody else has to do because of a vote or of a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Somebody won a second round.
    Elect(Place, PersonId),
    /// Somebody leaves an office before the end.
    Vacate(Place),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Elections {
    pub races: Vec<Race>,
    pub career: Option<Career>,
    pub movements: Vec<Movement>,
    pub next: u32,
}

codec!(Elections { races, career, movements, next });

/// A race that a player is in: which candidate they are, and how a list went for them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub race: u32,
    pub you: Option<u8>,
    pub mine: Option<race::Mine>,
}

codec!(Run { race, you, mine });

impl Elections {
    /// The people of each region of a country.
    pub fn weights(&self, scene: &View<'_>, country: CountryId) -> Vec<u64> {
        voters::regions(scene, country).into_iter().map(|(_, towns)| scene.population.of_towns(towns)).collect()
    }

    pub fn race(&self, number: u32) -> Option<&Race> {
        self.races.iter().find(|race| race.number == number)
    }

    fn home(&self, geography: &Geography) -> Option<CountryId> {
        self.career.as_ref().map(|career| career.country(geography))
    }

    /// The first day of somebody who plays. Who has an office from the beginning is already known.
    pub fn begin(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        person: PersonId,
        home: sp_core::MunicipalityId,
    ) {
        let seat = governments.me.as_ref().and_then(|me| Seat::read(&me.office));
        let mut career = Career::new(scene.geography, person, home, scene.day, seat);
        let country = career.country(scene.geography);
        career.savings = scene.economy.nations[country.index()].average_wage() * 3 / 2;
        career.party = governments.me.as_ref().and_then(|me| me.party);
        if let Some(me) = &mut governments.me {
            career.serving = seat.map(|seat| (seat as u8, me.place));
            if let Some(seat) = seat {
                career.hold_office(seat as u8, me.place, scene.day, 0);
                career.hold = 420;
            }
        }
        let weights = self.weights(&scene.view(), country);
        if let Some(me) = &mut governments.me {
            me.fame = career.known(scene.geography, me.place, &weights);
            career.synced = me.fame;
        }
        self.career = Some(career);
    }

    pub(crate) fn open(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &Governments,
        (country, seat, place): (CountryId, Seat, Place),
        days: (Date, Date),
    ) -> Option<u32> {
        let number = self.next;
        let mut race = Race::open(scene, governments, number, (country, seat, place), days)?;
        self.next += 1;
        if seat.governs() {
            let mut news = News::of(EventKind::CampaignBegan, country)
                .because(Because::Of(Topic::Government))
                .about(Topic::Votes)
                .with(EffectKind::Seat, seat as i64)
                .with(EffectKind::Offices, race.candidates.len() as i64);
            news.place = place;
            race.event = scene.write(news);
        }
        self.races.push(race);
        Some(number)
    }

    /// Candidates of the votes that are coming: of every country, and of the region and the town of the player.
    fn open_races(&mut self, scene: &mut Scene<'_>, governments: &Governments) {
        let home = self.career.as_ref().map(|career| career.home);
        for country in scene.lived() {
            if governments.nations[country.index()].suspended {
                continue;
            }
            let mine = home.filter(|&town| scene.geography.country_of(town) == country);
            for seat in [Seat::Head, Seat::Governor, Seat::Mayor] {
                let place = match (seat, mine) {
                    (Seat::Head, _) => Place::Country(country),
                    (_, Some(town)) => seat.place(&scene.view(), town),
                    _ => continue,
                };
                let rule = seat.tier().rule(&scene.geography.country(country).offices);
                let Some(vote) = rule.vote else { continue };
                let day = vote.after(scene.day);
                let waits = day.days() - scene.day.days();
                let known =
                    self.races.iter().any(|race| race.seat == seat as u8 && race.place == place && race.day == day);
                if waits <= OPENS && waits > 20 && !known && scene.offices.holder(scene.geography, place).is_some() {
                    self.open(scene, governments, (country, seat, place), (day, rule.starts_after(day)));
                }
            }
        }
    }

    /// Counts the votes of today, before anybody takes an office.
    pub fn count(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) -> Vec<Order> {
        let mut orders = Vec::new();
        self.dress(&scene.view(), governments);
        // Who took the power by force called the votes off.
        let off = |country: CountryId| governments.nations[country.index()].suspended;
        if let Some(career) = &mut self.career
            && off(career.country(scene.geography))
        {
            career.campaign = None;
        }
        self.races.retain(|race| race.winner.is_some() || !off(race.country));
        for country in scene
            .lived()
            .into_iter()
            .filter(|country| !governments.nations[country.index()].suspended)
            .collect::<Vec<_>>()
        {
            let votes = scene.geography.country(country).offices.legislature.vote;
            if votes.is_some_and(|vote| vote.is_on(scene.day)) {
                let push = self.career.as_ref().filter(|career| career.country(scene.geography) == country).and_then(
                    |career| {
                        let campaign = career.campaign.as_ref()?;
                        Some((career.party?, std::array::from_fn(|crowd| i64::from(campaign.push[crowd]))))
                    },
                );
                if let Some((seats, _)) = race::elect_parliament(&scene.view(), governments, country, push) {
                    governments.nations[country.index()].elected = Some(seats);
                }
            }
        }
        let home = self.home(scene.geography);
        for at in 0..self.races.len() {
            if self.races[at].next() != scene.day || !self.races[at].is_open(scene.day) {
                continue;
            }
            let race = &mut self.races[at];
            if !race.seat().governs() {
                let career = self.career.as_ref();
                let strength = career.map_or(50, |career| list_strength(career, race));
                race.count_list(&scene.view(), &governments.nations[race.country.index()].parliament, strength);
                self.after_list(scene, at);
                continue;
            }
            // Who chooses the head through the parliament looks at the seats.
            let outcome = race.vote(&scene.view(), home == Some(race.country));
            let head = race.seat() == Seat::Head;
            let system = sp_politics::system::system(&scene.geography.country(race.country).code);
            let by_seats = head && system.head == sp_politics::system::HeadSystem::Parliament;
            let outcome = match &governments.nations[race.country.index()].elected {
                Some(seats) if by_seats => (0..race.candidates.len())
                    .max_by_key(|&at| {
                        let own = race.candidates[at]
                            .party
                            .map_or(0, |party| seats[0].get(usize::from(party)).copied().unwrap_or(0));
                        (own, std::cmp::Reverse(at))
                    })
                    .map(Outcome::Won),
                _ => outcome,
            };
            let first = race.rounds.len() == 1;
            match outcome {
                Some(Outcome::Won(winner)) => {
                    race.winner = Some(winner as u8);
                    if !first {
                        orders.push(Order::Elect(race.place, race.candidates[winner].person));
                    }
                }
                Some(Outcome::Runoff(a, b)) => {
                    let room = (race.starts.days() - scene.day.days() - 3) / 2;
                    let day = scene.day.plus_days(BETWEEN.min(room).max(1));
                    race.runoff = Some(day);
                    let people = vec![race.candidates[a].person, race.candidates[b].person];
                    let mut news = News::of(EventKind::RunoffCalled, race.country)
                        .because(Because::Event(race.event))
                        .about(Topic::Votes)
                        .with(EffectKind::Seat, i64::from(race.seat))
                        .with(EffectKind::Share, race.share(a as u8))
                        .with(EffectKind::Second, race.share(b as u8));
                    (news.place, news.people) = (race.place, people);
                    race.event = scene.write(news);
                }
                None => {}
            }
            if race.winner.is_some() {
                self.decided(scene, governments, at);
            }
        }
        orders
    }

    /// Who won an office today, for whoever fills them.
    pub fn chosen(&self, place: Place, day: Date) -> Option<PersonId> {
        let race = self.races.iter().find(|race| race.place == place && race.day == day && race.seat().governs())?;
        let first = race.rounds.first().filter(|round| round.day == day)?;
        let leader = (0..first.votes.len()).max_by_key(|&at| (first.votes[at], std::cmp::Reverse(at)))?;
        let best = race.winner.unwrap_or(first.runners[leader]);
        Some(race.candidates[usize::from(best)].person)
    }

    fn decided(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, at: usize) {
        let race = &mut self.races[at];
        let Some(winner) = race.winner else { return };
        let one = &race.candidates[usize::from(winner)];
        if race.seat() == Seat::Head {
            governments.nations[race.country.index()].coming = one.party;
        }
        let round = race.rounds.last();
        let second = round.and_then(|round| {
            let mut order: Vec<usize> = (0..round.votes.len()).filter(|&at| round.runners[at] != winner).collect();
            order.sort_by_key(|&at| std::cmp::Reverse(round.votes[at]));
            order.first().map(|&at| round.runners[at])
        });
        let kind = one.party.and_then(|party| {
            governments.nations[race.country.index()].parliament.parties.get(usize::from(party)).map(|party| party.kind)
        });
        let mut news = News::of(EventKind::RaceDecided, race.country)
            .because(Because::Event(race.event))
            .because(Because::Of(Topic::Mood))
            .about(Topic::Votes)
            .person(one.person)
            .with(EffectKind::Seat, i64::from(race.seat))
            .with(EffectKind::Share, race.share(winner));
        news.place = race.place;
        if let Some(second) = second {
            news =
                news.with(EffectKind::Second, race.share(second)).person(race.candidates[usize::from(second)].person);
        }
        if let Some(kind) = kind {
            news = news.with(EffectKind::Party, kind.into());
        }
        race.event = scene.write(news);
        self.result(scene, at);
    }

    /// What the result of a race means for the player who was in it.
    fn result(&mut self, scene: &mut Scene<'_>, at: usize) {
        let race = &self.races[at];
        let Some(winner) = race.winner else { return };
        let (event, won, seat, place, starts) =
            (race.event, race.you == Some(winner), race.seat, race.place, race.starts);
        let votes = race.rounds.last().map_or(0, |round| {
            round.runners.iter().position(|&one| Some(one) == race.you).map_or(0, |at| round.votes[at])
        });
        let number = race.number;
        if race.you.is_none() {
            return;
        }
        let leaves = scene.offices.holder(scene.geography, place).map(|(person, ..)| person);
        let Some(career) = self.career.as_mut() else { return };
        if won {
            career.transition = Some(Transition {
                race: number,
                seat,
                starts,
                leaves: leaves.filter(|&person| person != career.person),
                names: Vec::new(),
                picks: Vec::new(),
                first: Vec::new(),
                helps: 380,
                asked: 0,
            });
            career.show(scene.geography, place, 60);
        } else {
            career.held.push(Held { seat, place, from: scene.day, to: Some(scene.day), votes, won: false });
            career.falls.push(Fall {
                kind: FallKind::Lost as u8,
                seat,
                place,
                day: scene.day,
                event,
                race: Some(number),
                seen: false,
            });
            // Who loses with many votes is known by many.
            career.show(scene.geography, place, 25);
        }
        career.close_campaign();
    }

    /// The seat of the player in a list, or not.
    fn after_list(&mut self, scene: &mut Scene<'_>, at: usize) {
        let race = &self.races[at];
        let (Some(mine), Some(career)) = (race.mine, self.career.as_mut()) else { return };
        let won = race.won_by_you();
        let mut news = News::of(EventKind::RaceDecided, race.country)
            .because(Because::Of(Topic::Votes))
            .about(Topic::Votes)
            .with(EffectKind::Seat, i64::from(race.seat))
            .with(EffectKind::Yes, mine.votes.into())
            .with(EffectKind::Worked, i64::from(won));
        news.place = race.place;
        news = news.person(career.person);
        let event = scene.write(news);
        if won {
            career.show(scene.geography, race.place, 30);
        } else {
            career.held.push(Held {
                seat: race.seat,
                place: race.place,
                from: scene.day,
                to: Some(scene.day),
                votes: mine.votes.into(),
                won: false,
            });
            career.falls.push(Fall {
                kind: FallKind::Lost as u8,
                seat: race.seat,
                place: race.place,
                day: scene.day,
                event,
                race: Some(race.number),
                seen: false,
            });
        }
        career.close_campaign();
        self.races[at].event = event;
    }

    /// What the player looks like to voters today, from who knows them, what they said and what they spend.
    pub(crate) fn dress(&mut self, scene: &View<'_>, governments: &Governments) {
        let Some(career) = &self.career else { return };
        let Some(campaign) = &career.campaign else { return };
        let Some(race) = self.races.iter_mut().find(|race| race.number == campaign.race) else { return };
        let Some(you) = race.you else { return };
        let rules = election_rules();
        let tone = &rules.campaign.tones[usize::from(campaign.tone)].moods.0;
        // The more is promised, the less each promise is worth.
        let worth = 100 / (3 + campaign.promises.len().saturating_sub(3) as i64);
        let push: Vec<i16> = (0..CROWDS)
            .map(|crowd| {
                let promised: i64 = campaign
                    .promises
                    .iter()
                    .map(|&at| rules.campaign.promises[usize::from(at)].moods.0[crowd] * worth / 100)
                    .sum();
                (i64::from(career.opinion[crowd]) + i64::from(campaign.push[crowd]) + tone[crowd] / 2 + promised)
                    .clamp(-300, 300) as i16
            })
            .collect();
        let home = race.home_region(scene);
        let own = career.region_at(scene.geography, home);
        let town = matches!(race.place, Place::Municipality(_));
        let local: Vec<i16> = career
            .regions
            .iter()
            .zip(&campaign.local)
            .enumerate()
            .map(|(at, (&known, &local))| {
                let known = if town && Some(at) == own { career.town } else { known };
                ((i64::from(known) - 300) * 13 / 100 + i64::from(local)) as i16
            })
            .collect();
        let vice = campaign.vice.and_then(|vice| vice.party).map_or(0, |party| {
            governments.nations[race.country.index()]
                .parliament
                .parties
                .get(usize::from(party))
                .map_or(0, |party| party.liked * 3 / 10)
        });
        let listed = !race.seat().governs();
        let candidate = &mut race.candidates[usize::from(you)];
        if listed {
            // One name moves a list only a little.
            candidate.push = push.iter().map(|points| points / 6).collect();
            candidate.local = local.iter().map(|points| (*points / 8).max(0)).collect();
        } else {
            (candidate.push, candidate.local) = (push, local);
            let party = candidate
                .party
                .and_then(|at| governments.nations[race.country.index()].parliament.parties.get(usize::from(at)));
            if race.runoff.is_none() {
                candidate.base = party.map_or(20_000, |party| party.liked) + vice;
            }
        }
        candidate.spent = campaign.spent;
    }

    /// A day after everything else: what was read, who begins, the campaign, and once a month the movements.
    pub fn day(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        news: &[(EventId, Event)],
    ) -> Vec<Order> {
        let mut orders = Vec::new();
        let (_, _, of_month) = scene.day.parts();
        for (_, event) in news {
            if event.kind == EventKind::LawPassed
                && let Place::Country(country) = event.place
                && let Some(law) = event.effects.iter().find(|effect| effect.what == EffectKind::Law)
                && let Some(law) = scene.rules.law(law.amount as u16)
            {
                movement::answered(&mut self.movements, country, &law.id);
            }
        }
        self.listen(scene, governments, news, &mut orders);
        if of_month == 5 {
            self.open_races(scene, governments);
            self.forget(&scene.view());
        }
        self.dress(&scene.view(), governments);
        let week = scene.day.days().rem_euclid(7) == 1;
        let home = self.home(scene.geography);
        let institutes = election_rules().campaign.institutes.len() as u32 - 1;
        for race in &mut self.races {
            if Some(race.country) != home || !race.is_open(scene.day) || !race.seat().governs() {
                continue;
            }
            let left = race.next().days() - scene.day.days();
            let turn = (scene.day.days().rem_euclid(7 * institutes as i32) / 7) as u8;
            if (week && left < 80) || (of_month == 6 && left >= 80) {
                race.ask(&scene.view(), turn);
            }
            if week {
                drift(&scene.view(), race);
            }
        }
        self.campaign_day(scene, week);
        if of_month == 5 {
            self.month(scene, governments);
        }
        self.leave(scene, governments, news);
        orders
    }

    /// The day of a player who was not in their place while the world lived it.
    pub fn seat_day(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        news: &[(EventId, Event)],
    ) -> Vec<Order> {
        let mut orders = Vec::new();
        self.listen(scene, governments, news, &mut orders);
        // The votes were counted while somebody else was in the place. What they mean for this player is seen now.
        let counted = |race: &Race| {
            race.you.is_some()
                && race.seat().governs()
                && race.winner.is_some()
                && race.rounds.last().is_some_and(|round| round.day == scene.day)
        };
        for at in (0..self.races.len()).filter(|&at| counted(&self.races[at])).collect::<Vec<_>>() {
            self.result(scene, at);
        }
        self.campaign_day(scene, scene.day.days().rem_euclid(7) == 1);
        self.dress(&scene.view(), governments);
        if scene.day.parts().2 == 5 {
            self.open_races(scene, governments);
            self.career_month(scene, governments);
        }
        self.leave(scene, governments, news);
        orders
    }

    /// Which races a player is in, taken out of them for who comes next.
    pub fn take_runs(&mut self) -> Vec<Run> {
        self.races
            .iter_mut()
            .filter(|race| race.you.is_some() || race.mine.is_some())
            .map(|race| Run { race: race.number, you: race.you.take(), mine: race.mine.take() })
            .collect()
    }

    pub fn put_runs(&mut self, runs: Vec<Run>) {
        for run in runs {
            if let Some(race) = self.races.iter_mut().find(|race| race.number == run.race) {
                (race.you, race.mine) = (run.you, run.mine);
            }
        }
    }

    /// What happened today that changes the life of the player.
    fn listen(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        news: &[(EventId, Event)],
        orders: &mut Vec<Order>,
    ) {
        for (id, event) in news {
            let Some(career) = &self.career else { continue };
            if event.kind == EventKind::TookOffice && event.people.first() == Some(&career.person) {
                let seat = match event.place {
                    Place::Country(_) => Seat::Head,
                    Place::Region(_) => Seat::Governor,
                    _ => Seat::Mayor,
                };
                self.enter(scene, governments, seat, event.place, *id);
            }
        }
        // Seats of lists begin with the term of their tier.
        let Some(career) = &self.career else { return };
        let country = career.country(scene.geography);
        for tier in [Tier::Legislature, Tier::Region, Tier::Municipality] {
            let rule = tier.rule(&scene.geography.country(country).offices);
            let begins = rule
                .vote
                .and_then(|vote| vote.latest(scene.day))
                .is_some_and(|last| rule.starts_after(last) == scene.day);
            if !begins {
                continue;
            }
            let won = self
                .races
                .iter()
                .find(|race| {
                    race.starts == scene.day
                        && race.country == country
                        && !race.seat().governs()
                        && race.seat().tier() == tier
                        && race.won_by_you()
                })
                .map(|race| (race.seat(), race.place, race.event));
            let now = governments.me.as_ref().and_then(|me| Seat::read(&me.office).map(|seat| (seat, me.place)));
            match won {
                Some((seat, place, event)) => {
                    if let Some((_, at)) = now.filter(|(before, _)| before.governs()) {
                        orders.push(Order::Vacate(at));
                    }
                    self.enter(scene, governments, seat, place, event);
                }
                None => {
                    if now.is_some_and(|(seat, _)| !seat.governs() && seat.tier() == tier) {
                        governments.me = None;
                    }
                }
            }
        }
    }

    /// The first day in an office.
    fn enter(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        seat: Seat,
        place: Place,
        event: EventId,
    ) {
        let Some(career) = self.career.as_mut() else { return };
        let transition = career.transition.take();
        let same = governments.me.as_ref().is_some_and(|me| me.place == place && me.office == seat.id());
        if !same {
            if let Some((before, _)) = career.serving {
                career.close(before, scene.day);
            }
            let votes = self
                .races
                .iter()
                .rev()
                .find(|race| race.seat == seat as u8 && race.place == place && race.won_by_you());
            let votes = votes.and_then(|race| {
                let you = race.you?;
                race.mine.map(|mine| u64::from(mine.votes)).or_else(|| {
                    let round = race.rounds.last()?;
                    round.runners.iter().position(|&at| at == you).map(|at| round.votes[at])
                })
            });
            career.hold_office(seat as u8, place, scene.day, votes.unwrap_or(0));
            governments.take_office(scene, career.person, seat.id(), place, event);
        }
        let country = career.country(scene.geography);
        let weights = voters::regions(&scene.view(), country)
            .into_iter()
            .map(|(_, towns)| scene.population.of_towns(towns))
            .collect::<Vec<_>>();
        if let Some(me) = &mut governments.me {
            me.party = career.party;
            me.fame = career.known(scene.geography, place, &weights);
            career.synced = me.fame;
        }
        career.serving = Some((seat as u8, place));
        if let Some(transition) = transition {
            governments.bring(scene, country, &transition.picks, event);
            if let Some(me) = &mut governments.me {
                // Who prepared the days before begins with more strength.
                me.capital = (me.capital + i64::from(transition.helps) * 40).min(100_000);
            }
            if !transition.first.is_empty() {
                (career.promised, career.judged) = (transition.first, Some(scene.day.plus_days(200)));
            }
        }
    }

    /// Sees whether the player is still where they were yesterday.
    fn leave(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, news: &[(EventId, Event)]) {
        let country = self.home(scene.geography);
        let Some((career, country)) = self.career.as_mut().zip(country) else { return };
        let weights: Vec<u64> = voters::regions(&scene.view(), country)
            .into_iter()
            .map(|(_, towns)| scene.population.of_towns(towns))
            .collect();
        if let Some(me) = &mut governments.me {
            // What was done in the office is known here, and what was done outside is known there.
            let changed = me.fame - career.synced;
            if changed != 0 {
                career.show(scene.geography, me.place, changed);
            }
            me.fame = career.known(scene.geography, me.place, &weights);
            career.synced = me.fame;
            return;
        }
        let Some((seat, place)) = career.serving.take() else { return };
        career.close(seat, scene.day);
        let fell = news.iter().any(|(_, event)| event.kind == EventKind::GovernmentFell && event.place == place);
        let kind = match career.left.take() {
            Some(kind) => kind,
            None if fell => FallKind::Fell as u8,
            None => FallKind::Ended as u8,
        };
        let mut news = News::of(EventKind::OfficeLost, country)
            .because(Because::Of(Topic::Government))
            .because(Because::Of(Topic::Votes))
            .person(career.person)
            .with(EffectKind::Seat, seat.into());
        news.place = place;
        let event = scene.write(news);
        // The day of a lost vote was already told.
        let told =
            career.falls.last().is_some_and(|fall| fall.seat == seat && scene.day.days() - fall.day.days() < 200);
        if !told {
            career.falls.push(Fall {
                kind,
                seat,
                place,
                day: scene.day,
                event,
                race: None,
                seen: kind == FallKind::Resigned as u8,
            });
        }
        (career.promised, career.judged) = (Vec::new(), None);
    }

    fn month(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) {
        let home = self.home(scene.geography);
        movement::month(scene, governments, &mut self.movements, &mut self.next, home);
        self.career_month(scene, governments);
    }

    fn career_month(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) {
        let Some(career) = self.career.as_mut() else { return };
        let country = career.country(scene.geography);
        let skills = scene.traits(career.person).skills;
        career.strength = (career.strength + 16_000 + i64::from(skills[4]) * 80).min(100_000);
        let wage = scene.economy.nations[country.index()].average_wage();
        career.savings += wage / 60 + if governments.me.is_some() { wage / 12 } else { 0 };
        // What nobody repeats is forgotten.
        let serves = governments.me.is_some();
        let own = career.region_at(scene.geography, scene.geography.municipalities.regions[career.home.index()]);
        for (at, known) in career.regions.iter_mut().enumerate() {
            let floor = if Some(at) == own { 15 } else { 0 };
            if !serves {
                *known = toward((*known).into(), floor, 70) as i16;
            }
        }
        career.opinion.iter_mut().for_each(|points| *points = toward((*points).into(), 0, 24) as i16);
        // A large office is seen from far away.
        if let Some((seat, place)) = career.serving.filter(|_| serves) {
            let seen = match Seat::from_code(seat) {
                Some(Seat::Governor | Seat::Senator) => 5,
                Some(Seat::Legislator) => 3,
                Some(Seat::Mayor) => 1,
                _ => 0,
            };
            if seen > 0 && !matches!(place, Place::Country(_) if seat == Seat::Head as u8) {
                career.show(scene.geography, Place::Country(country), seen);
            }
        }
        if career.party.is_some() {
            let more = 6 + i64::from(skills[5]) / 12 + if career.leads { 4 } else { 0 };
            career.hold = (i64::from(career.hold) + more).min(if career.leads { 940 } else { 780 }) as i16;
        }
        if let Some(founding) = &mut career.founding {
            let paid = founding.monthly.min(career.savings.max(0));
            career.savings -= paid;
            let average =
                career.regions.iter().map(|&known| i64::from(known)).sum::<i64>() / career.regions.len().max(1) as i64;
            // A name costs about 40 cents, and people sign for who they know.
            founding.signed += paid / 40 + founding.needed * (8 + average / 12) / 1_000;
        }
        if let Some(movement) = self.movements.iter().find(|one| one.led) {
            let place = Place::Region(scene.geography.municipalities.regions[career.home.index()]);
            career.show(scene.geography, place, movement.strength / 60);
        } else {
            career.close(LEADS_MOVEMENT, scene.day);
        }
        if career.judged.is_some_and(|day| day <= scene.day) {
            let done = career
                .promised
                .iter()
                .filter(|&&law| governments.nations[country.index()].laws.iter().any(|line| line.law == law))
                .count() as i64;
            let points = done * 4 - (career.promised.len() as i64 - done) * 5;
            career.think(&[points; CROWDS]);
            (career.promised, career.judged) = (Vec::new(), None);
        }
        self.found(scene, governments);
    }

    /// Keeps what somebody may still look at.
    fn forget(&mut self, scene: &View<'_>) {
        let home = self.home(scene.geography);
        let today = scene.day;
        let mut seen: Vec<(CountryId, u8, Place)> = Vec::new();
        let mut kept = 0;
        let mut keep: Vec<bool> = self
            .races
            .iter()
            .rev()
            .map(|race| {
                let key = (race.country, race.seat, race.place);
                let last = !seen.contains(&key);
                seen.push(key);
                let mine = Some(race.country) == home;
                kept += usize::from(mine);
                race.is_open(today) || last || (mine && kept <= KEPT)
            })
            .collect();
        keep.reverse();
        let mut at = 0;
        self.races.retain_mut(|race| {
            at += 1;
            if !race.is_open(today) && today.days() - race.day.days() > 1_000 {
                // The map of an old vote is large, and its regions say almost the same.
                race.rounds.iter_mut().for_each(|round| round.towns = Vec::new());
                race.polls.truncate(24);
            }
            keep[at - 1]
        });
    }

    fn campaign_day(&mut self, scene: &mut Scene<'_>, week: bool) {
        let number = self.next;
        let Some(career) = self.career.as_mut() else { return };
        let Some(campaign) = career.campaign.as_mut() else { return };
        let Some(race) = self.races.iter().find(|race| race.number == campaign.race) else {
            career.campaign = None;
            return;
        };
        let rules = &election_rules().campaign;
        let traits = scene.people.traits(scene.geography, scene.seed, career.person);
        let team: Vec<i64> = campaign
            .team
            .iter()
            .zip(&rules.roles)
            .map(|(person, role)| {
                person.map_or(20, |person| {
                    i64::from(scene.people.traits(scene.geography, scene.seed, person).skills[role.skill])
                })
            })
            .collect();
        let regions = campaign.effort.len();
        let home = scene.geography.municipalities.regions[career.home.index()].index()
            - scene.geography.regions_of(scene.geography.country_of(career.home)).start;
        let whole = matches!(race.place, Place::Country(_)) && race.seat() == Seat::Head;
        if campaign.auto {
            plan(&scene.view(), campaign, regions, home, whole);
        }
        // How far words go in a large place.
        let wide = if whole { 9 } else { 4 };
        let today: Vec<Stop> = campaign.agenda.iter().filter(|stop| stop.day == scene.day).copied().collect();
        campaign.agenda.retain(|stop| stop.day > scene.day);
        if today.is_empty() {
            campaign.tired = (campaign.tired - 14).max(0);
        }
        let mut shown = Vec::new();
        for stop in today {
            let kind = &rules.stops[usize::from(stop.kind)];
            let cost = campaign.limit * kind.money / 900;
            if kind.money > 0 && campaign.cash < cost {
                continue;
            }
            campaign.cash -= cost;
            if cost > 0 {
                campaign.spent += cost;
            } else {
                campaign.raised[1] -= cost;
            }
            campaign.tired = (i64::from(campaign.tired) + kind.tired * 60 / (30 + i64::from(traits.skills[4])) - 4)
                .clamp(0, 100) as i16;
            let fresh = if campaign.tired > 70 { 45 } else { 100 };
            let force = (30 + i64::from(traits.skills[0]) / 2 + team[0] / 5 + team[3] / 5) * fresh / 100;
            let near = usize::try_from(stop.region).unwrap_or(home).min(regions - 1);
            let mean: i64 = kind.moods.0.iter().sum::<i64>() / CROWDS as i64;
            raise(
                &mut campaign.local[near],
                (4 + mean) * force * kind.near / 10_000 * if whole { 3 } else { 1 } / 2,
                90,
            );
            for (push, &points) in campaign.push.iter_mut().zip(&kind.moods.0) {
                raise(push, points * force * (130 - kind.near) / 10_000 / wide + (points * force / 700).signum(), 90);
            }
            shown.push((near, (3 + force / 25) * kind.near.max(20) / 100));
        }
        if week {
            let left = i64::from((race.next().days() - scene.day.days()).max(1));
            let budget = (campaign.cash * 7 / left).min(campaign.cash).min((campaign.limit - campaign.spent).max(0));
            // What a week of money does, against spending the whole limit in twelve weeks.
            let power = sp_core::scale(budget, 12_000, campaign.limit.max(1)).min(2_500);
            for (at, channel) in rules.channels.iter().enumerate() {
                let share = i64::from(campaign.split[at]);
                let help = 60 + [team[0], team[1], team[3], team[2]][at] / 2;
                for (push, &points) in campaign.push.iter_mut().zip(&channel.moods.0) {
                    raise(push, points * share * power * help / 40_000_000, 110);
                }
                if at == 3 {
                    let all: i64 = campaign.effort.iter().map(|&effort| i64::from(effort)).sum::<i64>().max(1);
                    for (local, &effort) in campaign.local.iter_mut().zip(&campaign.effort) {
                        raise(local, share * power * i64::from(effort) * 4 / all / 1_000, 110);
                    }
                }
            }
            campaign.cash -= budget;
            campaign.spent += budget;
            // Somebody who is everywhere on the air is known everywhere.
            if whole {
                let more = (power / 90 + 3) as i16;
                career.regions.iter_mut().for_each(|known| *known = (*known + more * (1000 - *known) / 900).min(1000));
            }
            // What was said weeks ago fades.
            campaign.push.iter_mut().for_each(|push| *push = (i64::from(*push) * 95 / 100) as i16);
            campaign.local.iter_mut().for_each(|local| *local = (i64::from(*local) * 96 / 100) as i16);
            campaign.offers.retain(|offer| offer.until > scene.day);
            if campaign.offers.len() < 3 {
                let fame = i64::from(career.regions[home].max(career.town));
                campaign.offers.push(offer(
                    &scene.view(),
                    number.wrapping_mul(64) + scene.day.days().unsigned_abs(),
                    campaign.limit,
                    fame,
                ));
            }
        }
        let audit = week && campaign.hidden > 0 && scene.random(stream::CAREER, 11).chance(7, 100);
        if audit {
            let fine = campaign.hidden * 2;
            campaign.hidden = 0;
            campaign.fined += fine;
            campaign.cash = (campaign.cash - fine).max(0);
            campaign.push.iter_mut().for_each(|push| *push -= 14);
        }
        for (region, points) in shown {
            let first = scene.geography.regions_of(scene.geography.country_of(career.home)).start;
            career.show(scene.geography, Place::Region(sp_core::RegionId::from_index(first + region)), points);
        }
        if audit {
            career.think(&[-6; CROWDS]);
            let country = career.country(scene.geography);
            scene.write(
                News::of(EventKind::CampaignFined, country)
                    .because(Because::Of(Topic::Votes))
                    .about(Topic::Votes)
                    .person(career.person)
                    .with(EffectKind::Cents, career.campaign.as_ref().map_or(0, |campaign| campaign.fined)),
            );
        }
        self.missed_debate(scene);
    }

    /// A debate nobody answered: an empty chair says a lot.
    fn missed_debate(&mut self, scene: &mut Scene<'_>) {
        let Some(campaign) = self.career.as_mut().and_then(|career| career.campaign.as_mut()) else { return };
        let mut missed = false;
        for debate in campaign.debates.iter_mut().filter(|debate| !debate.done && debate.day < scene.day) {
            debate.done = true;
            missed |= debate.said.len() < debate.questions.len();
        }
        if missed {
            campaign.push.iter_mut().for_each(|push| *push -= 9);
        }
    }

    pub(crate) fn next_debate(&self, scene: &View<'_>, number: u32, day: Date) -> Debate {
        let count = self.race(number).map_or(2, |race| race.candidates.len());
        Debate {
            day,
            questions: choose(scene, 5, number << 6 | day.days().unsigned_abs() & 63, |question| question.office == 0),
            line: vec![vec![500; count]],
            said: Vec::new(),
            calm: 640,
            done: false,
        }
    }

    pub(crate) fn answer_debate(
        &mut self,
        scene: &mut Scene<'_>,
        choice: usize,
    ) -> Result<EventId, sp_government::Refusal> {
        use sp_government::Refusal::{Gone, NoOffice};
        let career = self.career.as_mut().ok_or(NoOffice)?;
        let country = career.country(scene.geography);
        let campaign = career.campaign.as_mut().ok_or(Gone)?;
        let race = self.races.iter().find(|race| race.number == campaign.race).ok_or(Gone)?;
        let you = usize::from(race.you.ok_or(Gone)?);
        let traits = scene.people.traits(scene.geography, scene.seed, career.person);
        let (speaking, knows) = (i64::from(traits.skills[0]), i64::from(traits.skills[3]));
        let tone = election_rules().campaign.tones[usize::from(campaign.tone)].risk;
        let debate = campaign.debates.iter_mut().find(|debate| debate.day == scene.day && !debate.done).ok_or(Gone)?;
        let at = debate.said.len();
        let number = *debate.questions.get(at).ok_or(Gone)?;
        let answer = reply(number, choice as u8)?;
        let mut said = say(&scene.view(), number, choice as u8, answer, at as u32);
        if said.right
            && answer.kind == "attack"
            && scene.random(stream::CAREER, 21 + at as u32).chance(tone as u32 / 4, 100)
        {
            said.right = false;
        }
        let skill = if answer.kind == "technical" { knows } else { speaking };
        let mut points = told(&answer.moods, skill, 3);
        if !said.right {
            points.iter_mut().for_each(|points| *points -= 5);
        }
        campaign.push.iter_mut().zip(&points).for_each(|(push, &points)| raise(push, points, 120));
        let mut line = debate.line.last().cloned().unwrap_or_default();
        line.resize(race.candidates.len(), 500);
        let mut random = scene.random(stream::CAREER, 1 << 26 | at as u32);
        for (one, score) in line.iter_mut().enumerate() {
            let moved = if one == you {
                i64::from(said.points) * 5 + (skill - 50) / 2 + if said.right { 0 } else { -45 }
            } else {
                let skill =
                    i64::from(scene.people.traits(scene.geography, scene.seed, race.candidates[one].person).skills[0]);
                (skill - 50) / 2 + i64::from(random.below(71)) - 32
            };
            *score = (i64::from(*score) + moved).clamp(50, 950) as i16;
        }
        debate.calm =
            (debate.calm + if said.right { 15 } else { -160 } + if answer.kind == "attack" { -45 } else { 10 })
                .clamp(0, 1000);
        debate.said.push(said);
        debate.line.push(line.clone());
        let cause = scene.memory.of(Some(country), Topic::Votes);
        if debate.said.len() < debate.questions.len() {
            return Ok(cause);
        }
        debate.done = true;
        let average = line.iter().map(|&score| i64::from(score)).sum::<i64>() / line.len() as i64;
        let gain = ((i64::from(line[you]) - average) / 14).clamp(-14, 14);
        campaign.push.iter_mut().for_each(|push| raise(push, gain, 130));
        let best = (0..line.len()).max_by_key(|&one| (line[one], std::cmp::Reverse(one))).unwrap_or(you);
        let (person, place) = (race.candidates[best].person, race.place);
        career.show(scene.geography, place, 12);
        let mut news = News::of(EventKind::DebateHeld, country)
            .because(Because::Of(Topic::Votes))
            .about(Topic::Votes)
            .person(person)
            .with(
                EffectKind::Seat,
                i64::from(
                    self.races
                        .iter()
                        .find(|one| Some(one.number) == career.campaign.as_ref().map(|c| c.race))
                        .map_or(0, |one| one.seat),
                ),
            );
        news.place = place;
        Ok(scene.write(news))
    }

    pub fn fits(
        &self,
        geography: &Geography,
        governments: &Governments,
        people: usize,
        today: Date,
        next: EventId,
    ) -> bool {
        let parties = |country: CountryId| governments.nations[country.index()].parliament.parties.len();
        self.races.iter().all(|race| {
            let countries = geography.countries.len();
            if race.country.index() >= countries {
                return false;
            }
            let regions = geography.regions_of(race.country).len();
            let count = race.candidates.len();
            let place = match race.place {
                Place::Country(id) => id == race.country,
                Place::Region(id) => id.index() < geography.regions.len(),
                Place::Municipality(id) => id.index() < geography.municipalities.names.len(),
                _ => false,
            };
            place
                && Seat::from_code(race.seat).is_some()
                && race.event < next
                && count < 64
                && race.candidates.iter().all(|one| {
                    one.person.index() < people
                        && one.push.len() == CROWDS
                        && one.local.len() == regions
                        && one.party.is_none_or(|party| usize::from(party) < parties(race.country))
                })
                && [race.you, race.winner].iter().flatten().all(|&at| usize::from(at) < count)
                && race.allies.iter().all(|&at| usize::from(at) < count)
                && race.polls.iter().all(|poll| {
                    poll.shares.len() == count
                        && usize::from(poll.institute) < election_rules().campaign.institutes.len()
                })
                && race.rounds.iter().all(|round| {
                    let runners = round.runners.len();
                    if round.line.iter().any(|point| point.len() != runners + 1) {
                        return false;
                    }
                    round.runners.iter().all(|&at| usize::from(at) < count)
                        && round.votes.len() == runners
                        && round.crowds.len() == CROWDS
                        && round.crowds.iter().all(|row| row.len() == runners)
                        && (round.regions.is_empty() || round.regions.len() == regions)
                        && round.regions.iter().all(|row| row.len() == runners)
                        && round.towns.iter().all(|&(at, _)| usize::from(at) < runners)
                        && round.first as usize + round.towns.len() <= geography.municipalities.names.len()
                })
        }) && self.movements.iter().all(|one| movement::fits(one, geography.countries.len(), today, next))
            && self.career.as_ref().is_none_or(|career| {
                career.home.index() < geography.municipalities.names.len()
                    && career.fits(geography, people, parties(career.country(geography)), next)
                    && career.campaign.as_ref().is_none_or(|campaign| self.race(campaign.race).is_some())
            })
    }
}

impl Career {
    fn close_campaign(&mut self) {
        if let Some(campaign) = self.campaign.take() {
            // What is left of the words stays in what people think.
            let kept: [i64; CROWDS] = std::array::from_fn(|crowd| i64::from(campaign.push[crowd]) / 6);
            self.think(&kept);
        }
    }
}

/// How strong the player is against the others of the same list.
fn list_strength(career: &Career, race: &Race) -> i64 {
    let known = match race.place {
        Place::Municipality(_) => i64::from(career.town),
        _ => i64::from(career.regions.iter().copied().max().unwrap_or(0)).min(i64::from(career.town) + 120),
    };
    let campaign = career.campaign.as_ref().map_or(0, |campaign| {
        campaign.push.iter().map(|&points| i64::from(points)).sum::<i64>() / CROWDS as i64
            + campaign.local.iter().map(|&points| i64::from(points)).max().unwrap_or(0)
    });
    (30 + known / 5 + campaign + i64::from(career.hold) / 25).max(5)
}

/// Adds points, fewer the more there are, up to a limit.
fn raise(points: &mut i16, more: i64, most: i64) {
    let now = i64::from(*points);
    let more = if more > 0 && now > 0 { more * (most - now).max(0) / most } else { more };
    *points = (now + more).clamp(-most, most) as i16;
}

/// The others also campaign, better or worse, week by week.
fn drift(scene: &View<'_>, race: &mut Race) {
    let (number, you) = (race.number, race.you);
    let richest = race.candidates.iter().map(|one| one.money).max().unwrap_or(1).max(1);
    for (at, one) in race.candidates.iter_mut().enumerate().filter(|(at, _)| Some(*at as u8) != you) {
        let mut random = scene.random(stream::RACES, number << 5 | at as u32 | 1 << 27);
        let money = part(sp_core::ratio(one.money, richest), 2);
        let general = i64::from(random.below(9)) - 4 + money;
        for push in &mut one.push {
            let points = general + i64::from(random.below(7)) - 3;
            raise(push, points, 60);
            // What was said weeks ago fades, as for everybody.
            *push = (i64::from(*push) * 93 / 100) as i16;
        }
        one.fame = (one.fame + 6).min(900);
    }
}

/// Fills the next days when the player does not want to.
fn plan(scene: &View<'_>, campaign: &mut career::Campaign, regions: usize, home: usize, whole: bool) {
    let rules = &election_rules().campaign;
    let rest = rules.stops.iter().position(|stop| stop.tired < 0).unwrap_or(0) as u8;
    for ahead in 0..7 {
        let day = scene.day.plus_days(ahead);
        if campaign.agenda.iter().any(|stop| stop.day == day) {
            continue;
        }
        let mut random = sp_core::Random::new(scene.seed, stream::CAREER, 1 << 27, day);
        let weights: Vec<u64> =
            campaign.effort.iter().map(|&effort| u64::from(effort) + u64::from(effort > 2) * 2).collect();
        let region = if whole && regions > 1 {
            sp_government::parliament::pick(&weights, &mut random).unwrap_or(home)
        } else {
            home
        };
        let kind = if day.days().rem_euclid(7) == 3 { rest } else { random.below(rules.stops.len() as u32 - 1) as u8 };
        campaign.agenda.push(Stop { day, kind, region: region as u32 });
    }
    campaign.agenda.sort_by_key(|stop| (stop.day, stop.kind, stop.region));
}
