//! The UML scene: class boxes, members, relations and notes to draw.
mod class_box;
mod composition;
mod end;
mod from_projection;
mod identity;
mod member;
mod notation;
mod relation;
mod stereotype;
mod tag;

pub use {
    class_box::{BoxShape, ClassBox},
    composition::Scene,
    end::End,
    identity::{BoxId, Link},
    member::Member,
    relation::{Relation, RelationKind},
    stereotype::Stereotype,
    tag::Tag,
};
