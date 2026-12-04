//! Typed anonymous OWL class expressions and the axioms that use them.
mod axioms;
mod model;
mod ocl;
mod read;
mod vocabulary;

pub(crate) use axioms::Axioms;
pub use model::{
    AxiomRelation,
    Bound,
    ClassAxiom,
    ClassExpression,
    PropertyExpression,
    Quantifier,
    RestrictionExpression,
};
