//! A line between two boxes.
use super::{BoxId, End, Link, Tag};

/// The UML notation of a relation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationKind {
    /// A hollow triangle at the target, the more general class.
    Generalization,
    /// A solid line, with an open arrow at the target when navigable.
    Association {
        /// Whether the target end has an arrowhead.
        navigable: bool,
    },
    /// A dashed line with an open arrow, from a placeholder source.
    Dependency,
    /// A dashed line without arrowheads, such as `{disjoint}`.
    Constraint,
    /// A dotted line from a note to what it annotates.
    Anchor,
}

/// One drawn relation from `source` to `target`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    pub(crate) kind:       RelationKind,
    pub(crate) source:     BoxId,
    pub(crate) target:     BoxId,
    pub(crate) caption:    Option<String>,
    pub(crate) tags:       Vec<Tag>,
    pub(crate) source_end: End,
    pub(crate) target_end: End,
    pub(crate) link:       Option<Link>,
}
impl Relation {
    /// A relation of `kind` without adornments.
    pub fn new(kind: RelationKind, source: BoxId, target: BoxId) -> Self {
        Self {
            kind,
            source,
            target,
            caption: None,
            tags: Vec::new(),
            source_end: End::default(),
            target_end: End::default(),
            link: None,
        }
    }

    /// A caption on the line itself, such as `«equivalent»`.
    pub fn with_caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// A constraint on the whole line, such as `{disjoint}`.
    pub fn with_tag(mut self, tag: Tag) -> Self {
        self.tags.push(tag);
        self
    }

    /// The adornments at the source end.
    pub fn with_source_end(mut self, end: End) -> Self {
        self.source_end = end;
        self
    }

    /// The adornments at the target end.
    pub fn with_target_end(mut self, end: End) -> Self {
        self.target_end = end;
        self
    }

    /// Links the line labels to the documentation of the property.
    pub fn linked(mut self, link: Link) -> Self {
        self.link = Some(link);
        self
    }

    /// The notation.
    pub fn kind(&self) -> RelationKind { self.kind }

    /// The source box.
    pub fn source(&self) -> &BoxId { &self.source }

    /// The target box.
    pub fn target(&self) -> &BoxId { &self.target }

    /// The text drawn along the line, if any: caption then constraints.
    pub(crate) fn line_text(&self) -> Option<String> {
        let tags = Tag::group(&self.tags);
        match (&self.caption, tags.is_empty()) {
            (None, true) => None,
            (None, false) => Some(tags),
            (Some(caption), true) => Some(caption.clone()),
            (Some(caption), false) => Some(format!("{caption} {tags}")),
        }
    }
}
