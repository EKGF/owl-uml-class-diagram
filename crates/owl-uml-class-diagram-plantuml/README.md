# owl-uml-class-diagram-plantuml

Render any PlantUML source to SVG with a local Java runtime and the pinned,
checksum-verified PlantUML MIT jar. Nothing in the class-diagram path needs
it: use it for authored `.puml` files or to export
`ClassNeighborhood::to_plantuml()` output.

- **Java**: `OWL_UML_JAVA_HOME`, then `JAVA_HOME`, then `java` on `PATH`;
  otherwise a Temurin 21 JRE from the Adoptium API or an explicit archive
  (mirror) with its SHA-256.
- **Jar**: PlantUML `1.2026.9` (MIT build) from its GitHub release or a
  mirror, always verified against the pinned SHA-256.
- **Fontless hosts**: on Linux without fontconfig fonts, Java gets a
  `fontconfig.properties` mapping onto the bundled Liberation fonts.
- **Sandboxing**: a cleared environment, `PLANTUML_SECURITY_PROFILE=SANDBOX`,
  a 256 MiB heap, a time budget (30 s by default) and output budgets.
- **Links**: `Svg::resolve_links` replaces `./owl-uml-node/n<i>` placeholders.

```rust,no_run
use owl_uml_class_diagram_plantuml::{
    JarSource, JreSource, PlantUmlRenderer, PlantUmlSource,
};

let cache = std::path::Path::new("target/plantuml-cache");
let renderer =
    PlantUmlRenderer::provision(cache, &JreSource::default(), &JarSource::default())?;
let source = PlantUmlSource::try_new("@startuml\nclass A\n@enduml\n")?;
let svg = renderer.render_svg(&source)?;
assert!(svg.as_str().contains("<svg"));
# Ok::<(), owl_uml_class_diagram_plantuml::Error>(())
```

The bundled Liberation fonts are licensed under the SIL Open Font License 1.1
(`fonts/LICENSE-Liberation.txt`).
