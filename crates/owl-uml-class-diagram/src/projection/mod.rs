//! The renderer-neutral UML projection of a class neighbourhood.
mod build;
mod model;
mod plantuml;

pub(crate) use build::Projector;
pub use {
    model::{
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
    plantuml::Rendering,
};
