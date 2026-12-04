# owl-uml-class-diagram (Python)

UML class neighbourhood diagrams from OWL/RDF, built on the Rust crates of
[EKGF/owl-uml-class-diagram](https://github.com/EKGF/owl-uml-class-diagram).

```python
import owl_uml_class_diagram as oucd

document = oucd.neighborhood(turtle_text, "https://example.org/Person",
                             prefixes={"ex": "https://example.org/"})
uml = oucd.projection(document)   # boxes, members, associations, notes
svg = oucd.render_svg(document)   # native SVG, no Java
puml = oucd.to_plantuml(document) # PlantUML source
```

`triples` may be Turtle or N-Triples text, or `(subject, predicate, object)`
tuples of bare IRIs or N-Triples terms. `render_plantuml_svg(source)` renders
any PlantUML source and needs Java (`OWL_UML_JAVA_HOME`, `JAVA_HOME`, `java`
on PATH, or a downloaded Temurin runtime); it raises `JavaUnavailableError`
when none can be used. See `docs/schema.md` for the JSON documents.
