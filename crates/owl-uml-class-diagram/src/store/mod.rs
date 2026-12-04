//! An in-memory RDF store and the pinned views the diagram reads through.
mod dataset;
mod graphs;
mod rows;
mod view;

pub(crate) use {
    dataset::Dataset,
    graphs::GraphRole,
    rows::Rows,
    view::RevisionView,
};

/// `rdf:type`.
pub(crate) const RDF_TYPE: &str =
    "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
/// The IRI prefix that loaded blank nodes are skolemized to.
pub(crate) const SKOLEM: &str = "urn:owl-uml-class-diagram:skolem:";
