//! PlantUML source accepted by the renderer.
use crate::Error;

/// The largest accepted source.
pub const MAX_SOURCE_BYTES: usize = 128 * 1024;

/// One PlantUML diagram, `@start…` to `@end…`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlantUmlSource(String);
impl PlantUmlSource {
    /// Validate `text` as exactly one diagram within the size budget.
    pub fn try_new(text: impl Into<String>) -> Result<Self, Error> {
        let text = text.into();
        if text.len() > MAX_SOURCE_BYTES {
            return Err(Error::TooLarge {
                what:  "PlantUML source",
                limit: MAX_SOURCE_BYTES as u64,
            });
        }
        if text.lines().any(|line| line.starts_with("@@@")) {
            return Err(Error::Source(
                "pipe protocol commands are not content",
            ));
        }
        let starts = text.lines().filter(|l| l.starts_with("@start")).count();
        let ends = text.lines().filter(|l| l.starts_with("@end")).count();
        if starts != 1 || ends != 1 {
            return Err(Error::Source("expected exactly one diagram"));
        }
        Ok(Self(text))
    }

    /// The source text.
    pub fn as_str(&self) -> &str { &self.0 }
}
