//! How votes become offices and seats (ELE-08). The rules of each country are data; the arithmetic is the one of the laws: quotas, highest
//! averages, thresholds, districts, rounds and electoral colleges.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;
use sp_core::{ONE, Random, apportion};

const FILE: &str = include_str!("../../../data/government/systems.json");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HeadSystem {
    /// More than half of the votes, or a second round between the first two.
    TwoRounds,
    /// The same, and 40% is enough when nobody is closer than ten points.
    SoftRounds,
    /// Whoever has the most votes.
    Plurality,
    /// Each region gives its votes to who won there.
    College,
    /// The parliament chooses, so the seats count.
    Parliament,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    Dhondt,
    SainteLague,
    /// Whole quotas first, and then the largest remainders.
    Hare,
    Droop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HouseKind {
    Proportional,
    /// One seat for each district.
    Majority,
    /// Some of each one.
    Mixed,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct House {
    pub kind: HouseKind,
    #[serde(default = "dhondt")]
    pub method: Method,
    /// Whether each region chooses its own members.
    #[serde(default)]
    pub districts: Districts,
    /// Votes of the country a party needs to count, in ten-thousandths.
    #[serde(default)]
    pub threshold: i64,
    /// Fewest and most members of a region. Zero is no limit.
    #[serde(default)]
    pub least: u16,
    #[serde(default)]
    pub most: u16,
    /// In a mixed house, how many of each thousand members come from lists.
    #[serde(default)]
    pub proportional: i64,
    /// Whether the lists make up for what the districts did.
    #[serde(default)]
    pub corrects: bool,
    #[serde(default)]
    pub rounds: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Districts {
    #[default]
    Region,
    Nation,
}

const fn dhondt() -> Method {
    Method::Dhondt
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct System {
    pub head: HeadSystem,
    pub house: House,
    /// Of a hundred who may vote, how many usually do.
    pub turnout: i64,
    /// Whether voting is an obligation.
    #[serde(default)]
    pub duty: bool,
    /// The youngest age to vote.
    #[serde(default = "eighteen")]
    pub voting: u8,
    /// Signatures to found a party, in thousandths of the voters.
    #[serde(default = "three")]
    pub signatures: i64,
}

const fn eighteen() -> u8 {
    18
}

const fn three() -> i64 {
    3
}

#[derive(Deserialize)]
struct Systems {
    default: System,
    countries: BTreeMap<String, System>,
}

/// The rules of a country, by its code.
///
/// # Panics
///
/// When the file that comes with the program is wrong, which a test makes impossible.
pub fn system(code: &str) -> &'static System {
    static SYSTEMS: OnceLock<Systems> = OnceLock::new();
    let systems = SYSTEMS.get_or_init(|| serde_json::from_str(FILE).expect("the electoral systems are wrong"));
    systems.countries.get(code).unwrap_or(&systems.default)
}

/// Divides seats by votes. A draw goes to who has more votes and then to who comes first.
pub fn seats(method: Method, seats: u16, votes: &[u64]) -> Vec<u16> {
    let mut won = vec![0_u16; votes.len()];
    let all: u64 = votes.iter().sum();
    if all == 0 || seats == 0 {
        return won;
    }
    if matches!(method, Method::Hare | Method::Droop) {
        let quota = match method {
            Method::Droop => all / (u64::from(seats) + 1) + 1,
            _ => all.div_ceil(u64::from(seats)),
        };
        let mut left = seats;
        for (won, &votes) in won.iter_mut().zip(votes) {
            *won = ((votes / quota) as u16).min(left);
            left -= *won;
        }
        let mut rests: Vec<usize> = (0..votes.len()).filter(|&at| votes[at] > 0).collect();
        rests.sort_by_key(|&at| (std::cmp::Reverse(votes[at] % quota), std::cmp::Reverse(votes[at]), at));
        for at in rests.into_iter().cycle().take(usize::from(left)) {
            won[at] += 1;
        }
        return won;
    }
    let divisor = |won: u16| match method {
        Method::SainteLague => 2 * u64::from(won) + 1,
        _ => u64::from(won) + 1,
    };
    for _ in 0..seats {
        // The highest average, without fractions: a/b > c/d is a*d > c*b.
        let best = (0..votes.len()).filter(|&at| votes[at] > 0).reduce(|a, b| {
            let (left, right) = (
                u128::from(votes[a]) * u128::from(divisor(won[b])),
                u128::from(votes[b]) * u128::from(divisor(won[a])),
            );
            if right > left || (right == left && votes[b] > votes[a]) { b } else { a }
        });
        if let Some(best) = best {
            won[best] += 1;
        }
    }
    won
}

/// Lists that run together count as one, and then divide what they won in the same way (coalitions and federations).
pub fn seats_together(method: Method, total: u16, votes: &[u64], group: &[usize]) -> Vec<u16> {
    let count = group.iter().max().map_or(0, |&last| last + 1);
    let mut sums = vec![0; count];
    group.iter().zip(votes).for_each(|(&group, &votes)| sums[group] += votes);
    let of_groups = seats(method, total, &sums);
    let mut won = vec![0; votes.len()];
    for (at, &seats_here) in of_groups.iter().enumerate() {
        let inside: Vec<u64> = votes.iter().zip(group).map(|(&v, &g)| if g == at { v } else { 0 }).collect();
        for (won, more) in won.iter_mut().zip(seats(method, seats_here, &inside)) {
            *won += more;
        }
    }
    won
}

/// How many members each region chooses, by its people.
pub fn by_region(house: &House, members: u16, people: &[u64]) -> Vec<u16> {
    let lived = people.iter().filter(|&&people| people > 0).count() as u16;
    if lived == 0 {
        return vec![0; people.len()];
    }
    let least = house.least.max(1).min(members / lived.max(1));
    let most = if house.most == 0 { members } else { house.most.max(members.div_ceil(lived)) };
    let mut shares: Vec<u16> =
        apportion(u64::from(members), people).into_iter().map(|share| (share as u16).min(most)).collect();
    shares
        .iter_mut()
        .zip(people)
        .filter(|(_, people)| **people > 0)
        .for_each(|(share, _)| *share = (*share).max(least));
    // What the limits gave or took comes from the regions with most room.
    loop {
        let sum: u16 = shares.iter().sum();
        let next = match sum.cmp(&members) {
            std::cmp::Ordering::Equal => return shares,
            std::cmp::Ordering::Greater => (0..shares.len())
                .filter(|&at| shares[at] > least)
                .max_by_key(|&at| (u64::from(shares[at]) * 1_000_000 / people[at].max(1), at))
                .map(|at| (at, false)),
            std::cmp::Ordering::Less => (0..shares.len())
                .filter(|&at| people[at] > 0 && shares[at] < most)
                .min_by_key(|&at| (u64::from(shares[at]) * 1_000_000 / people[at], at))
                .map(|at| (at, true)),
        };
        match next {
            Some((at, true)) => shares[at] += 1,
            Some((at, false)) => shares[at] -= 1,
            None => return shares,
        }
    }
}

/// The members of a house from the votes of each party in each region. `random` is how each small district differs from its region.
pub fn elect_house(house: &House, members: u16, people: &[u64], votes: &[Vec<u64>], random: &mut Random) -> Vec<u16> {
    let parties = votes.first().map_or(0, Vec::len);
    let sum: Vec<u64> = (0..parties).map(|party| votes.iter().map(|region| region[party]).sum()).collect();
    let all: u64 = sum.iter().sum();
    let counts =
        |party: usize| u128::from(sum[party]) * 10_000 >= u128::from(all) * house.threshold.unsigned_abs() as u128;
    let kept = |votes: &[u64]| -> Vec<u64> {
        votes.iter().enumerate().map(|(party, &votes)| if counts(party) { votes } else { 0 }).collect()
    };
    let add = |mut a: Vec<u16>, b: Vec<u16>| {
        a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
        a
    };
    let lists = |members: u16| match house.districts {
        Districts::Nation => seats(house.method, members, &kept(&sum)),
        Districts::Region => by_region(house, members, people)
            .into_iter()
            .zip(votes)
            .map(|(members, votes)| seats(house.method, members, &kept(votes)))
            .fold(vec![0; parties], add),
    };
    let mut districts = |members: u16| {
        let mut won = vec![0_u16; parties];
        for (members, votes) in
            by_region(&House { least: 1, most: 0, ..house.clone() }, members, people).into_iter().zip(votes)
        {
            for _ in 0..members {
                // A district is its region, moved by a third up or down for each party.
                let best = (0..parties).max_by_key(|&party| {
                    let local = u128::from(votes[party]) * u128::from(660 + random.below(681));
                    (local, std::cmp::Reverse(party))
                });
                if let Some(best) = best.filter(|_| votes.iter().any(|&votes| votes > 0)) {
                    won[best] += 1;
                }
            }
        }
        won
    };
    match house.kind {
        HouseKind::Proportional => lists(members),
        HouseKind::Majority => districts(members),
        HouseKind::Mixed => {
            let from_lists = (i64::from(members) * house.proportional / 1000) as u16;
            let direct = districts(members - from_lists);
            if !house.corrects {
                return add(direct, seats(house.method, from_lists, &kept(&sum)));
            }
            // The lists give each party what is missing for its share. Who won too much keeps it, and the others divide what is left.
            let mut fair = seats(house.method, members, &kept(&sum));
            for _ in 0..parties {
                let locked: u16 = (0..parties).filter(|&at| direct[at] > fair[at]).map(|at| direct[at]).sum();
                if locked == 0 {
                    break;
                }
                let rest: Vec<u64> =
                    kept(&sum).iter().enumerate().map(|(at, &v)| if direct[at] > fair[at] { 0 } else { v }).collect();
                let again = seats(house.method, members.saturating_sub(locked), &rest);
                fair = (0..parties).map(|at| if direct[at] > fair[at] { direct[at] } else { again[at] }).collect();
            }
            fair
        }
    }
}

/// What a round decided: somebody won, or two go to the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Won(usize),
    Runoff(usize, usize),
}

/// Who wins the vote for one office. `regions` has the votes of each candidate in each region and how many electors it has, for a college.
pub fn decide(system: HeadSystem, votes: &[u64], regions: &[(Vec<u64>, u64)]) -> Option<Outcome> {
    let order = |votes: &[u64]| {
        let mut order: Vec<usize> = (0..votes.len()).collect();
        order.sort_by_key(|&at| (std::cmp::Reverse(votes[at]), at));
        order
    };
    let first = order(votes);
    let (&best, second) = (first.first()?, first.get(1));
    let all: u64 = votes.iter().sum();
    let share = |at: usize| (u128::from(votes[at]) * ONE as u128 / u128::from(all.max(1))) as i64;
    match (system, second) {
        (_, None) | (HeadSystem::Plurality | HeadSystem::Parliament, _) => Some(Outcome::Won(best)),
        (HeadSystem::College, _) => {
            let mut electors = vec![0; votes.len()];
            for (votes, count) in regions {
                if let Some(&winner) = order(votes).first().filter(|&&winner| votes[winner] > 0) {
                    electors[winner] += count;
                }
            }
            order(&electors).first().map(|&winner| Outcome::Won(winner))
        }
        (_, Some(&second)) => {
            let soft = system == HeadSystem::SoftRounds
                && (share(best) >= 450_000 || (share(best) >= 400_000 && share(best) - share(second) >= 100_000));
            Some(if share(best) > ONE / 2 || soft { Outcome::Won(best) } else { Outcome::Runoff(best, second) })
        }
    }
}

#[cfg(test)]
mod tests {
    use sp_core::Seed;

    use super::*;

    /// The house of representatives of the Netherlands, 22 November 2023: 150 seats, one district, and a whole quota to count.
    #[test]
    fn the_dutch_vote_of_2023_gives_its_real_seats() {
        let votes = [
            2_450_878, 1_643_073, 1_589_519, 1_343_287, 656_292, 485_551, 345_822, 328_225, 246_765, 235_148, 232_963,
            217_270, 212_532, 178_802, 71_345,
        ];
        let real = [37, 25, 24, 20, 9, 7, 5, 5, 3, 3, 3, 3, 3, 2, 1];
        assert_eq!(seats(Method::Dhondt, 150, &votes), real);
        let mut random = Random::new(Seed::new(1), 1, 1, sp_core::Date::from_days(0));
        // The small parties without a seat are together at the end, and the threshold leaves them out.
        let mut with_others = votes.to_vec();
        with_others.extend([65_000, 60_000, 40_254, 30_000]);
        let found = elect_house(&system("NL").house, 150, &[17_900_000], &[with_others], &mut random);
        assert_eq!(found[..15], real);
        assert_eq!(found[15..], [0; 4]);
    }

    /// The senate of Uruguay, 27 October 2019: 30 seats in one district.
    #[test]
    fn the_uruguayan_vote_of_2019_gives_its_real_seats() {
        let votes = [949_376, 696_452, 300_177, 268_736, 33_461, 26_313, 23_580, 19_728, 19_392, 6_363, 1_387];
        assert_eq!(seats(Method::Dhondt, 30, &votes), [13, 10, 4, 3, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn each_method_favours_who_it_should() {
        // The example of every handbook: 230 000 votes, 8 seats.
        let votes = [100_000, 80_000, 30_000, 20_000];
        assert_eq!(seats(Method::Dhondt, 8, &votes), [4, 3, 1, 0]);
        assert_eq!(seats(Method::SainteLague, 8, &votes), [3, 3, 1, 1]);
        assert_eq!(seats(Method::Hare, 8, &votes), [3, 3, 1, 1]);
        assert_eq!(seats(Method::Droop, 8, &votes).iter().sum::<u16>(), 8);
        assert_eq!(seats(Method::Dhondt, 5, &[0, 0]), [0, 0]);
        // Two small lists that run together win what neither would win alone.
        assert_eq!(seats(Method::Dhondt, 5, &[60, 30, 11, 11]), [4, 1, 0, 0]);
        assert_eq!(seats_together(Method::Dhondt, 5, &[60, 30, 11, 11], &[0, 1, 2, 2]), [3, 1, 1, 0]);
    }

    #[test]
    fn regions_keep_their_limits_and_every_seat_is_given() {
        let brazil = &system("BR").house;
        let people = [44_000_000, 20_000_000, 16_000_000, 600_000, 700_000, 0, 3_000_000];
        let shares = by_region(brazil, 200, &people);
        assert_eq!(shares.iter().sum::<u16>(), 200);
        assert!(shares[0] <= 70 && shares[3] >= 8 && shares[5] == 0, "{shares:?}");
        assert_eq!(by_region(&system("GB").house, 3, &[5, 5, 5, 5]).iter().sum::<u16>(), 3);
    }

    #[test]
    fn a_house_that_corrects_is_fair_and_one_of_districts_is_not() {
        let mut random = Random::new(Seed::new(3), 1, 1, sp_core::Date::from_days(0));
        let votes = vec![vec![410_000, 330_000, 140_000, 120_000]; 10];
        let people = vec![1_000_000; 10];
        let mut of = |code: &str| elect_house(&system(code).house, 400, &people, &votes, &mut random);
        let (germany, britain, mexico) = (of("DE"), of("GB"), of("MX"));
        assert!(germany[3].abs_diff(48) <= 6, "{germany:?}");
        assert!(britain[0] > 230 && britain[3] < 10, "{britain:?}");
        assert!(mexico[0] > germany[0] && mexico[0] < britain[0], "{mexico:?}");
        assert!([germany, britain, mexico].iter().all(|won| won.iter().sum::<u16>() == 400));
    }

    #[test]
    fn one_office_is_decided_by_the_rule_of_the_country() {
        use HeadSystem::{College, Parliament, Plurality, SoftRounds, TwoRounds};
        let votes = [42, 31, 27];
        assert_eq!(decide(Plurality, &votes, &[]), Some(Outcome::Won(0)));
        assert_eq!(decide(Parliament, &votes, &[]), Some(Outcome::Won(0)));
        assert_eq!(decide(TwoRounds, &votes, &[]), Some(Outcome::Runoff(0, 1)));
        assert_eq!(decide(SoftRounds, &votes, &[]), Some(Outcome::Won(0)));
        assert_eq!(decide(TwoRounds, &[51, 49], &[]), Some(Outcome::Won(0)));
        // Who loses the votes can win the college.
        let regions = [(vec![51, 49], 20), (vec![51, 49], 20), (vec![10, 90], 30)];
        assert_eq!(decide(College, &[112, 188], &regions), Some(Outcome::Won(0)));
        assert_eq!(decide(TwoRounds, &[], &[]), None);
    }
}
