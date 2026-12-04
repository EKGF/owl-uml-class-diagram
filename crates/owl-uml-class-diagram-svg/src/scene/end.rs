//! The adornments at one end of a relation.
use {super::Tag, owl_uml_class_diagram::Multiplicity};

/// A role name, multiplicity and modifiers at one line end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct End {
    pub(crate) role:         Option<String>,
    pub(crate) multiplicity: Option<Multiplicity>,
    pub(crate) tags:         Vec<Tag>,
}
impl End {
    /// An end with a role name.
    pub fn role(role: impl Into<String>) -> Self {
        Self { role: Some(role.into()), ..Self::default() }
    }

    /// Adds the multiplicity.
    pub fn with_multiplicity(mut self, multiplicity: Multiplicity) -> Self {
        self.multiplicity = Some(multiplicity);
        self
    }

    /// Adds a modifier such as `{qualified}`.
    pub fn with_tag(mut self, tag: Tag) -> Self {
        self.tags.push(tag);
        self
    }

    /// Whether nothing is drawn at this end.
    pub fn is_empty(&self) -> bool {
        self.role.is_none() &&
            self.multiplicity.is_none() &&
            self.tags.is_empty()
    }

    /// The text above the line: the role name.
    pub(crate) fn upper(&self) -> Option<&str> { self.role.as_deref() }

    /// The text below the line: multiplicity, then modifiers.
    pub(crate) fn lower(&self) -> Option<String> {
        let tags = Tag::group(&self.tags);
        let text = match (self.multiplicity, tags.is_empty()) {
            (None, true) => return None,
            (None, false) => tags,
            (Some(m), true) => m.to_string(),
            (Some(m), false) => format!("{m} {tags}"),
        };
        Some(text)
    }
}
