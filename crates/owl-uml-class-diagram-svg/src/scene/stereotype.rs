//! Discriminating stereotypes shown above a box name.
use {owl_uml_class_diagram::NodeKind, std::fmt};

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
    /// A non-class resource, such as a property, shown with its kind.
    Kind(NodeKind),
}
impl Stereotype {
    /// The stereotype name inside its guillemets.
    pub fn name(self) -> String {
        let name = match self {
            Self::External => "external",
            Self::Any => "any",
            Self::Metaclass => "metaclass",
            Self::Enumeration => "enumeration",
            Self::Datatype => "datatype",
            Self::Kind(kind) => return kind.to_string(),
        };
        name.to_owned()
    }
}
impl fmt::Display for Stereotype {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "\u{ab}{}\u{bb}", self.name())
    }
}
