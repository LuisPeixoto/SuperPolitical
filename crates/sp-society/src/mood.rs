//! What each group of people thinks of its government (SOC-04). The same news is good for some and bad for others.

use sp_core::{ONE, toward};
use sp_people::Group;

use crate::services::list;

list!(
    /// People by what they live from.
    Crowd { Formal, Informal, Servant, Owner, Farmer, Retired, Student, Idle }
);

/// What moves people, each in millionths against what is usual: income, prices, work, taxes, services, safety, pensions, public jobs.
pub const FORCES: usize = 8;

/// By crowd and force: how many thousandths of satisfaction come with 1% of each one. Prices, taxes, lack of work and crime take it away.
const REACTIONS: [[i64; FORCES]; Crowd::COUNT] = [
    [22, -11, -16, -26, 5, -6, 0, 0],
    [18, -17, -20, -8, 7, -8, 0, 0],
    [12, -9, -4, -8, 6, -4, 4, 26],
    [15, -7, -7, -42, 3, -8, 0, -5],
    [17, -10, -5, -26, 4, -6, 0, 0],
    [4, -19, -2, -8, 10, -10, 26, 0],
    [9, -7, -17, -5, 13, -5, 0, 0],
    [12, -13, -26, -5, 8, -7, 0, 0],
];

/// Where each crowd goes with these forces, in thousandths.
pub fn goals(forces: &[i64; FORCES]) -> [i64; Crowd::COUNT] {
    REACTIONS.map(|reactions| {
        let sum: i64 =
            reactions.iter().zip(forces).map(|(&reaction, &force)| reaction * force.clamp(-300_000, 300_000)).sum();
        (490 + sum / 10_000).clamp(40, 960)
    })
}

pub fn feel(mood: &mut [i64; Crowd::COUNT], goals: &[i64; Crowd::COUNT]) {
    for (mood, &goal) in mood.iter_mut().zip(goals) {
        *mood = toward(*mood, goal, 7);
    }
}

/// How many people of each crowd there are in some groups of the population. `farmers` and `servants` are shares of who works, in millionths.
pub fn sizes(groups: &[u32], farmers: i64, servants: i64) -> [i64; Crowd::COUNT] {
    let mut sizes = [0; Crowd::COUNT];
    for (at, &count) in groups.iter().enumerate() {
        let (group, count) = (Group::at(at % sp_people::GROUPS), i64::from(count));
        let crowd = match (group.age, group.working) {
            (0, _) => continue,
            (4, _) => Crowd::Retired,
            (1, false) => Crowd::Student,
            (_, false) => Crowd::Idle,
            (_, true) if group.income == 2 => Crowd::Owner,
            (_, true) if group.schooled || group.income == 1 => Crowd::Formal,
            _ => Crowd::Informal,
        };
        sizes[crowd.index()] += count;
    }
    // Who works for the state and on the land comes out of the ones who work.
    let workers = sizes[Crowd::Formal.index()] + sizes[Crowd::Informal.index()];
    let servants = sp_core::part(workers, servants).min(sizes[Crowd::Formal.index()] / 2);
    let farmers =
        sp_core::part(workers, farmers).min(sizes[Crowd::Informal.index()] * 3 / 4 + sizes[Crowd::Formal.index()] / 4);
    let from_informal = farmers.min(sizes[Crowd::Informal.index()] * 3 / 4);
    sizes[Crowd::Formal.index()] -= servants + (farmers - from_informal);
    sizes[Crowd::Informal.index()] -= from_informal;
    sizes[Crowd::Servant.index()] = servants;
    sizes[Crowd::Farmer.index()] = farmers;
    sizes
}

/// The satisfaction of everybody, by how many they are.
pub fn average(mood: &[i64; Crowd::COUNT], sizes: &[i64; Crowd::COUNT]) -> i64 {
    let people: i64 = sizes.iter().sum();
    if people == 0 {
        return 500;
    }
    (mood.iter().zip(sizes).map(|(&mood, &size)| i128::from(mood) * i128::from(size)).sum::<i128>()
        / i128::from(people)) as i64
}

/// How many approve who governs, in millionths: the satisfaction of people, what is new and what is worn, and how much charm there is.
pub fn approval(satisfaction: i64, months_in_office: i64, charm: i64) -> i64 {
    let new = (12 - months_in_office).max(0) * 7;
    let worn = (months_in_office / 12).min(12) * 7;
    ((satisfaction + new - worn + (charm - 50) * 3 / 2) * 1000).clamp(30_000, 930_000).min(ONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_decision_is_not_the_same_for_everyone() {
        let usual = goals(&[0; FORCES]);
        let taxes = goals(&[0, 0, 0, 20_000, 0, 0, 0, 0]);
        let lost: Vec<i64> = usual.iter().zip(taxes).map(|(usual, now)| usual - now).collect();
        assert!(lost[Crowd::Owner.index()] > 3 * lost[Crowd::Student.index()], "{lost:?}");
        let prices = goals(&[0, 80_000, 0, 0, 0, 0, 0, 0]);
        assert!(prices[Crowd::Retired.index()] < prices[Crowd::Owner.index()]);
    }

    #[test]
    fn everybody_over_fourteen_is_in_one_crowd() {
        let groups: Vec<u32> = (0..sp_people::GROUPS as u32).map(|at| at * 3 + 1).collect();
        let adults: i64 = groups.iter().skip(12).map(|&count| i64::from(count)).sum();
        for (farmers, servants) in [(0, 0), (300_000, 200_000), (900_000, 900_000)] {
            let sizes = sizes(&groups, farmers, servants);
            assert_eq!(sizes.iter().sum::<i64>(), adults);
            assert!(sizes.iter().all(|&size| size >= 0), "{sizes:?}");
        }
    }
}
