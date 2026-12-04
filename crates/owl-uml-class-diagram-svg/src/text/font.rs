//! Advance-width measurement from the embedded Liberation Sans tables.
use super::metrics::{BOLD_EXTRA, BOLD_LATIN, REGULAR_EXTRA, REGULAR_LATIN};

const UNITS_PER_EM: f64 = 2048.0;
const FIRST: u32 = 0x20;
/// The CSS font stack drawn with these metrics. Arial and Helvetica share
/// the Liberation Sans advance widths, so measurement holds for all three.
pub(crate) const FAMILY: &str =
    "'Liberation Sans', Arial, Helvetica, sans-serif";

/// The stroke weight of a text run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Weight {
    Regular,
    Bold,
}

/// A font weight at one pixel size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Font {
    pub(crate) size:   f64,
    pub(crate) weight: Weight,
}
impl Font {
    pub(crate) const fn new(size: f64, weight: Weight) -> Self {
        Self { size, weight }
    }

    /// The rendered width of `text` in pixels.
    pub(crate) fn width(self, text: &str) -> f64 {
        let units: u64 = text.chars().map(|c| u64::from(self.advance(c))).sum();
        units as f64 * self.size / UNITS_PER_EM
    }

    /// The baseline-to-baseline distance of consecutive lines.
    pub(crate) fn line_height(self) -> f64 { (self.size * 1.25).round() }

    /// The distance from the top of a line box to its baseline.
    pub(crate) fn ascent(self) -> f64 { (self.size * 0.95).round() }

    fn advance(self, c: char) -> u16 {
        let (latin, extra) = match self.weight {
            Weight::Regular => (&REGULAR_LATIN, &REGULAR_EXTRA[..]),
            Weight::Bold => (&BOLD_LATIN, &BOLD_EXTRA[..]),
        };
        let code = u32::from(c);
        let known = code
            .checked_sub(FIRST)
            .and_then(|i| latin.get(usize::try_from(i).ok()?))
            .copied()
            .filter(|w| *w > 0)
            .or_else(|| extra.iter().find(|(e, _)| *e == c).map(|(_, w)| *w));
        known.unwrap_or_else(|| Self::fallback(c))
    }

    /// A conservative width for a character outside the embedded tables:
    /// a full em for wide scripts, otherwise the width of `M`.
    fn fallback(c: char) -> u16 {
        if c.is_control() || matches!(c, '\u{200b}'..='\u{200f}') {
            0
        } else if matches!(u32::from(c), 0x1100..=0x11ff | 0x2e80..=0xa4cf |
            0xac00..=0xd7af | 0xf900..=0xfaff | 0xff00..=0xff60 |
            0x1f300..=0x1faff | 0x20000..=0x3fffd)
        {
            2048
        } else {
            1706
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Font, Weight};

    #[test]
    fn widths_follow_the_embedded_arial_compatible_metrics() {
        let font = Font::new(2048.0, Weight::Regular);
        assert_eq!(font.width("a"), 1139.0);
        assert_eq!(font.width(" "), 569.0);
        assert!(
            Font::new(14.0, Weight::Bold).width("Person") >
                Font::new(14.0, Weight::Regular).width("Person")
        );
    }

    #[test]
    fn unknown_characters_are_never_narrower_than_latin_text() {
        let font = Font::new(10.0, Weight::Regular);
        assert_eq!(font.width("漢"), 10.0);
        assert!(font.width("\u{1d538}") > font.width("i"));
    }
}
