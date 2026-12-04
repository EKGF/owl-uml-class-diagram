//! Python exceptions raised by the bindings.
use pyo3::{create_exception, exceptions::PyValueError, prelude::*};

create_exception!(
    _native,
    OwlUmlError,
    PyValueError,
    "Invalid input or a neighbourhood that violates a budget."
);
create_exception!(
    _native,
    JavaUnavailableError,
    OwlUmlError,
    "PlantUML rendering needs a Java runtime that is not available."
);
create_exception!(
    _native,
    PlantUmlError,
    OwlUmlError,
    "PlantUML failed to render."
);

pub(crate) fn core(error: owl_uml_class_diagram::Error) -> PyErr {
    OwlUmlError::new_err(error.to_string())
}

pub(crate) fn svg(error: owl_uml_class_diagram_svg::Error) -> PyErr {
    OwlUmlError::new_err(error.to_string())
}

pub(crate) fn plantuml(error: owl_uml_class_diagram_plantuml::Error) -> PyErr {
    match error {
        owl_uml_class_diagram_plantuml::Error::JavaMissing |
        owl_uml_class_diagram_plantuml::Error::JavaLauncher(_) => {
            JavaUnavailableError::new_err(error.to_string())
        },
        other => PlantUmlError::new_err(other.to_string()),
    }
}

pub(crate) fn json(error: serde_json::Error) -> PyErr {
    OwlUmlError::new_err(error.to_string())
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    module.add("OwlUmlError", py.get_type::<OwlUmlError>())?;
    module.add(
        "JavaUnavailableError",
        py.get_type::<JavaUnavailableError>(),
    )?;
    module.add("PlantUmlError", py.get_type::<PlantUmlError>())
}
