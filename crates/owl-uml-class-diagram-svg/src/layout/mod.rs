//! Deterministic band layout and orthogonal routing.
mod band;
mod channel;
mod content;
mod diagram;
mod end_text;
mod geometry;
mod grid;
mod primitives;
mod route;

pub(crate) use {
    content::{Content, LABEL, Line},
    primitives::{Align, Head, Label, Path, Stroke},
};
pub use {
    diagram::Layout,
    geometry::{Point, Rect},
};
