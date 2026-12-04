//! Text measurement with embedded font metrics, wrapping and escaping.
mod escape;
mod font;
mod metrics;
mod wrap;

pub(crate) use {
    escape::Escaped,
    font::{FAMILY, Font, Weight},
    wrap::Wrapper,
};
