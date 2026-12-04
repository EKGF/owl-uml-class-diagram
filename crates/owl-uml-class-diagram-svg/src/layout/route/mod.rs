//! Orthogonal edge routing that never passes through a box.
mod labels;
mod lateral;
mod ring;
mod router;
mod tree;

pub(crate) use router::Router;
