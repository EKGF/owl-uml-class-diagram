//! Greedy line wrapping by measured width.
use super::Font;

/// Wraps text into lines no wider than a maximum, at spaces first, then at
/// camel-case, colon and punctuation boundaries, and only then between
/// characters. No character is ever dropped.
pub(crate) struct Wrapper {
    font:      Font,
    max_width: f64,
}
impl Wrapper {
    pub(crate) const fn new(font: Font, max_width: f64) -> Self {
        Self { font, max_width }
    }

    pub(crate) fn lines(&self, text: &str) -> Vec<String> {
        let mut lines = Vec::new(); // bounded: text is capped at 512 bytes.
        let mut line = String::new();
        for word in text.split(' ').filter(|w| !w.is_empty()) {
            for (index, piece) in self.pieces(word).into_iter().enumerate() {
                let candidate = match (line.is_empty(), index) {
                    (true, _) => piece.clone(),
                    (false, 0) => format!("{line} {piece}"),
                    (false, _) => format!("{line}{piece}"),
                };
                if line.is_empty() || self.fits(&candidate) {
                    line = candidate;
                } else {
                    lines.push(std::mem::take(&mut line));
                    line = piece;
                }
            }
        }
        if !line.is_empty() || lines.is_empty() {
            lines.push(line);
        }
        lines
    }

    fn fits(&self, text: &str) -> bool {
        self.font.width(text) <= self.max_width
    }

    /// A word split into pieces that each fit, preferring natural breaks.
    fn pieces(&self, word: &str) -> Vec<String> {
        if self.fits(word) {
            return vec![word.to_owned()];
        }
        let mut pieces = Vec::new(); // bounded: one per character at most.
        let mut piece = String::new();
        let mut previous: Option<char> = None;
        for c in word.chars() {
            let natural = previous.is_some_and(|p| {
                (p.is_lowercase() && c.is_uppercase()) ||
                    matches!(p, ':' | '/' | '#' | '-' | '_' | '.')
            });
            let mut extended = piece.clone();
            extended.push(c);
            if !piece.is_empty() && (natural || !self.fits(&extended)) {
                pieces.push(std::mem::take(&mut piece));
            }
            piece.push(c);
            previous = Some(c);
        }
        pieces.push(piece);
        self.rejoin(pieces)
    }

    /// Natural pieces merged back together while they still fit.
    fn rejoin(&self, pieces: Vec<String>) -> Vec<String> {
        let mut merged: Vec<String> = Vec::new(); // bounded: as `pieces`.
        for piece in pieces {
            match merged.last_mut() {
                Some(last) if self.fits(&format!("{last}{piece}")) => {
                    last.push_str(&piece)
                },
                _ => merged.push(piece),
            }
        }
        merged
    }
}

#[cfg(test)]
mod tests {
    use {
        super::Wrapper,
        crate::text::{Font, Weight},
    };

    fn wrapper(width: f64) -> Wrapper {
        Wrapper::new(Font::new(14.0, Weight::Regular), width)
    }

    #[test]
    fn short_text_stays_on_one_line() {
        assert_eq!(wrapper(200.0).lines("data product"), [
            "data product"
        ]);
    }

    #[test]
    fn long_text_wraps_at_spaces_and_keeps_every_character() {
        let lines =
            wrapper(120.0).lines("limited liability limited partnership");
        assert!(lines.len() > 1);
        assert_eq!(
            lines.join(" "),
            "limited liability limited partnership"
        );
    }

    #[test]
    fn long_identifiers_break_at_camel_case_without_losing_text() {
        let text = "cmns-org:OrganizationCoveringAgreementWithParties";
        let lines = wrapper(110.0).lines(text);
        assert!(lines.len() > 1);
        assert_eq!(lines.concat(), text);
    }
}
