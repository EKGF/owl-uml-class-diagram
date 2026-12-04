//! A relationship between two nodes.
use {
    crate::Node,
    serde::{Deserialize, Serialize},
};

const DOMAIN: &str = "http://www.w3.org/2000/01/rdf-schema#domain";
const RANGE: &str = "http://www.w3.org/2000/01/rdf-schema#range";

/// One fact drawn as a relationship.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    /// A consequence absent from the asserted triples.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inferred:  bool,
    /// The source endpoint.
    pub from:      Node,
    /// The relation caption.
    pub relation:  String,
    /// The RDF predicate IRI, if the relation is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predicate: Option<String>,
    /// The target endpoint.
    pub to:        Node,
}
impl Edge {
    /// Whether this edge states `rdfs:domain`.
    pub fn declares_domain(&self) -> bool {
        self.predicate.as_deref() == Some(DOMAIN)
    }

    /// Whether this edge states `rdfs:range`.
    pub fn declares_range(&self) -> bool {
        self.predicate.as_deref() == Some(RANGE)
    }
}
