//! The closed set of resource roles a class diagram distinguishes.
use {
    serde::{Deserialize, Serialize},
    std::fmt,
};

/// The role a diagram node plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    /// A declared `owl:Class`.
    Class,
    /// A resource used as a class without a declaration.
    Resource,
    /// An `rdf:Property` or a property with conflicting OWL types.
    #[serde(rename = "RDF property")]
    RdfProperty,
    /// An `owl:ObjectProperty`.
    #[serde(rename = "Object property")]
    ObjectProperty,
    /// An `owl:DatatypeProperty`.
    #[serde(rename = "Datatype property")]
    DatatypeProperty,
    /// An `owl:AnnotationProperty`.
    #[serde(rename = "Annotation property")]
    AnnotationProperty,
    /// A named `owl:Restriction`.
    #[serde(rename = "OWL restriction")]
    OwlRestriction,
    /// An anonymous OWL class expression.
    #[serde(rename = "OWL expression")]
    OwlExpression,
    /// An anonymous `owl:unionOf` used as a domain.
    #[serde(rename = "OWL union")]
    OwlUnion,
    /// A literal value.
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

    fn caption(self) -> &'static str {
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
