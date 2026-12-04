#![doc = include_str!("../README.md")]
mod edge;
mod error;
mod kind;
mod multiplicity;
mod neighborhood;
mod node;

pub use {
    edge::Edge,
    error::Error,
    kind::NodeKind,
    multiplicity::{Cardinality, Multiplicity},
    neighborhood::{ClassNeighborhood, FACT_LIMIT, SCHEMA_VERSION},
    node::Node,
};
