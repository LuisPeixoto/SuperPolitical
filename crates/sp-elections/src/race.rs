//! One office in dispute: who runs, what the polls say, and the count, round by round and place by place (ELE-05, ELE-08, ELE-09).

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{CountryId, Date, EventId, ONE, PersonId, Place, RegionId, apportion, part, ratio, scale};
use sp_government::act::council_size;
use sp_government::{Governments, Level, Parliament, Scene, View};
use sp_politics::Tier;
use sp_politics::system::{
    HeadSystem, House, HouseKind, Method, Outcome, System, by_region, decide, elect_house, seats, system,
};

use crate::rules::{CROWDS, election_rules};
use crate::voters::{self, Climate, Count, Runner, Unit};

/// What is disputed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Seat {
    Head = 0,
    Governor = 2,
    Mayor = 3,
    Legislator = 4,
    Senator = 5,
    Assembly = 6,
    Councillor = 7,
}

impl Seat {
    pub const ALL: [Self; 7] =
        [Self::Head, Self::Governor, Self::Mayor, Self::Legislator, Self::Senator, Self::Assembly, Self::Councillor];

    /// Its name in the rules of the offices.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Governor => "governor",
            Self::Mayor => "mayor",
            Self::Legislator => "legislator",
            Self::Senator => "senator",
            Self::Assembly => "assembly",
            Self::Councillor => "councillor",
        }
    }

    pub fn read(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|seat| seat.id() == id)
    }

    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|&seat| seat as u8 == code)
    }

    /// Which votes decide it.
    pub const fn tier(self) -> Tier {
        match self {
            Self::Head => Tier::Head,
            Self::Legislator | Self::Senator => Tier::Legislature,
            Self::Governor | Self::Assembly => Tier::Region,
            Self::Mayor | Self::Councillor => Tier::Municipality,
        }
    }

    pub const fn governs(self) -> bool {
        matches!(self, Self::Head | Self::Governor | Self::Mayor)
    }

    /// How known somebody has to be for a party to choose them, in thousandths.
    pub const fn known(self) -> i64 {
        match self {
            Self::Councillor => 0,
            Self::Mayor => 220,
            Self::Assembly => 200,
            Self::Legislator => 260,
            Self::Governor => 400,
            Self::Senator => 380,
            Self::Head => 480,
        }
    }

    /// Where somebody who lives in a town would work.
    pub fn place(self, scene: &View<'_>, town: sp_core::MunicipalityId) -> Place {
        let geography = scene.geography;
        match self {
            Self::Head | Self::Legislator | Self::Senator => Place::Country(geography.country_of(town)),
            Self::Governor | Self::Assembly => Place::Region(geography.municipalities.regions[town.index()]),
            Self::Mayor | Self::Councillor => Place::Municipality(town),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub person: PersonId,
    /// The position of the party in the parliament.
    pub party: Option<u8>,
    pub economy: u8,
    pub customs: u8,
    /// Votes that come with the party, in millionths.
    pub base: i64,
    pub record: i16,
    pub fame: i16,
    pub push: Vec<i16>,
    /// Points in each region of the country.
    pub local: Vec<i16>,
    /// In cents: what there is and what was spent.
    pub money: i64,
    pub spent: i64,
}

codec!(Candidate { person, party, economy, customs, base, record, fame, push, local, money, spent });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poll {
    pub day: Date,
    /// Its position in the rules.
    pub institute: u8,
    pub sample: u16,
    /// Of each candidate, in thousandths of who answered.
    pub shares: Vec<i16>,
    pub undecided: i16,
}

codec!(Poll { day, institute, sample, shares, undecided });

/// One round, counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Round {
    pub day: Date,
    /// Who was in it, by their position among the candidates.
    pub runners: Vec<u8>,
    /// By runner.
    pub votes: Vec<u64>,
    pub blank: u64,
    pub absent: u64,
    /// By region of the country and runner. Only where the office is of the country.
    pub regions: Vec<Vec<u32>>,
    /// By crowd and runner.
    pub crowds: Vec<Vec<u32>>,
    /// Who won in each town and with how much, in thousandths. Only where somebody looks at it.
    pub towns: Vec<(u8, u16)>,
    /// The number of the first of those towns.
    pub first: u32,
    /// How the count went: how much was counted and the share of each runner, in thousandths. Small places send their boxes first.
    pub line: Vec<Vec<u16>>,
}

codec!(Round { day, runners, votes, blank, absent, regions, crowds, towns, first, line });

/// What the player got in a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mine {
    pub votes: u32,
    pub rank: u16,
    /// Seats of the party there, and all of them.
    pub won: u16,
    pub seats: u16,
}

codec!(Mine { votes, rank, won, seats });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Race {
    pub number: u32,
    /// A `Seat`.
    pub seat: u8,
    pub country: CountryId,
    pub place: Place,
    pub day: Date,
    pub runoff: Option<Date>,
    /// The first day of the term.
    pub starts: Date,
    pub candidates: Vec<Candidate>,
    /// Which of them is the player, or has the player in its list.
    pub you: Option<u8>,
    pub polls: Vec<Poll>,
    pub rounds: Vec<Round>,
    pub winner: Option<u8>,
    pub mine: Option<Mine>,
    /// Who the player asked for support in the second round.
    pub allies: Vec<u8>,
    /// Whether a recount changed who won.
    pub recount: Option<bool>,
    pub event: EventId,
}

codec!(Race {
    number,
    seat,
    country,
    place,
    day,
    runoff,
    starts,
    candidates,
    you,
    polls,
    rounds,
    winner,
    mine,
    allies,
    recount,
    event
});

/// What luck can do on the day, in points: to a candidate, in a region and in a town.
const LUCK: [u32; 3] = [11, 13, 16];
/// The most candidates of one office.
const MOST: usize = 7;

impl Race {
    pub fn seat(&self) -> Seat {
        Seat::from_code(self.seat).unwrap_or(Seat::Head)
    }

    pub fn is_open(&self, today: Date) -> bool {
        self.winner.is_none() && self.mine.is_none() && self.runoff.unwrap_or(self.day) >= today
    }

    /// The next day people vote.
    pub fn next(&self) -> Date {
        self.runoff.unwrap_or(self.day)
    }

    /// Everybody who will run for an office, without the player.
    pub fn open(
        scene: &mut Scene<'_>,
        governments: &Governments,
        number: u32,
        (country, seat, place): (CountryId, Seat, Place),
        (day, starts): (Date, Date),
    ) -> Option<Self> {
        let parliament = &governments.nations[country.index()].parliament;
        if parliament.parties.is_empty() {
            return None;
        }
        let entity = number.wrapping_mul(31) ^ country.0;
        let mut random = scene.random(stream::RACES, entity);
        let regions = scene.geography.regions_of(country).len();
        let government = &governments.nations[country.index()];
        let holder = scene.offices.holder(scene.geography, place).filter(|_| seat.governs());
        let limit = seat.tier().rule(&scene.geography.country(country).offices).limit;
        let origin = scene.memory.of(Some(country), sp_core::Topic::Government);
        let returns = holder.filter(|&(person, _, terms)| {
            (limit == 0 || terms < limit)
                && scene.people.age(person, scene.day) < 80
                && scene.people.player().is_none_or(|p| p.person != person)
        });
        let own = match seat {
            Seat::Head => government.head.map(usize::from),
            _ => holder.and_then(|(person, ..)| parliament.natural(scene.seed, person, &scene.traits(person))),
        };
        let mut order: Vec<usize> = (0..parliament.parties.len()).collect();
        order.sort_by_key(|&at| (Some(at) != own, std::cmp::Reverse(parliament.parties[at].liked), at));
        let most = if seat.governs() { MOST } else { order.len() };
        let candidates: Vec<Candidate> = order
            .into_iter()
            .filter(|&at| parliament.parties[at].liked > 18_000 || Some(at) == own || !seat.governs())
            .take(most)
            .map(|at| {
                let party = &parliament.parties[at];
                let again = returns.filter(|_| Some(at) == own).map(|(person, ..)| person);
                // Of the country, the ones who lead the parties run. Elsewhere they are people of the place.
                let person =
                    again.or(party.leader.filter(|_| seat == Seat::Head || !seat.governs())).unwrap_or_else(|| {
                        scene.people.invent(scene.geography, country, (34, 68), scene.day, origin, &mut random)
                    });
                let beliefs = scene.traits(person).beliefs;
                let near = |party: u8, own: u8| ((u16::from(party) * 3 + u16::from(own)) / 4) as u8;
                Candidate {
                    person,
                    party: Some(at as u8),
                    economy: near(party.economy, beliefs[0]),
                    customs: near(party.customs, beliefs[1]),
                    base: party.liked,
                    record: record(Some(at) == own, again.is_some(), party.inside, seat),
                    fame: if again.is_some() { 760 } else { 330 + random.below(280) as i16 },
                    push: vec![0; CROWDS],
                    local: vec![0; regions],
                    money: party.funds / 3,
                    spent: 0,
                }
            })
            .collect();
        Some(Self {
            number,
            seat: seat as u8,
            country,
            place,
            day,
            runoff: None,
            starts,
            candidates,
            you: None,
            polls: Vec::new(),
            rounds: Vec::new(),
            winner: None,
            mine: None,
            allies: Vec::new(),
            recount: None,
            event: origin,
        })
    }

    /// The player leaves, and somebody of the party takes the place.
    pub fn give_up(&mut self, governments: &Governments) {
        let Some(at) = self.you.take() else { return };
        if self.seat().governs()
            && let Some(one) = self.candidates.get_mut(usize::from(at))
            && let Some(leader) = one
                .party
                .and_then(|party| governments.nations[self.country.index()].parliament.parties.get(usize::from(party)))
                .and_then(|party| party.leader)
        {
            if leader == one.person {
                one.base = 1_000;
            }
            (one.person, one.record, one.fame) = (leader, -35, 380);
            one.push.iter_mut().for_each(|push| *push = 0);
            one.local.iter_mut().for_each(|points| *points = 0);
        }
    }

    pub fn runners(&self, among: &[u8]) -> Vec<Runner<'_>> {
        among
            .iter()
            .map(|&at| {
                let one = &self.candidates[usize::from(at)];
                Runner {
                    economy: one.economy.into(),
                    customs: one.customs.into(),
                    base: one.base,
                    record: one.record.into(),
                    fame: one.fame.into(),
                    push: std::array::from_fn(|crowd| one.push[crowd].into()),
                    local: &one.local,
                }
            })
            .collect()
    }

    /// Who is still in it.
    pub fn standing(&self) -> Vec<u8> {
        match (self.runoff, self.rounds.first()) {
            (Some(_), Some(round)) => {
                let mut order: Vec<usize> = (0..round.runners.len()).collect();
                order.sort_by_key(|&at| std::cmp::Reverse(round.votes[at]));
                order.into_iter().take(2).map(|at| round.runners[at]).collect()
            }
            _ => (0..self.candidates.len() as u8).collect(),
        }
    }

    /// The places where people vote for it, large or small.
    pub fn units(&self, scene: &View<'_>, small: bool) -> Vec<Unit> {
        let system = system(&scene.geography.country(self.country).code);
        let places = match self.place {
            Place::Country(_) if !small => voters::regions(scene, self.country),
            Place::Region(id) => voters::towns(scene, self.country, scene.geography.municipalities_of_region(id)),
            Place::Municipality(id) => voters::towns(scene, self.country, id.index()..id.index() + 1),
            _ => voters::towns(scene, self.country, scene.geography.municipalities_of(self.country)),
        };
        voters::units(scene, self.country, system, &places)
    }

    /// What the vote would be today, without luck: the share of each one who stands, in millionths.
    pub fn today(&self, scene: &View<'_>) -> (Vec<u8>, Count) {
        let among = self.standing();
        let system = system(&scene.geography.country(self.country).code);
        let climate = voters::climate(scene, self.country);
        let runners = self.runners(&among);
        let mut sum = Count { votes: vec![0; among.len()], ..Count::default() };
        for unit in self.units(scene, false) {
            sum.add(&voters::count(&unit, system, &climate, &runners, &[]));
        }
        (among, sum)
    }

    /// An institute asks some people. What it finds is close to the truth, by its sample and by who pays it.
    pub fn ask(&mut self, scene: &View<'_>, institute: u8) {
        let Some(rule) = election_rules().campaign.institutes.get(usize::from(institute)) else { return };
        let (among, count) = self.today(scene);
        let all = count.votes.iter().sum::<u64>().max(1) as i64;
        let mut random = scene.random(stream::POLLS, self.number << 3 | u32::from(institute));
        let left = (self.next().days() - scene.day.days()).max(0);
        let undecided = (40 + i64::from(left) * 2).min(320);
        let mut shares = vec![0_i16; self.candidates.len()];
        for (&at, &votes) in among.iter().zip(&count.votes) {
            let truth = scale(votes as i64, 1000, all);
            // One deviation of a sample: the root of p(1-p)/n.
            let spread = (truth * (1000 - truth) * 100 / rule.sample).max(0).isqrt() / 10;
            let normal: i64 = (0..4).map(|_| i64::from(random.below(2001)) - 1000).sum();
            let side = if self.candidates[usize::from(at)].record > 30 { rule.bias } else { -rule.bias / 3 };
            let found = truth + normal * spread / 1_150 + side;
            shares[usize::from(at)] = (found.max(0) * (1000 - undecided) / 1000) as i16;
        }
        self.polls.push(Poll {
            day: scene.day,
            institute,
            sample: rule.sample as u16,
            shares,
            undecided: undecided as i16,
        });
    }

    fn luck(&self, scene: &View<'_>, unit: &Unit, among: &[u8], small: bool) -> Vec<i64> {
        among
            .iter()
            .map(|&at| {
                let draw = |entity: u32, room: u32| {
                    let mut random = scene.random(stream::RACES, entity ^ self.number.wrapping_mul(0x9e37));
                    i64::from(random.below(2 * room + 1)) - i64::from(room)
                };
                let one = u32::from(at) << 24 | 1 << 30;
                let near = if small { draw(one | unit.entity << 1 | 1, LUCK[2]) } else { 0 };
                draw(one, LUCK[0]) + draw(one | (unit.region as u32) << 1 | 1 << 29, LUCK[1]) + near
            })
            .collect()
    }

    /// The day of the vote. `closely` keeps what happened in each town.
    pub fn vote(&mut self, scene: &View<'_>, closely: bool) -> Option<Outcome> {
        let among = self.standing();
        let rule = system(&scene.geography.country(self.country).code);
        let climate = voters::climate(scene, self.country);
        let units = self.units(scene, closely);
        let small = closely || !matches!(self.place, Place::Country(_));
        let of_country = matches!(self.place, Place::Country(_));
        let regions = scene.geography.regions_of(self.country).len();
        let mut round = Round {
            day: scene.day,
            votes: vec![0; among.len()],
            blank: 0,
            absent: 0,
            regions: if of_country { vec![vec![0; among.len()]; regions] } else { Vec::new() },
            crowds: vec![vec![0; among.len()]; CROWDS],
            towns: Vec::new(),
            first: units.first().map_or(0, |unit| unit.entity),
            runners: among.clone(),
            line: Vec::new(),
        };
        let runners = self.runners(&among);
        let mut sum = Count::default();
        let mut boxes: Vec<(u64, Vec<u64>)> = Vec::new();
        for unit in &units {
            let luck = self.luck(scene, unit, &among, small);
            let here = voters::count(unit, rule, &climate, &runners, &luck);
            for crowd in 0..CROWDS {
                let came = part(unit.voters[crowd], voters::turnout(rule, &climate, crowd));
                for (votes, share) in
                    round.crowds[crowd].iter_mut().zip(voters::shares(unit, &climate, crowd, &runners, &luck))
                {
                    *votes = votes.saturating_add(part(came, share) as u32);
                }
            }
            if let Some(region) = round.regions.get_mut(unit.region) {
                region.iter_mut().zip(&here.votes).for_each(|(sum, &votes)| *sum = sum.saturating_add(votes as u32));
            }
            if small {
                let valid: u64 = here.votes.iter().sum();
                let best = (0..among.len()).max_by_key(|&at| (here.votes[at], std::cmp::Reverse(at))).unwrap_or(0);
                round.towns.push((best as u8, (here.votes[best] * 1000 / valid.max(1)) as u16));
            }
            sum.add(&here);
            boxes.push((here.votes.iter().sum(), here.votes));
        }
        round.line = progress(boxes);
        (round.votes, round.blank, round.absent) = (sum.votes, sum.blank, sum.absent);
        round.votes.resize(among.len(), 0);
        let outcome = self.decide(scene, rule, &round);
        self.rounds.push(round);
        outcome
    }

    fn decide(&self, scene: &View<'_>, rule: &System, round: &Round) -> Option<Outcome> {
        let kind = match self.seat() {
            _ if self.rounds.len() == 1 => HeadSystem::Plurality,
            Seat::Head => rule.head,
            // Small towns have one round, as in most places.
            Seat::Mayor if round.votes.iter().sum::<u64>() < 120_000 => HeadSystem::Plurality,
            _ if matches!(rule.head, HeadSystem::TwoRounds | HeadSystem::SoftRounds) => HeadSystem::TwoRounds,
            _ => HeadSystem::Plurality,
        };
        let regions: Vec<(Vec<u64>, u64)> = if kind == HeadSystem::College {
            // Two for each region and the rest by people.
            let people: Vec<u64> = voters::regions(scene, self.country)
                .into_iter()
                .map(|(_, towns)| scene.population.of_towns(towns))
                .collect();
            let electors = apportion(435, &people);
            let count = |at: usize| if people[at] > 0 { electors[at].max(1) + 2 } else { 0 };
            round
                .regions
                .iter()
                .enumerate()
                .map(|(at, votes)| (votes.iter().map(|&votes| u64::from(votes)).collect(), count(at)))
                .collect()
        } else {
            Vec::new()
        };
        decide(kind, &round.votes, &regions).map(|outcome| match outcome {
            Outcome::Won(at) => Outcome::Won(usize::from(round.runners[at])),
            Outcome::Runoff(a, b) => Outcome::Runoff(usize::from(round.runners[a]), usize::from(round.runners[b])),
        })
    }

    /// The seats of a list and where the player ended in it.
    pub fn count_list(&mut self, scene: &View<'_>, parliament: &Parliament, strength: i64) {
        let Some(you) = self.you else { return };
        self.vote(scene, false);
        let Some(round) = self.rounds.last() else { return };
        let rule = system(&scene.geography.country(self.country).code);
        let (seats_here, won) = match self.seat() {
            Seat::Senator => {
                let best = (0..round.votes.len()).max_by_key(|&at| round.votes[at]);
                (1, u16::from(best == Some(usize::from(you))))
            }
            seat => {
                let people = match self.place {
                    Place::Region(id) => scene.population.of_towns(scene.geography.municipalities_of_region(id)),
                    Place::Municipality(id) => scene.population.of(id),
                    _ => 0,
                };
                let count = match seat {
                    Seat::Assembly => council_size(Level::Region, people),
                    Seat::Councillor => council_size(Level::Town, people),
                    _ => members_of_region(scene, parliament, self.country, &rule.house, self.home_region(scene)),
                };
                let method = if rule.house.kind == HouseKind::Majority { Method::Dhondt } else { rule.house.method };
                (count, seats(method, count, &round.votes)[usize::from(you)])
            }
        };
        // The others in the list are stronger or weaker by chance. A strong list has more of them.
        let rivals = if self.seat() == Seat::Senator { 0 } else { u32::from(won) * 2 + 4 };
        let mut random = scene.random(stream::RACES, self.number << 4 | 9);
        let others: Vec<i64> =
            (0..rivals).map(|_| 45 + i64::from(random.below(130) * random.below(130) / 100)).collect();
        let whole = strength + others.iter().sum::<i64>();
        let party = round.votes[usize::from(you)] as i64;
        let rank = others.iter().filter(|&&other| other > strength).count() as u16 + 1;
        self.mine = Some(Mine {
            votes: if rivals == 0 { party } else { scale(party, strength, whole) } as u32,
            rank,
            won,
            seats: seats_here,
        });
    }

    /// The region where the player asks for votes, for an office that represents one.
    pub fn home_region(&self, scene: &View<'_>) -> RegionId {
        scene.people.player().map_or(RegionId(0), |player| scene.geography.municipalities.regions[player.home.index()])
    }

    pub fn won_by_you(&self) -> bool {
        self.mine.is_some_and(|mine| mine.rank <= mine.won)
            || (self.winner.is_some() && self.winner == self.you && self.seat().governs())
    }

    /// The share of the votes of somebody in the last round, in millionths.
    pub fn share(&self, candidate: u8) -> i64 {
        self.rounds.last().map_or(0, |round| {
            let all: u64 = round.votes.iter().sum();
            let own = round.runners.iter().position(|&at| at == candidate).map_or(0, |at| round.votes[at]);
            ratio(own as i64, all.max(1) as i64)
        })
    }
}

/// The count in twenty steps, from the smallest places to the largest ones.
fn progress(mut boxes: Vec<(u64, Vec<u64>)>) -> Vec<Vec<u16>> {
    boxes.sort_by_key(|(all, _)| *all);
    let whole: u64 = boxes.iter().map(|(all, _)| *all).sum::<u64>().max(1);
    let mut sums = vec![0_u64; boxes.first().map_or(0, |(_, votes)| votes.len())];
    let (mut counted, mut line) = (0, Vec::new());
    for (all, votes) in boxes {
        counted += all;
        sums.iter_mut().zip(votes).for_each(|(sum, votes)| *sum += votes);
        if counted * 20 / whole > line.len() as u64 {
            let part = |votes: u64| (votes * 1000 / counted.max(1)) as u16;
            line.push(
                std::iter::once((counted * 1000 / whole) as u16).chain(sums.iter().map(|&sum| part(sum))).collect(),
            );
        }
    }
    line
}

/// How much somebody answers for how things are.
fn record(own: bool, again: bool, inside: bool, seat: Seat) -> i16 {
    match (own, again) {
        (true, true) => 100,
        (true, false) => 70,
        _ if inside && seat == Seat::Head => 20,
        _ => -35,
    }
}

fn members_of_region(
    scene: &View<'_>,
    parliament: &Parliament,
    country: CountryId,
    house: &House,
    region: RegionId,
) -> u16 {
    let first = scene.geography.regions_of(country).start;
    let people: Vec<u64> =
        voters::regions(scene, country).into_iter().map(|(_, towns)| scene.population.of_towns(towns)).collect();
    by_region(house, parliament.members(0), &people).get(region.index() - first).copied().unwrap_or(1).max(1)
}

/// The two houses of a country that votes today, by the votes of its parties in each region.
pub fn elect_parliament(
    scene: &View<'_>,
    governments: &Governments,
    country: CountryId,
    push: Option<(u8, [i64; CROWDS])>,
) -> Option<([Vec<u16>; 2], Vec<u64>)> {
    let government = &governments.nations[country.index()];
    let parliament = &government.parliament;
    let members = [parliament.members(0), parliament.members(1)];
    if members[0] == 0 {
        return None;
    }
    let rule = system(&scene.geography.country(country).code);
    let places = voters::regions(scene, country);
    let units = voters::units(scene, country, rule, &places);
    let climate: Climate = voters::climate(scene, country);
    let runners: Vec<Runner<'_>> = parliament
        .parties
        .iter()
        .enumerate()
        .map(|(at, party)| Runner {
            economy: party.economy.into(),
            customs: party.customs.into(),
            base: party.liked,
            record: record(Some(at as u8) == government.head, false, party.inside, Seat::Head).into(),
            fame: 300,
            push: push
                .filter(|(own, _)| usize::from(*own) == at)
                .map_or([0; CROWDS], |(_, push)| push.map(|points| points / 3)),
            local: &[],
        })
        .collect();
    let votes: Vec<Vec<u64>> = units
        .iter()
        .map(|unit| {
            let luck: Vec<i64> = (0..runners.len())
                .map(|at| {
                    let draw = |entity: u32, room: u32| {
                        let mut random = scene.random(stream::VOTERS, entity | country.0 << 12);
                        i64::from(random.below(2 * room + 1)) - i64::from(room)
                    };
                    draw(at as u32 | 1 << 31, LUCK[0])
                        + draw(at as u32 | (unit.region as u32 + 1) << 5 | 1 << 30, LUCK[1])
                })
                .collect();
            voters::count(unit, rule, &climate, &runners, &luck).votes
        })
        .collect();
    let people: Vec<u64> = places.iter().map(|(_, towns)| scene.population.of_towns(towns.clone())).collect();
    let mut random = scene.random(stream::VOTERS, country.0 | 1 << 29);
    let lower = elect_house(&rule.house, members[0], &people, &votes, &mut random);
    // The upper house has the same number for each region.
    let same: Vec<u64> = people.iter().map(|&people| u64::from(people > 0)).collect();
    let upper = if members[1] == 0 {
        vec![0; runners.len()]
    } else {
        let equal = House {
            kind: HouseKind::Proportional,
            method: Method::SainteLague,
            threshold: 0,
            least: 0,
            most: 0,
            ..rule.house.clone()
        };
        elect_house(&equal, members[1], &same, &votes, &mut random)
    };
    let sums = (0..runners.len()).map(|at| votes.iter().map(|region| region[at]).sum()).collect();
    Some(([lower, upper], sums))
}

/// Seats against votes: zero is a perfect picture of the country (the index of Gallagher, in thousandths).
pub fn distortion(seats: &[u16], votes: &[u64]) -> i64 {
    let (all_seats, all_votes) = (i64::from(seats.iter().sum::<u16>()).max(1), votes.iter().sum::<u64>().max(1) as i64);
    let sum: i64 = seats
        .iter()
        .zip(votes)
        .map(|(&seats, &votes)| {
            let gap = ratio(seats.into(), all_seats) - ratio(votes as i64, all_votes);
            part(gap, gap)
        })
        .sum();
    // The root of half the sum of the squares.
    ((sum / 2) * ONE).isqrt() / 1000
}
