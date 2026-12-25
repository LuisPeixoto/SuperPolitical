//! Decimal numbers of the sources as whole numbers, so that no value goes through floating point.

/// Reads `text` as a number with `places` digits after the point, rounding half away from zero. `1.5e3` works too.
pub fn decimal(text: &str, places: i32) -> Option<i64> {
    let text = text.trim();
    let (negative, text) = text.strip_prefix('-').map_or((false, text), |rest| (true, rest));
    let (digits, exponent) = match text.split_once(['e', 'E']) {
        Some((digits, exponent)) => (digits, exponent.parse::<i32>().ok()?),
        None => (text, 0),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let shift = exponent.checked_add(places)?.checked_sub(i32::try_from(fraction.len()).ok()?)?;
    let mut value = 0_i128;
    for digit in whole.bytes().chain(fraction.bytes()) {
        value = value.checked_mul(10)?.checked_add(i128::from(char::from(digit).to_digit(10)?))?;
    }
    let factor = 10_i128.checked_pow(shift.unsigned_abs());
    let value =
        if shift >= 0 { value.checked_mul(factor?)? } else { factor.map_or(0, |factor| (value + factor / 2) / factor) };
    i64::try_from(if negative { -value } else { value }).ok()
}

#[cfg(test)]
mod tests {
    use super::decimal;

    #[test]
    fn numbers_keep_only_the_digits_asked_for() {
        assert_eq!(decimal("42.53176", 5), Some(4_253_176));
        assert_eq!(decimal("-21.7", 5), Some(-2_170_000));
        assert_eq!(decimal("0.005", 2), Some(1));
        assert_eq!(decimal("-0.004", 2), Some(0));
        assert_eq!(decimal("2.7e3", 0), Some(2700));
        assert_eq!(decimal("5e-324", 3), Some(0));
        assert_eq!(decimal("788844284", 0), Some(788_844_284));
    }

    #[test]
    fn what_is_not_a_number_is_refused() {
        for text in ["", "-", ".", "1,5", "abc", "1.2.3", "1e", "99999999999999999999", "--1"] {
            assert_eq!(decimal(text, 0), None, "{text:?}");
        }
    }
}
