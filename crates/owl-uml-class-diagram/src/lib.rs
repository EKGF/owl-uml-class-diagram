#![doc = include_str!("../README.md")]
mod anonymous_order;
mod axiom_plan;
mod constraint_projection;
mod constraints;
mod context;
mod context_read;
mod datatype;
mod display;
mod error;
mod escape;
mod expression;
mod expression_label;
mod generalization;
mod input;
mod kind;
mod label_lines;
mod labels;
mod layout;
mod metaclass;
mod model;
mod multiplicity;
mod neighborhood;
mod ontology;
mod options;
mod origin;
mod projection;
mod property_declaration;
mod read;
mod restriction;
pub mod schema;
mod shacl_class_view;
mod shorthand;
mod sources;
mod store;
mod turtle;
mod union_domain;
mod verbalization;

pub(crate) use read::Views;
pub use {
    error::Error,
    input::Triples,
    kind::NodeKind,
    model::{Diagram, Edge, Node},
    multiplicity::{Cardinality, Multiplicity},
    neighborhood::ClassNeighborhood,
    options::{FactLimit, Options},
    projection::Rendering as PlantUml,
    schema::SCHEMA_VERSION,
};
