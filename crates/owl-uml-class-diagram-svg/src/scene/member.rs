//! One attribute, literal or path row in a class compartment.
use {
    super::{Link, Tag},
    owl_uml_class_diagram::Multiplicity,
};

/// A member row: `name : Type [m] {tags}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub(crate) name:         String,
    pub(crate) type_name:    Option<String>,
    pub(crate) multiplicity: Option<Multiplicity>,
    pub(crate) tags:         Vec<Tag>,
    pub(crate) link:         Option<Link>,
}
impl Member {
    /// A member with only a name, such as an enumeration literal.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name:         name.into(),
            type_name:    None,
            multiplicity: None,
            tags:         Vec::new(),
            link:         None,
        }
    }

    /// Types the member.
    pub fn typed(mut self, type_name: impl Into<String>) -> Self {
        self.type_name = Some(type_name.into());
        self
    }

    /// Adds the multiplicity.
    pub fn with_multiplicity(mut self, multiplicity: Multiplicity) -> Self {
        self.multiplicity = Some(multiplicity);
        self
    }

    /// Adds a constraint or modifier.
    pub fn with_tag(mut self, tag: Tag) -> Self {
        self.tags.push(tag);
        self
    }

    /// Links the row to the documentation of its property.
    pub fn linked(mut self, link: Link) -> Self {
        self.link = Some(link);
        self
    }

    /// The row as drawn.
    pub fn text(&self) -> String {
        let mut text = self.name.clone();
        if let Some(type_name) = &self.type_name {
            text.push_str(" : ");
            text.push_str(type_name);
        }
        if let Some(multiplicity) = self.multiplicity {
            text.push_str(&format!(" [{multiplicity}]"));
        }
        let tags = Tag::group(&self.tags);
        if !tags.is_empty() {
            text.push(' ');
            text.push_str(&tags);
        }
        text
    }
}
