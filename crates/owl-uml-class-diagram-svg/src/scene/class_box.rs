//! A class, element or note box.
use super::{BoxId, Link, Member, Stereotype, Tag};

/// How a box is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxShape {
    /// A UML class with name, member and constraint compartments.
    Class,
    /// A UML note with a folded corner holding free text.
    Note,
}

/// One box of the diagram.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassBox {
    pub(crate) id:          BoxId,
    pub(crate) name:        String,
    pub(crate) shape:       BoxShape,
    pub(crate) from:        Option<String>,
    pub(crate) stereotype:  Option<Stereotype>,
    pub(crate) placeholder: bool,
    pub(crate) link:        Option<Link>,
    pub(crate) members:     Vec<Member>,
    pub(crate) constraints: Vec<Tag>,
}
impl ClassBox {
    /// A class box.
    pub fn class(id: BoxId, name: impl Into<String>) -> Self {
        Self::new(id, name.into(), BoxShape::Class)
    }

    /// A note box holding `text`.
    pub fn note(id: BoxId, text: impl Into<String>) -> Self {
        Self::new(id, text.into(), BoxShape::Note)
    }

    fn new(id: BoxId, name: String, shape: BoxShape) -> Self {
        Self {
            id,
            name,
            shape,
            from: None,
            stereotype: None,
            placeholder: false,
            link: None,
            members: Vec::new(),
            constraints: Vec::new(),
        }
    }

    /// Adds the stereotype.
    pub fn with_stereotype(mut self, stereotype: Stereotype) -> Self {
        self.stereotype = Some(stereotype);
        self.placeholder = stereotype == Stereotype::Any;
        self
    }

    /// Names the vocabulary under a name another box shares.
    pub fn from_vocabulary(mut self, vocabulary: impl Into<String>) -> Self {
        self.from = Some(vocabulary.into());
        self
    }

    /// Links the box to its documentation.
    pub fn linked(mut self, link: Link) -> Self {
        self.link = Some(link);
        self
    }

    /// Adds a member row.
    pub fn with_member(mut self, member: Member) -> Self {
        self.members.push(member);
        self
    }

    /// Adds a class constraint row such as `{no p}`.
    pub fn with_constraint(mut self, constraint: Tag) -> Self {
        self.constraints.push(constraint);
        self
    }

    /// The identity.
    pub fn id(&self) -> &BoxId { &self.id }

    /// The displayed name, or the note text.
    pub fn name(&self) -> &str { &self.name }

    /// The stereotype, if any.
    pub fn stereotype(&self) -> Option<Stereotype> { self.stereotype }

    /// The member rows.
    pub fn members(&self) -> &[Member] { &self.members }

    /// The class constraint rows.
    pub fn constraints(&self) -> &[Tag] { &self.constraints }

    /// The drawn shape.
    pub fn shape(&self) -> BoxShape { self.shape }

    pub(crate) fn add_member(&mut self, member: Member) {
        if !self.members.contains(&member) {
            self.members.push(member);
        }
    }
}
