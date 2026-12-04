//! The typed, versioned JSON schema of a class neighbourhood.
//!
//! Version history:
//! - 1: focus, edges and the fact budget.
//! - 2: SHACL shapes with fields, class axioms over anonymous OWL expressions,
//!   and the notation context of neighbouring classes.
pub use crate::{
    constraints::{Field, Shape},
    context::{Context, Inverse, PropertyUse},
    expression::{
        AxiomRelation,
        Bound,
        ClassAxiom,
        ClassExpression,
        PropertyExpression,
        Quantifier,
        RestrictionExpression,
    },
    kind::NodeKind,
    model::{Diagram, Edge, Node},
    projection::{
        Association,
        Bidirectional,
        ClassBox,
        ClassConstraint,
        ConstraintKind,
        Generalization,
        Member,
        NodeIndex,
        Note,
        Placement,
        Relation,
        Stereotype,
        UmlBox,
        UmlProjection,
    },
};

/// The JSON schema version this crate writes and reads.
pub const SCHEMA_VERSION: u32 = 3;
