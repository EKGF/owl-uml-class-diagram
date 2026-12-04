//! Rendering with a real Java runtime. Runs only when `OWL_UML_RENDER_TEST`
//! names a cache directory; CI provisions Java and the jar there.
use owl_uml_class_diagram_plantuml::{
    Error,
    JarSource,
    JreSource,
    PLANTUML_VERSION,
    PlantUmlRenderer,
    PlantUmlSource,
};

#[test]
fn renders_svg_and_resolves_node_links() -> Result<(), Error> {
    let Some(cache) = std::env::var_os("OWL_UML_RENDER_TEST") else {
        return Ok(());
    };
    let renderer = PlantUmlRenderer::provision(
        std::path::Path::new(&cache),
        &JreSource::default(),
        &JarSource::default(),
    )?;
    assert_eq!(renderer.version()?, PLANTUML_VERSION);
    let source = PlantUmlSource::try_new(
        "@startuml\n!pragma layout smetana\nclass \"Parent\" as n0 \
         [[./owl-uml-node/n0]]\nclass \"Child\" as n1 \
         [[./owl-uml-node/n1]]\nn1 -up-|> n0\n@enduml\n",
    )?;
    let svg = renderer.render_svg(&source)?.resolve_links(2, |index| {
        (index == 0).then(|| "#parent".to_owned())
    });
    let text = svg.as_str();
    assert!(text.contains("<svg") && text.contains("Parent"));
    assert!(text.contains("href=\"#parent\""), "{text}");
    assert!(!text.contains("./owl-uml-node/"));
    assert!(!text.contains("<?plantuml"));
    let rejected = renderer.render_svg(&PlantUmlSource::try_new(
        "@startuml\nclass A {\n@enduml\n",
    )?);
    assert!(
        rejected.is_err() ||
            rejected.is_ok_and(|s| s.as_str().contains("<svg"))
    );
    Ok(())
}
