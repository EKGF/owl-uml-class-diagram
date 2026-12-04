//! Python bindings: `owl_uml_class_diagram._native`.
//!
//! Every function exchanges JSON text; the Python package converts it to
//! and from `dict`.
mod errors;
mod functions;

use pyo3::prelude::*;

/// The native extension module.
#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    errors::register(module)?;
    functions::register(module)
}
