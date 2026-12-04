//! Orthogonal edge routing that never passes through a box.
mod labels;
mod lateral;
mod ring;
mod router;
mod self_loop;
mod tree;

pub(crate) use {
    router::Router,
    self_loop::{LOOP_ROOM, LOOP_STEP},
};
