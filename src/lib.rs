//! Decimal formatting for wei amounts using string arithmetic.
//!
//! The formatter never converts wei to a floating point number. It validates
//! unsigned 256-bit values and places the decimal point eighteen digits from
//! the right.

use std::error::Error;
use std::fmt;

pub const WEI_DECIMALS: usize = 18;
pub const MAX_WEI_DIGITS: usize = 78;
pub const MAX_WEI: &str = "115792089237316195423570985008687907853269984665640564039457584007913129639935";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeiError {
    Empty,
    InvalidDigit(char),
    TooLarge,
}

impl fmt::Display for WeiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeiError::Empty => write!(f, "wei amount is empty"),
            WeiError::InvalidDigit(ch) => write!(f, "invalid digit {ch:?}; expected 0-9"),
            WeiError::TooLarge => write!(f, "wei amount exceeds the uint256 range"),
        }
    }
}

impl Error for WeiError {}

pub fn format_wei(input: &str) -> Result<String, WeiError> {
    let digits = normalize(input)?;
    Ok(insert_decimal_point(digits))
}

fn normalize(input: &str) -> Result<&str, WeiError> {
    if input.is_empty() {
        return Err(WeiError::Empty);
    }
    for ch in input.chars() {
        if !ch.is_ascii_digit() {
            return Err(WeiError::InvalidDigit(ch));
        }
    }
    let trimmed = input.trim_start_matches('0');
    let digits = if trimmed.is_empty() { "0" } else { trimmed };
    validate_range(digits)?;
    Ok(digits)
}

fn validate_range(digits: &str) -> Result<(), WeiError> {
    if digits.len() < MAX_WEI_DIGITS {
        return Ok(());
    }
    if digits.len() > MAX_WEI_DIGITS {
        return Err(WeiError::TooLarge);
    }
    if digits <= MAX_WEI {
        Ok(())
    } else {
        Err(WeiError::TooLarge)
    }
}

fn insert_decimal_point(digits: &str) -> String {
    if digits == "0" {
        return String::from("0");
    }
    if digits.len() <= WEI_DECIMALS {
        let padding = WEI_DECIMALS - digits.len();
        let fraction = format!("{}{}", "0".repeat(padding), digits);
        return format!("0.{}", trim_fraction(&fraction));
    }
    let split = digits.len() - WEI_DECIMALS;
    let integer = &digits[..split];
    let fraction = trim_fraction(&digits[split..]);
    if fraction.is_empty() {
        String::from(integer)
    } else {
        format!("{integer}.{fraction}")
    }
}

fn trim_fraction(fraction: &str) -> &str {
    fraction.trim_end_matches('0')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_zero() {
        assert_eq!(format_wei("0").unwrap(), "0");
    }

    #[test]
    fn formats_one_wei() {
        assert_eq!(format_wei("1").unwrap(), "0.000000000000000001");
    }

    #[test]
    fn formats_one_ether() {
        assert_eq!(format_wei("1000000000000000000").unwrap(), "1");
    }

    #[test]
    fn formats_mixed_amount() {
        assert_eq!(format_wei("1234500000000000000").unwrap(), "1.2345");
    }

    #[test]
    fn formats_small_fraction() {
        assert_eq!(format_wei("1500000000000000000").unwrap(), "1.5");
    }

    #[test]
    fn formats_ten_ether() {
        assert_eq!(format_wei("10000000000000000000").unwrap(), "10");
    }

    #[test]
    fn strips_leading_zeroes() {
        assert_eq!(format_wei("0000000000000000001").unwrap(), "0.000000000000000001");
    }

    #[test]
    fn keeps_significant_fraction_digits() {
        assert_eq!(format_wei("1000000000000000001").unwrap(), "1.000000000000000001");
    }

    #[test]
    fn accepts_uint256_maximum() {
        assert_eq!(
            format_wei(MAX_WEI).unwrap(),
            "115792089237316195423570985008687907853269984665640564039457.584007913129639935"
        );
    }

    #[test]
    fn rejects_uint256_overflow() {
        let overflow = "115792089237316195423570985008687907853269984665640564039457584007913129639936";
        assert_eq!(format_wei(overflow), Err(WeiError::TooLarge));
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(format_wei(""), Err(WeiError::Empty));
    }

    #[test]
    fn rejects_non_digits() {
        assert_eq!(format_wei("12x"), Err(WeiError::InvalidDigit('x')));
    }

    #[test]
    fn rejects_decimal_points() {
        assert_eq!(format_wei("1.0"), Err(WeiError::InvalidDigit('.')));
    }

    #[test]
    fn displays_error_messages() {
        assert_eq!(WeiError::Empty.to_string(), "wei amount is empty");
        assert_eq!(WeiError::TooLarge.to_string(), "wei amount exceeds the uint256 range");
    }
}
