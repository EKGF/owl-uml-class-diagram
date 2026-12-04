//! The texts drawn at each end of a relation.
use {
    super::content::LABEL,
    crate::{
        scene::{Link, Relation, RelationKind},
        text::Wrapper,
    },
};

const LABEL_WIDTH: f64 = 170.0;

/// The text above and below the line at one end.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct EndText {
    pub(crate) upper: Option<String>,
    pub(crate) lower: Option<String>,
    pub(crate) link:  Option<Link>,
}
/// End texts wrapped into lines.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct EndLines {
    /// Lines above the line, top to bottom.
    pub(crate) upper: Vec<String>,
    /// Lines below the line, top to bottom.
    pub(crate) lower: Vec<String>,
    pub(crate) link:  Option<Link>,
}
impl EndLines {
    /// The widest line in pixels.
    pub(crate) fn width(&self) -> f64 {
        self.upper
            .iter()
            .chain(&self.lower)
            .map(|t| LABEL.width(t))
            .fold(0.0, f64::max)
    }

    /// Lines in all.
    pub(crate) fn count(&self) -> usize { self.upper.len() + self.lower.len() }
}
impl EndText {
    /// The texts at the source and target ends. A caption or line
    /// constraint goes above the line at the first end without a role.
    pub(crate) fn of(relation: &Relation) -> [EndText; 2] {
        let link = relation.link.clone();
        let mut source = EndText {
            upper: relation.source_end.upper().map(str::to_owned),
            lower: relation.source_end.lower(),
            link:  link.clone(),
        };
        let mut target = EndText {
            upper: relation.target_end.upper().map(str::to_owned),
            lower: relation.target_end.lower(),
            link,
        };
        // A generalization's constraints sit beside its triangle.
        if relation.kind != RelationKind::Generalization &&
            let Some(text) = relation.line_text()
        {
            match (&target.upper, &source.upper) {
                (None, _) => target.upper = Some(text),
                (Some(_), None) => source.upper = Some(text),
                (Some(_), Some(_)) => {
                    target.lower = Some(match target.lower.take() {
                        Some(lower) => format!("{lower} {text}"),
                        None => text,
                    })
                },
            }
        }
        [source, target]
    }

    /// The texts wrapped into lines.
    pub(crate) fn lines(&self) -> EndLines {
        let wrapper = Wrapper::new(LABEL, LABEL_WIDTH);
        let wrap = |text: &Option<String>| {
            text.as_deref()
                .map(|t| wrapper.lines(t))
                .unwrap_or_default()
        };
        EndLines {
            upper: wrap(&self.upper),
            lower: wrap(&self.lower),
            link:  self.link.clone(),
        }
    }
}
