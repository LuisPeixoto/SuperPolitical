//! What a town offers, from 0 to 1000, and how money changes it.

use sp_core::{ONE, scale};

macro_rules! list {
    ($(#[$doc:meta])* $name:ident { $($variant:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),* }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            pub const COUNT: usize = Self::ALL.len();

            pub const fn index(self) -> usize {
                self as usize
            }
        }
    };
}
pub(crate) use list;

list!(Service { Health, Education, Transport, Water, Energy, Internet, Safety, Housing });

pub type Offer = [u16; Service::COUNT];
/// Money for each person in a year.
pub type Money = [i64; Service::COUNT];

/// Months until most of the effect of money is felt (SIM-09): a police car arrives sooner than a sewer.
pub const DELAY: [i64; Service::COUNT] = [24, 48, 60, 72, 48, 30, 14, 72];
/// How a town divides what it spends when nothing is wrong, in thousandths.
pub const USUAL_CHOICE: [u8; Service::COUNT] = [70, 82, 28, 23, 5, 5, 15, 22];

/// Where the money of the national budget and of the regions arrives: health, education, infrastructure and safety, in thousandths of each area.
pub fn from_areas(health: i64, education: i64, infrastructure: i64, safety: i64) -> Money {
    let part = |share| scale(infrastructure, share, 1000);
    [health, education, part(400), part(250), part(150), part(80), safety, part(120)]
}

/// Where a service is going, given what it was on the first day, what is spent on it against what it costs to keep, and how much richer the
/// place is, both in millionths. Each step is harder than the one before (SIM-10).
pub fn goal(start: u16, spent: i64, richer: i64) -> i64 {
    let start = i64::from(start);
    let missing = 1000 - start;
    let extra = (spent - ONE).clamp(-700_000, ONE);
    let by_money = if extra > 0 { scale(missing, extra * 6 / 10, ONE) } else { scale(start, extra * 45 / 100, ONE) };
    let by_wealth = scale(missing, (richer - ONE).clamp(-500_000, 2 * ONE) * 28 / 100, ONE);
    (start + by_money + by_wealth).clamp(20, 995)
}

/// One month closer. Small steps are kept as chance by the caller, so slow services also move.
pub fn step(now: u16, goal: i64, service: usize, luck: i64) -> u16 {
    let now = i64::from(now);
    let way = goal - now;
    let steps = DELAY[service] / 2;
    let whole = way / steps;
    // What is left after the division happens some months and not others.
    let rest = (way % steps).abs() > luck.rem_euclid(steps);
    (now + whole + if rest { way.signum() } else { 0 }).clamp(0, 1000) as u16
}

/// A town puts more where it is behind the rest of its country, and a little more where who governs it cares the most.
pub fn choose(offer: &Offer, average: &[i64; Service::COUNT], cares: &[u8; Service::COUNT]) -> [u8; Service::COUNT] {
    let weights: [u64; Service::COUNT] = std::array::from_fn(|at| {
        let behind = (average[at] - i64::from(offer[at])).clamp(-150, 300);
        let cares = i64::from(cares[at]).clamp(0, 100) - 50;
        (i64::from(USUAL_CHOICE[at]) * (1000 + behind * 3 + cares * 6)).max(1000) as u64
    });
    let parts = sp_core::apportion(250, &weights);
    std::array::from_fn(|at| parts[at] as u8)
}

/// The average of the services that production needs: transport, water, energy and internet.
pub fn networks(offer: &Offer) -> i64 {
    [Service::Transport, Service::Water, Service::Energy, Service::Internet]
        .iter()
        .map(|service| i64::from(offer[service.index()]))
        .sum::<i64>()
        / 4
}

/// How good a town is to live and to work, in thousandths.
pub fn quality(offer: &Offer) -> u16 {
    ((networks(offer) * 4
        + i64::from(offer[Service::Education.index()]) * 2
        + i64::from(offer[Service::Safety.index()]) * 2
        + i64::from(offer[Service::Health.index()])
        + i64::from(offer[Service::Housing.index()]))
        / 10) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_helps_less_each_time_and_takes_its_time() {
        let same = goal(600, ONE, ONE);
        let more = goal(600, ONE * 3 / 2, ONE);
        let much_more = goal(600, 2 * ONE, ONE);
        assert_eq!(same, 600);
        assert!(more > same && more - same >= much_more - more, "{same} {more} {much_more}");
        assert!(goal(600, ONE / 2, ONE) < 500);
        let months = |service: usize| {
            let mut now = 600;
            (0..).find(|&month| {
                now = step(now, 800, service, month * 7);
                now >= 740
            })
        };
        assert!(months(Service::Safety.index()) < months(Service::Health.index()));
        assert!(months(Service::Health.index()) < months(Service::Water.index()));
    }

    #[test]
    fn a_town_repairs_what_is_worst() {
        let average = [600; Service::COUNT];
        let mut offer = [600; Service::COUNT];
        let usual = choose(&offer, &average, &[50; Service::COUNT]);
        offer[Service::Water.index()] = 300;
        let now = choose(&offer, &average, &[50; Service::COUNT]);
        assert!(now[Service::Water.index()] > usual[Service::Water.index()]);
        assert_eq!(now.iter().map(|&share| u32::from(share)).sum::<u32>(), 250);
    }
}
