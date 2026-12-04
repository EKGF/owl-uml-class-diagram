//! Compact, deterministic number formatting.
use std::fmt;

/// A coordinate rounded to one decimal, without a trailing `.0`.
pub(crate) struct Num(pub(crate) f64);
impl fmt::Display for Num {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tenths = (self.0 * 10.0).round() as i64;
        let (whole, fraction) = (tenths / 10, (tenths % 10).abs());
        if tenths < 0 && whole == 0 {
            formatter.write_str("-")?;
        }
        if fraction == 0 {
            write!(formatter, "{whole}")
        } else {
            write!(formatter, "{whole}.{fraction}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Num;

    #[test]
    fn numbers_are_short_and_stable() {
        assert_eq!(Num(12.0).to_string(), "12");
        assert_eq!(Num(12.04).to_string(), "12");
        assert_eq!(Num(12.25).to_string(), "12.3");
        assert_eq!(Num(-0.5).to_string(), "-0.5");
        assert_eq!(Num(-3.0).to_string(), "-3");
    }
}
