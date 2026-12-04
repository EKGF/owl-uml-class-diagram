//! XML escaping of text and attribute values.
use std::fmt;

/// Text escaped for XML character data and attribute values.
pub(crate) struct Escaped<'a>(pub(crate) &'a str);
impl fmt::Display for Escaped<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in self.0.chars() {
            match c {
                '&' => formatter.write_str("&amp;")?,
                '<' => formatter.write_str("&lt;")?,
                '>' => formatter.write_str("&gt;")?,
                '"' => formatter.write_str("&quot;")?,
                '\'' => formatter.write_str("&#39;")?,
                // XML 1.0 forbids most control characters outright.
                c if c.is_control() && !matches!(c, '\t' | '\n') => {
                    formatter.write_str("\u{fffd}")?
                },
                c => fmt::Write::write_char(formatter, c)?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Escaped;

    #[test]
    fn markup_and_control_characters_never_reach_the_document() {
        assert_eq!(
            Escaped("<a href=\"x\">&'\u{1}").to_string(),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;\u{fffd}"
        );
    }
}
