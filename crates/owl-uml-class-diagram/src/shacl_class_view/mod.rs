//! Read SHACL constraints for class-diagram enrichment.
mod model;
pub(crate) mod read;

pub(crate) use model::{Property, SH, Shape};
