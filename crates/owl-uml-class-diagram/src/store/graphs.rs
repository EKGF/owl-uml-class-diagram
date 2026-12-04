//! The named graphs that hold each kind of input triple.
use oxrdf::NamedNode;

/// What an input triple contributes to a neighbourhood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GraphRole {
    /// Stated in the ontology of the focus class.
    Asserted,
    /// Derived by a reasoner; drawn as inferred unless also asserted.
    Inferred,
    /// Read only to describe neighbours: types, labels, ontology membership.
    Context,
}
impl GraphRole {
    /// The roles the assertion view reads.
    pub const ASSERTIONS: [Self; 2] = [Self::Asserted, Self::Inferred];
    /// The roles the metadata view reads.
    pub const METADATA: [Self; 3] =
        [Self::Asserted, Self::Inferred, Self::Context];

    /// The named graph holding triples of this role.
    pub fn graph(self) -> NamedNode {
        NamedNode::new_unchecked(match self {
            Self::Asserted => "urn:owl-uml-class-diagram:graph:asserted",
            Self::Inferred => "urn:owl-uml-class-diagram:graph:inferred",
            Self::Context => "urn:owl-uml-class-diagram:graph:context",
        })
    }
}
