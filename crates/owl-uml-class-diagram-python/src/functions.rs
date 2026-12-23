//! The exported functions.
use {
    crate::errors,
    owl_uml_class_diagram::{ClassNeighborhood, FactLimit, Options, Triples},
    owl_uml_class_diagram_plantuml::{
        JarSource,
        JreSource,
        PlantUmlRenderer,
        PlantUmlSource,
    },
    owl_uml_class_diagram_svg::{Theme, render},
    oxrdf::NamedNode,
    pyo3::prelude::*,
    std::{collections::BTreeMap, path::PathBuf},
};

/// The neighbourhood of `focus` in Turtle or N-Triples `triples`, as JSON.
#[pyfunction]
#[pyo3(signature = (triples, focus, language, fact_limit, prefixes))]
fn neighborhood(
    py: Python<'_>,
    triples: String,
    focus: String,
    language: String,
    fact_limit: Option<usize>,
    prefixes: BTreeMap<String, String>,
) -> PyResult<String> {
    py.allow_threads(|| {
        let mut options = Options::default().with_language(language);
        if let Some(limit) = fact_limit {
            options = options.with_fact_limit(
                FactLimit::try_new(limit).map_err(errors::core)?,
            );
        }
        for (prefix, namespace) in prefixes {
            options = options.with_prefix(prefix, namespace);
        }
        let focus = NamedNode::new(focus)
            .map_err(|e| errors::OwlUmlError::new_err(e.to_string()))?;
        ClassNeighborhood::from_triples(
            futures::executor::block_on(Triples::from_turtle(&triples))
                .map_err(errors::core)?,
            &focus,
            &options,
        )
        .and_then(|n| n.to_json())
        .map_err(errors::core)
    })
}

fn parse(neighborhood: &str) -> PyResult<ClassNeighborhood> {
    ClassNeighborhood::parse(neighborhood).map_err(errors::core)
}

/// The UML projection of a neighbourhood JSON document, as JSON.
#[pyfunction]
fn projection(neighborhood: &str) -> PyResult<String> {
    serde_json::to_string(&parse(neighborhood)?.projection())
        .map_err(errors::json)
}

/// PlantUML source and description of a neighbourhood JSON document.
#[pyfunction]
fn to_plantuml(neighborhood: &str) -> PyResult<(String, String)> {
    let rendering = parse(neighborhood)?.to_plantuml();
    Ok((rendering.source, rendering.description))
}

/// Native SVG of a neighbourhood JSON document; no Java needed.
#[pyfunction]
fn render_svg(neighborhood: &str, fixed_colors: bool) -> PyResult<String> {
    let theme = if fixed_colors {
        Theme::Fixed
    } else {
        Theme::Adaptive
    };
    render(&parse(neighborhood)?, theme)
        .map(|rendering| rendering.svg().to_owned())
        .map_err(errors::svg)
}

/// SVG of any PlantUML source, with Java and the pinned jar provisioned in
/// `cache`.
#[pyfunction]
fn render_plantuml_svg(
    py: Python<'_>,
    source: String,
    cache: PathBuf,
) -> PyResult<String> {
    py.allow_threads(|| {
        let renderer = PlantUmlRenderer::provision(
            &cache,
            &JreSource::default(),
            &JarSource::default(),
        )
        .map_err(errors::plantuml)?;
        let source =
            PlantUmlSource::try_new(source).map_err(errors::plantuml)?;
        renderer
            .render_svg(&source)
            .map(String::from)
            .map_err(errors::plantuml)
    })
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(neighborhood, module)?)?;
    module.add_function(wrap_pyfunction!(projection, module)?)?;
    module.add_function(wrap_pyfunction!(to_plantuml, module)?)?;
    module.add_function(wrap_pyfunction!(render_svg, module)?)?;
    module.add_function(wrap_pyfunction!(render_plantuml_svg, module)?)
}
