//! Exact numbers. Nothing here rounds in a way that depends on the machine.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

use crate::codec::{Decode, DecodeError, Encode, Reader, Writer};

/// An amount in cents of a reference dollar of the year the data is from. Local currencies come with the economy (phase 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money(pub i64);

impl Money {
    pub const ZERO: Self = Self(0);

    pub fn from_units(units: i64) -> Self {
        Self(units.saturating_mul(100))
    }
}

impl Add for Money {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Money {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Neg for Money {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl AddAssign for Money {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl SubAssign for Money {
    fn sub_assign(&mut self, other: Self) {
        self.0 -= other.0;
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        write!(f, "{sign}{}.{:02}", self.0.unsigned_abs() / 100, self.0.unsigned_abs() % 100)
    }
}

impl Encode for Money {
    fn encode(&self, out: &mut Writer) {
        self.0.encode(out);
    }
}

impl Decode for Money {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        i64::decode(from).map(Self)
    }
}

/// A million parts: the whole of a share, an index on its first day, 100%. Every rate of the economy is counted in them.
pub const ONE: i64 = 1_000_000;

/// `amount × by ÷ over`, cut toward zero, without losing anything on the way. Over zero it is zero.
pub fn scale(amount: i64, by: i64, over: i64) -> i64 {
    if over == 0 {
        return 0;
    }
    let exact = i128::from(amount) * i128::from(by) / i128::from(over);
    i64::try_from(exact).unwrap_or(if exact < 0 { i64::MIN } else { i64::MAX })
}

/// A share of an amount, in millionths.
pub fn part(amount: i64, share: i64) -> i64 {
    scale(amount, share, ONE)
}

/// How much of `whole` is `amount`, in millionths.
pub fn ratio(amount: i64, whole: i64) -> i64 {
    scale(amount, ONE, whole)
}

/// Goes one of `steps` parts of the way. It always gets there: the last steps are of one unit.
pub fn toward(from: i64, to: i64, steps: i64) -> i64 {
    let step = (to - from) / steps.max(1);
    from + if step == 0 { (to - from).signum() } else { step }
}

/// A share or a probability between zero and almost four billion, with 32 bits after the point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Rate(pub u64);

impl Rate {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1 << 32);

    /// `part` of every `whole`. Nothing out of nothing is zero.
    pub fn of(part: u64, whole: u64) -> Self {
        if whole == 0 {
            return Self::ZERO;
        }
        Self(u64::try_from((u128::from(part) << 32) / u128::from(whole)).unwrap_or(u64::MAX))
    }

    /// The whole part and the 32 bits after the point of `count × rate`.
    pub fn split(self, count: u64) -> (u64, u32) {
        let product = u128::from(count) * u128::from(self.0);
        (u64::try_from(product >> 32).unwrap_or(u64::MAX), product as u32)
    }
}

impl Encode for Rate {
    fn encode(&self, out: &mut Writer) {
        self.0.encode(out);
    }
}

impl Decode for Rate {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        u64::decode(from).map(Self)
    }
}

/// Divides `total` in proportion to the weights, in whole parts that add up exactly to it (largest remainder). Ties go to the first.
/// Without any weight, the first gets everything; without anyone, there is nothing to divide.
pub fn apportion(total: u64, weights: &[u64]) -> Vec<u64> {
    let sum: u128 = weights.iter().map(|&w| u128::from(w)).sum();
    let mut parts = vec![0; weights.len()];
    if sum == 0 {
        if let Some(first) = parts.first_mut() {
            *first = total;
        }
        return parts;
    }
    let mut rest = total;
    let mut remainders: Vec<(u128, usize)> = Vec::with_capacity(weights.len());
    for (index, &weight) in weights.iter().enumerate() {
        let product = u128::from(total) * u128::from(weight);
        parts[index] = (product / sum) as u64;
        rest -= parts[index];
        remainders.push((product % sum, index));
    }
    // What is left is always less than the number of parts.
    let rest = rest as usize;
    if rest > 0 {
        remainders.select_nth_unstable_by(rest - 1, |a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for &(_, index) in &remainders[..rest] {
            parts[index] += 1;
        }
    }
    parts
}

/// One, in the logarithms of `log2`.
pub const LOG_ONE: u64 = 1 << 16;

/// The logarithm in base 2 with 16 bits after the point, worked out by squaring. Zero for zero.
pub fn log2(value: u64) -> u64 {
    if value == 0 {
        return 0;
    }
    let whole = u64::from(value.ilog2());
    // The number between 1 and 2, with 32 bits after the point.
    let mut rest = (u128::from(value) << 32) >> whole;
    let mut result = whole << 16;
    for bit in (0..16).rev() {
        rest = (rest * rest) >> 32;
        if rest >= 2 << 32 {
            rest >>= 1;
            result |= 1 << bit;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_always_add_up() {
        let weights = [3, 0, 7, 7, 1_000_000_007, 13];
        for total in [0, 1, 2, 5, 999, 8_200_000_000, u64::MAX] {
            let parts = apportion(total, &weights);
            assert_eq!(parts.iter().map(|&p| u128::from(p)).sum::<u128>(), u128::from(total));
            assert_eq!(parts[1], 0, "no weight, no share");
        }
    }

    #[test]
    fn the_largest_remainder_wins_and_ties_go_to_the_first() {
        assert_eq!(apportion(10, &[1, 1, 1]), [4, 3, 3]);
        assert_eq!(apportion(1, &[49, 51]), [0, 1]);
        assert_eq!(apportion(7, &[0, 0]), [7, 0]);
        assert!(apportion(7, &[]).is_empty());
    }

    #[test]
    fn a_rate_splits_what_is_whole_from_what_is_chance() {
        let third = Rate::of(1, 3);
        let (whole, fraction) = third.split(10);
        assert_eq!(whole, 3);
        assert!((1_431_655_700..1_431_655_770).contains(&fraction), "a third of 2^32, not {fraction}");
        assert_eq!(Rate::of(5, 0), Rate::ZERO);
        assert_eq!(Rate::ONE.split(42), (42, 0));
    }

    #[test]
    fn shares_of_an_amount_never_overflow_and_a_goal_is_always_reached() {
        assert_eq!((part(200, 75_000), ratio(15, 200), scale(-7, 1, 2)), (15, 75_000, -3));
        assert_eq!(part(i64::MAX, 3 * ONE), i64::MAX);
        assert_eq!(scale(5, 5, 0), 0);
        let mut at = 100;
        (0..200).for_each(|_| at = toward(at, -3, 12));
        assert_eq!(at, -3);
    }

    #[test]
    fn the_logarithm_is_exact_in_powers_and_close_between_them() {
        assert_eq!(log2(1), 0);
        assert_eq!(log2(1 << 40), 40 << 16);
        assert_eq!(log2(0), 0);
        // log2(10) = 3.3219281, times 65536 = 217706.6
        assert!((217_704..=217_706).contains(&log2(10)), "{}", log2(10));
        assert!((1..5000).all(|n| log2(n) <= log2(n + 1)));
    }

    #[test]
    fn money_is_written_with_its_cents() {
        assert_eq!(Money(-5).to_string(), "-0.05");
        assert_eq!(Money::from_units(1780).to_string(), "1780.00");
        assert_eq!([Money(150), Money(-50)].into_iter().sum::<Money>(), Money(100));
    }
}
