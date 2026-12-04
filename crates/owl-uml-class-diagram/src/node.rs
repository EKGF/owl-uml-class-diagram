//! A box or value endpoint in a class neighbourhood.
use {
    crate::NodeKind,
    serde::{Deserialize, Serialize},
};

const XSD: &str = "http://www.w3.org/2001/XMLSchema#";

/// One resource drawn in the diagram.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// The IRI, or the typed RDF form of a literal.
    pub id:       String,
    /// The presentation label.
    pub label:    String,
    /// The role of this resource.
    pub kind:     NodeKind,
    /// A hyperlink for the box, if documented.
    pub link:     Option<String>,
    /// Declared by another ontology than the focus term.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub imported: bool,
    /// An RDF datatype rather than a class of individuals.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub datatype: bool,
    /// The vocabulary named under a box whose label another box shares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from:     Option<String>,
}
impl Node {
    /// A literal value endpoint, identified by its typed RDF form.
    pub fn literal(value: &oxrdf::Literal) -> Self {
        Self {
            id:       value.to_string(),
            label:    value.value().into(),
            kind:     NodeKind::LiteralValue,
            link:     None,
            imported: false,
            datatype: false,
            from:     None,
        }
    }

    /// A non-negative OWL count, parsed from the typed RDF value and never
    /// from its presentation label.
    pub fn count(&self) -> Option<u64> {
        if self.kind != NodeKind::LiteralValue {
            return None;
        }
        let literal = self.id.parse::<oxrdf::Literal>().ok()?;
        if !matches!(
            literal.datatype().as_str(),
            "http://www.w3.org/2001/XMLSchema#nonNegativeInteger" |
                "http://www.w3.org/2001/XMLSchema#integer"
        ) {
            return None;
        }
        literal.value().parse().ok()
    }

    /// The name of a datatype or class used as a member type.
    pub fn type_label(&self) -> String {
        self.id
            .strip_prefix(XSD)
            .map(|name| format!("xsd:{name}"))
            .unwrap_or_else(|| self.label.clone())
    }
}
