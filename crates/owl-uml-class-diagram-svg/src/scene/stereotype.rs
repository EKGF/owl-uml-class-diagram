//! Discriminating stereotypes shown above a box name.
use std::fmt;

/// A UML stereotype; a declared class has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stereotype {
    /// A class used but not declared in the selected inputs.
    External,
    /// A placeholder source for a property without a specific domain.
    Any,
    /// The RDF class of classes or of properties.
    Metaclass,
    /// A class enumerating its literals.
    Enumeration,
    /// An RDF datatype.
    Datatype,
    /// An RDF property drawn as its own box.
    Property,
    /// An anonymous OWL expression drawn as its own box.
    Expression,
    /// A literal value drawn as its own box.
    Literal,
}
impl Stereotype {
    /// The stereotype name inside its guillemets.
    pub fn name(self) -> &'static str {
        match self {
            Self::External => "external",
            Self::Any => "any",
            Self::Metaclass => "metaclass",
            Self::Enumeration => "enumeration",
            Self::Datatype => "datatype",
            Self::Property => "property",
            Self::Expression => "expression",
            Self::Literal => "literal",
        }
    }
}
impl fmt::Display for Stereotype {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "\u{ab}{}\u{bb}", self.name())
    }
}
