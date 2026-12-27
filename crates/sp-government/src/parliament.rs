//! Parties, the seats they have and how each member votes. A member has no name until somebody needs one: they come out of the seed, the
//! legislature and the seat, so the same vote always gives the same answer and every answer has its reasons.

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{CountryId, Date, ONE, PersonId, Random, Seed, apportion, scale, toward};
use sp_people::traits::Traits;

use crate::rules::{CROWDS, Law, Rules};

/// The people of a small country fill a small room.
const SMALLEST_HOUSE: i64 = 15;
const LARGEST_HOUSE: i64 = 600;
/// The number of the party a player founds. Its name is in the game and not in the rules.
pub const FOUNDED: u8 = 99;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Party {
    /// Its number in the rules: name, acronym and current.
    pub kind: u8,
    /// From the state (0) to the market (100), and from liberal (0) to traditional (100). It starts as in the rules, moved a little.
    pub economy: u8,
    pub customs: u8,
    pub founded: i32,
    pub leader: Option<PersonId>,
    pub members: i64,
    /// In cents.
    pub funds: i64,
    /// Share of the voters who like it the most, in millionths.
    pub liked: i64,
    /// How close it is to the government, in thousandths.
    pub bond: i64,
    /// It has ministries and answers for the government.
    pub inside: bool,
    /// Year and seats in the lower house after each election, the newest first.
    pub past: Vec<(i32, u16)>,
}

codec!(Party { kind, economy, customs, founded, leader, members, funds, liked, bond, inside, past });

/// The two houses. The upper one can be empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parliament {
    pub parties: Vec<Party>,
    /// Seats of each party in the lower and in the upper house.
    pub seats: [Vec<u16>; 2],
    /// Which one this is since the game began. Each has other members.
    pub legislature: u32,
}

codec!(Parliament { parties, seats, legislature });

/// Somebody with a seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub party: usize,
    pub economy: i64,
    pub customs: i64,
    pub nature: i64,
    pub world: i64,
    /// How much they follow their party, from 0 to 100.
    pub loyal: i64,
}

/// What a vote is about, with everything a member looks at.
#[derive(Clone, Debug)]
pub struct Motion<'a> {
    pub law: &'a Law,
    /// How much more or less of the law it is, from -1000 to 1000.
    pub push: i64,
    /// The party that brought it. `None` came from the government.
    pub author: Option<usize>,
    /// What each party was promised, in points.
    pub offers: &'a [i16],
    pub approval: i64,
    /// What the groups of the country think of it, in points.
    pub streets: i64,
    /// Its number, so that the doubts of a member are the same until the vote.
    pub number: u32,
}

/// Why somebody votes as they do, in points. Above zero is in favour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reasons {
    pub belief: i64,
    pub side: i64,
    pub streets: i64,
    pub offer: i64,
    pub doubt: i64,
}

impl Reasons {
    pub fn sum(&self) -> i64 {
        self.belief + self.side + self.streets + self.offer + self.doubt
    }
}

/// Closer to zero than this, nobody knows how the member will vote.
const DOUBT: i64 = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub yes: u16,
    pub open: u16,
    pub no: u16,
}

codec!(Tally { yes, open, no });

impl Tally {
    pub fn all(self) -> u16 {
        self.yes + self.open + self.no
    }

    /// Whether it passes, with what the kind of law asks for.
    pub fn passes(self, majority: i64) -> bool {
        if majority <= 0 { self.yes > self.no } else { i64::from(self.yes) * ONE >= majority * i64::from(self.all()) }
    }
}

/// Votes a kind of law needs in a house.
pub fn needed(members: u16, majority: i64) -> u16 {
    if majority <= 0 { members / 2 + 1 } else { ((i64::from(members) * majority + ONE - 1) / ONE) as u16 }
}

impl Party {
    pub fn distance(&self, economy: i64, customs: i64) -> i64 {
        (i64::from(self.economy) - economy).abs() * 6 / 10 + (i64::from(self.customs) - customs).abs() * 4 / 10
    }

    pub fn close_to(&self, other: &Self) -> i64 {
        100 - self.distance(i64::from(other.economy), i64::from(other.customs))
    }

    fn nature(&self, rules: &Rules) -> i64 {
        if rules.party(self.kind).current == "environmentalism" { 90 } else { 55 - (i64::from(self.economy) - 50) / 3 }
    }

    fn world(&self, rules: &Rules) -> i64 {
        match rules.party(self.kind).current.as_str() {
            "nationalism" => 12,
            "liberalism" | "socialDemocracy" => 70,
            _ => 60 - (i64::from(self.customs) - 50) / 3,
        }
    }
}

impl Parliament {
    /// The parliament of the first day. `voted` is the last time the country chose it; without one, nobody votes there.
    pub fn new(
        rules: &Rules,
        seed: Seed,
        country: CountryId,
        code: &str,
        people: i64,
        voted: Option<Date>,
        day: Date,
    ) -> Self {
        let mut random = Random::new(seed, stream::PARTIES, country.0, day);
        let cube = (1..=1_500).take_while(|n: &i64| n * n * n <= people).last().unwrap_or(1);
        let usual = [cube.clamp(SMALLEST_HOUSE, LARGEST_HOUSE) as u16, 0, 3 + random.below(5) as u16];
        let [lower, upper, mut count] = rules.houses.get(code).copied().unwrap_or(usual);
        if voted.is_none() && !rules.houses.contains_key(code) {
            count = 1;
        }
        let mut kinds: Vec<u8> =
            rules.parties.iter().map(|party| party.number).filter(|&number| number != FOUNDED).collect();
        for at in (1..kinds.len()).rev() {
            kinds.swap(at, random.below(at as u32 + 1) as usize);
        }
        kinds.truncate(usize::from(count));
        // A few parties are large and the others are small, as in most parliaments.
        let weights: Vec<u64> =
            (0..kinds.len()).map(|at| u64::from(random.below(500) + 500) * 1000 / (at as u64 * 3 + 4)).collect();
        let whole: u64 = weights.iter().sum::<u64>().max(1);
        let parties: Vec<Party> = kinds
            .iter()
            .zip(&weights)
            .map(|(&kind, &weight)| {
                let line = rules.party(kind);
                let mut near = |value: i64| (value + i64::from(random.below(15)) - 7).clamp(0, 100) as u8;
                let (economy, customs) = (near(line.economy), near(line.customs));
                let liked = scale(ONE, weight as i64, whole as i64);
                Party {
                    kind,
                    economy,
                    customs,
                    founded: day.year() - 4 - random.below(70) as i32,
                    leader: None,
                    members: scale(people / 28, liked, ONE),
                    funds: scale(people * 90, liked, ONE),
                    liked,
                    bond: 500,
                    inside: false,
                    past: Vec::new(),
                }
            })
            .collect();
        let mut parliament = Self { parties, seats: [vec![], vec![]], legislature: 0 };
        parliament.fill([lower, upper], &mut random, voted.unwrap_or(day).year());
        parliament
    }

    /// Gives the seats by who likes each party, with the luck of an election.
    fn fill(&mut self, houses: [u16; 2], random: &mut Random, year: i32) {
        for (house, members) in houses.into_iter().enumerate() {
            let weights: Vec<u64> = self
                .parties
                .iter()
                .map(|party| party.liked.max(1) as u64 * u64::from(850 + random.below(301)))
                .collect();
            self.seats[house] = apportion(u64::from(members), &weights).into_iter().map(|seats| seats as u16).collect();
        }
        for (party, &seats) in self.parties.iter_mut().zip(&self.seats[0]) {
            party.past.insert(0, (year, seats));
            party.past.truncate(8);
        }
    }

    pub fn members(&self, house: usize) -> u16 {
        self.seats[house].iter().sum()
    }

    /// The country voted: other members, by what people think of each party today.
    /// With the seats of a vote that was counted, those are the ones.
    pub fn renew(&mut self, seed: Seed, country: CountryId, day: Date, counted: Option<[Vec<u16>; 2]>) {
        let houses = [self.members(0), self.members(1)];
        if let Some(seats) = counted.filter(|houses| houses[0].iter().any(|&seats| seats > 0)) {
            self.legislature += 1;
            self.seats = seats;
            for (party, &seats) in self.parties.iter_mut().zip(&self.seats[0]) {
                party.past.insert(0, (day.year(), seats));
                party.past.truncate(8);
            }
            return;
        }
        let mut random = Random::new(seed, stream::PARTIES, country.0 | 1 << 30, day);
        self.legislature += 1;
        self.fill(houses, &mut random, day.year());
    }

    /// The party somebody belongs to when nobody says otherwise: one that thinks alike, and more often a large one.
    pub fn natural(&self, seed: Seed, person: PersonId, traits: &Traits) -> Option<usize> {
        let weights: Vec<u64> = self
            .parties
            .iter()
            .map(|party| {
                let alike =
                    (90 - party.distance(i64::from(traits.beliefs[0]), i64::from(traits.beliefs[1]))).max(2) as u64;
                alike * alike * alike * (party.liked as u64 / 10_000 + 4)
            })
            .collect();
        let mut random = Random::new(seed, stream::PARTIES, person.0, Date::from_days(0));
        pick(&weights, &mut random)
    }

    /// Seats of the parties that answer for the government, in a house.
    pub fn inside(&self, house: usize) -> u16 {
        self.parties.iter().zip(&self.seats[house]).filter(|(party, _)| party.inside).map(|(_, &seats)| seats).sum()
    }

    /// Who sits in a seat. The first seats belong to the first party, and so on.
    pub fn member(&self, rules: &Rules, seed: Seed, country: CountryId, house: usize, seat: u16) -> Option<Member> {
        let mut left = seat;
        let at = self.seats[house].iter().position(|&seats| {
            let here = left < seats;
            left = left.saturating_sub(if here { 0 } else { seats });
            here
        })?;
        let party = &self.parties[at];
        let entity =
            u32::from(seat) | (house as u32) << 12 | (country.0 & 0x1ff) << 13 | (self.legislature & 0x1ff) << 22;
        let mut random = Random::new(seed, stream::VOTES, entity, Date::from_days(1));
        let mut near =
            |value: i64, room: u32| (value + i64::from(random.below(2 * room + 1)) - i64::from(room)).clamp(0, 100);
        Some(Member {
            party: at,
            economy: near(i64::from(party.economy), 22),
            customs: near(i64::from(party.customs), 24),
            nature: near(party.nature(rules), 25),
            world: near(party.world(rules), 25),
            loyal: near(62, 34),
        })
    }

    /// How somebody votes and why.
    pub fn weigh(&self, seed: Seed, member: &Member, seat: u16, motion: &Motion<'_>) -> Reasons {
        let party = &self.parties[member.party];
        // Any change is a change: a small one already says where somebody stands.
        let strength = motion.push.signum() * (350 + motion.push.abs() * 65 / 100);
        let beliefs = [member.economy, member.customs, member.nature, member.world];
        let agrees: i64 = motion.law.position.iter().zip(beliefs).map(|(&wants, own)| wants * (own - 50)).sum();
        let side = match motion.author {
            None if party.inside => 28 + (party.bond - 500) / 14,
            None => (party.bond - 560) / 8,
            Some(author) if author == member.party => 62,
            Some(author) => (party.close_to(&self.parties[author]) - 62) * 2 / 3 - i64::from(party.inside) * 12,
        };
        let mut random =
            Random::new(seed, stream::VOTES, motion.number.wrapping_mul(1021) ^ u32::from(seat), Date::from_days(2));
        Reasons {
            belief: (agrees * strength * 14 / 1_000_000).clamp(-60, 60),
            side: side * (40 + member.loyal) / 100,
            streets: motion.streets.clamp(-22, 22)
                + if motion.author.is_none() { ((motion.approval - 430_000) / 14_000).clamp(-14, 14) } else { 0 },
            offer: i64::from(motion.offers.get(member.party).copied().unwrap_or(0)) * (130 - member.loyal) / 100,
            doubt: i64::from(random.below(25)) - 12,
        }
    }

    /// The votes of a house today, by party. Undecided members are counted apart.
    pub fn count(
        &self,
        rules: &Rules,
        seed: Seed,
        country: CountryId,
        house: usize,
        motion: &Motion<'_>,
    ) -> Vec<Tally> {
        let mut tallies = vec![Tally::default(); self.parties.len()];
        for seat in 0..self.members(house) {
            let Some(member) = self.member(rules, seed, country, house, seat) else { continue };
            let sum = self.weigh(seed, &member, seat, motion).sum();
            let tally = &mut tallies[member.party];
            match sum {
                sum if sum > DOUBT => tally.yes += 1,
                sum if sum < -DOUBT => tally.no += 1,
                _ => tally.open += 1,
            }
        }
        tallies
    }

    /// The vote itself: who was in doubt decides, and some stay at home.
    pub fn vote(
        &self,
        rules: &Rules,
        seed: Seed,
        country: CountryId,
        house: usize,
        motion: &Motion<'_>,
        day: Date,
    ) -> Tally {
        let sum = self.count(rules, seed, country, house, motion).iter().fold(Tally::default(), |a, b| Tally {
            yes: a.yes + b.yes,
            open: a.open + b.open,
            no: a.no + b.no,
        });
        let mut random = Random::new(seed, stream::VOTES, motion.number | 1 << 31, day);
        let luck = u32::from(sum.open);
        let yes = (luck * (30 + random.below(31)) / 100) as u16;
        let no = ((luck - u32::from(yes)) * (45 + random.below(36)) / 100) as u16;
        Tally { yes: sum.yes + yes, open: sum.open - yes - no, no: sum.no + no }
    }

    /// A month of the parties: who answers for the government wins and loses with it.
    pub fn month(
        &mut self,
        seed: Seed,
        country: CountryId,
        day: Date,
        approval: i64,
        head: Option<usize>,
        posts: &[u16],
    ) {
        let mut random = Random::new(seed, stream::PARTIES, country.0 | 1 << 29, day);
        let mood = (approval - 450_000) / 1000;
        let own = head.and_then(|at| self.parties.get(at)).cloned();
        let all_posts: i64 = posts.iter().map(|&count| i64::from(count)).sum::<i64>().max(1);
        let all_seats = i64::from(self.members(0)).max(1);
        for at in 0..self.parties.len() {
            let is_head = Some(at) == head;
            let seats = i64::from(self.seats[0][at]);
            let close = own.as_ref().map_or(50, |own| self.parties[at].close_to(own));
            let party = &mut self.parties[at];
            let luck = i64::from(random.below(9)) - 4;
            let pull = if is_head {
                mood * 2
            } else if party.inside {
                mood
            } else {
                -mood
            } + luck * 6;
            party.liked = (party.liked + party.liked * pull / 60_000).clamp(4_000, 800_000);
            // A party inside wants as many ministries as its seats are worth.
            let fair = i64::from(posts.get(at).copied().unwrap_or(0)) * 1000 / all_posts - seats * 1000 / all_seats;
            let goal = if is_head {
                960
            } else {
                210 + close * 4 + mood * 3 / 2 + if party.inside { 70 + fair.clamp(-250, 150) } else { 0 }
            };
            party.bond = (toward(party.bond, goal.clamp(20, 990), 14) + luck * 3).clamp(0, 1000);
            party.members += party.members * luck / 2_000;
        }
        let whole: i64 = self.parties.iter().map(|party| party.liked).sum::<i64>().max(1);
        self.parties.iter_mut().for_each(|party| party.liked = scale(party.liked, ONE, whole));
    }

    pub fn fits(&self, rules: &Rules, people: usize) -> bool {
        let count = self.parties.len();
        self.seats.iter().all(|seats| seats.len() == count && seats.iter().map(|&s| u32::from(s)).sum::<u32>() < 4_096)
            && self.parties.iter().all(|party| {
                rules.parties.iter().any(|line| line.number == party.kind)
                    && party.economy <= 100
                    && party.customs <= 100
                    && (0..=ONE).contains(&party.liked)
                    && (0..=1000).contains(&party.bond)
                    && party.leader.is_none_or(|leader| leader.index() < people)
            })
    }
}

/// One of some options, by weight.
pub fn pick(weights: &[u64], random: &mut Random) -> Option<usize> {
    let sum: u64 = weights.iter().sum();
    if sum == 0 {
        return None;
    }
    let mut left = ((u128::from(random.next_u64()) * u128::from(sum)) >> 64) as u64;
    weights.iter().position(|&weight| {
        let here = left < weight;
        left = left.saturating_sub(weight);
        here
    })
}

/// What the groups of a country think of a change, in points, by how many they are.
pub fn streets(law: &Law, shares: &[i64], sizes: &[i64; CROWDS]) -> i64 {
    let people: i64 = sizes.iter().sum::<i64>().max(1);
    law.parameters
        .iter()
        .zip(shares)
        .map(|(parameter, &share)| {
            let liked: i128 =
                parameter.moods.iter().zip(sizes).map(|(&mood, &size)| i128::from(mood) * i128::from(size)).sum();
            (liked * i128::from(share) / i128::from(people) / 500) as i64
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::rules;

    fn brazil() -> Parliament {
        let mut parliament = Parliament::new(
            rules(),
            Seed::new(7),
            CountryId(3),
            "BR",
            203_000_000,
            "2022-10-02".parse().ok(),
            "2026-01-01".parse().unwrap(),
        );
        parliament.parties[0].inside = true;
        parliament.parties[0].bond = 950;
        parliament
    }

    fn motion<'a>(law: &'a Law, push: i64, author: Option<usize>, offers: &'a [i16]) -> Motion<'a> {
        Motion { law, push, author, offers, approval: 450_000, streets: 0, number: 5 }
    }

    #[test]
    fn brazil_has_its_two_houses_and_every_seat_has_somebody() {
        let parliament = brazil();
        assert_eq!((parliament.members(0), parliament.members(1), parliament.parties.len()), (513, 81, 12));
        assert!((0..513).all(|seat| parliament.member(rules(), Seed::new(7), CountryId(3), 0, seat).is_some()));
        assert_eq!(parliament.member(rules(), Seed::new(7), CountryId(3), 0, 513), None);
        assert_eq!(needed(513, 600_000), 308);
        assert_eq!(needed(513, 0), 257);
    }

    #[test]
    fn who_believes_in_the_state_votes_for_a_larger_minimum_wage() {
        let parliament = brazil();
        let law = rules().laws.iter().find(|law| law.id == "minimum-wage").unwrap();
        let vote = |push| parliament.count(rules(), Seed::new(7), CountryId(3), 0, &motion(law, push, Some(1), &[]));
        let share = |tally: Tally| i64::from(tally.yes) * 100 / i64::from(tally.all().max(1));
        let (left, right) = {
            let by = |at: &usize| parliament.parties[*at].economy;
            let large: Vec<usize> = (0..12).filter(|&at| parliament.seats[0][at] >= 8 && at != 1).collect();
            (*large.iter().min_by_key(|at| by(at)).unwrap(), *large.iter().max_by_key(|at| by(at)).unwrap())
        };
        assert!(share(vote(400)[left]) > share(vote(400)[right]) + 20, "{:?}", vote(400));
        assert!(share(vote(-400)[left]) < share(vote(-400)[right]), "less of it is the other way round");
    }

    #[test]
    fn an_offer_and_a_place_in_the_government_bring_votes() {
        let mut parliament = brazil();
        let law = rules().laws.iter().find(|law| law.id == "tax-reform").unwrap();
        let yes = |parliament: &Parliament, offers: &[i16]| {
            parliament.count(rules(), Seed::new(7), CountryId(3), 0, &motion(law, 300, None, offers))[1].yes
        };
        let alone = yes(&parliament, &[]);
        assert!(yes(&parliament, &[0, 40]) > alone);
        parliament.parties[1].inside = true;
        parliament.parties[1].bond = 800;
        assert!(yes(&parliament, &[]) > alone);
    }

    #[test]
    fn beliefs_influence_and_do_not_decide_alone() {
        let parliament = brazil();
        let law = rules().laws.iter().find(|law| law.id == "guns").unwrap();
        let split = parliament.count(rules(), Seed::new(7), CountryId(3), 0, &motion(law, 500, None, &[]));
        assert!(split.iter().filter(|tally| tally.yes > 0 && tally.no > 0).count() >= 3, "{split:?}");
    }
}
