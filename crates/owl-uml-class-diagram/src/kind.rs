//! The closed set of resource roles a class diagram distinguishes.
use {
    serde::{Deserialize, Serialize},
    std::fmt,
};

/// The role a diagram node plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    /// `Class`.
    Class,
    /// `Resource`.
    Resource,
    /// `RdfProperty`.
    #[serde(rename = "RDF property")]
    RdfProperty,
    /// `ObjectProperty`.
    #[serde(rename = "Object property")]
    ObjectProperty,
    /// `DatatypeProperty`.
    #[serde(rename = "Datatype property")]
    DatatypeProperty,
    /// `AnnotationProperty`.
    #[serde(rename = "Annotation property")]
    AnnotationProperty,
    /// `OwlRestriction`.
    #[serde(rename = "OWL restriction")]
    OwlRestriction,
    /// `OwlExpression`.
    #[serde(rename = "OWL expression")]
    OwlExpression,
    /// `OwlUnion`.
    #[serde(rename = "OWL union")]
    OwlUnion,
    /// `LiteralValue`.
    #[serde(rename = "Literal value")]
    LiteralValue,
}
impl NodeKind {
    /// A named class or an otherwise untyped resource used as one.
    pub fn is_class_like(self) -> bool {
        matches!(self, Self::Class | Self::Resource)
    }

    /// A property of any RDF or OWL flavour.
    pub fn is_property(self) -> bool {
        matches!(
            self,
            Self::RdfProperty |
                Self::ObjectProperty |
                Self::DatatypeProperty |
                Self::AnnotationProperty
        )
    }

    /// A property declared to relate individuals to data values only.
    pub fn is_data(self) -> bool { self == Self::DatatypeProperty }

    /// Anonymous OWL syntax drawn as its own box.
    pub fn is_expression(self) -> bool {
        matches!(self, Self::OwlExpression | Self::OwlUnion)
    }

    /// The schema name of this kind.
    pub fn caption(self) -> &'static str {
        match self {
            Self::Class => "Class",
            Self::Resource => "Resource",
            Self::RdfProperty => "RDF property",
            Self::ObjectProperty => "Object property",
            Self::DatatypeProperty => "Datatype property",
            Self::AnnotationProperty => "Annotation property",
            Self::OwlRestriction => "OWL restriction",
            Self::OwlExpression => "OWL expression",
            Self::OwlUnion => "OWL union",
            Self::LiteralValue => "Literal value",
        }
    }
}
impl fmt::Display for NodeKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.caption())
    }
}
