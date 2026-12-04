# owl-uml-class-diagram

UML class neighbourhood diagrams from OWL/RDF: the bounded neighbourhood of
one OWL class (superclasses, subclasses, properties, restrictions, SHACL
shapes), its UML projection (boxes, members with multiplicities, associations,
generalization sets, notes), and drawings of it.

| Package | What it does |
| --- | --- |
| [`owl-uml-class-diagram`](crates/owl-uml-class-diagram) | Triples to typed neighbourhood and UML projection; PlantUML source. No I/O; builds for WebAssembly. |
| [`owl-uml-class-diagram-svg`](crates/owl-uml-class-diagram-svg) | Native, accessible SVG in pure Rust. No Java. |
| [`owl-uml-class-diagram-plantuml`](crates/owl-uml-class-diagram-plantuml) | Optional: any PlantUML source to SVG with a detected or provisioned Java runtime. |
| [`owl-uml-class-diagram`](crates/owl-uml-class-diagram-python) on PyPI | Python bindings (abi3 wheel). |

The JSON documents are described in [docs/schema.md](docs/schema.md).

## Rust

```rust,ignore
use owl_uml_class_diagram::{ClassNeighborhood, Options, Triples};
use oxrdf::NamedNode;

let neighborhood = ClassNeighborhood::from_triples(
    Triples::from_turtle(turtle)?,
    &NamedNode::new("https://example.org/Person")?,
    &Options::default().with_prefix("ex", "https://example.org/"),
)?;
let uml = neighborhood.projection();
let svg = owl_uml_class_diagram_svg::render(
    &neighborhood,
    owl_uml_class_diagram_svg::Theme::Adaptive,
)?;
let plantuml = neighborhood.to_plantuml().source;
```

## Python

```python
import owl_uml_class_diagram as oucd

document = oucd.neighborhood(turtle, "https://example.org/Person",
                             prefixes={"ex": "https://example.org/"})
uml = oucd.projection(document)
svg = oucd.render_svg(document)          # native, no Java
source = oucd.to_plantuml(document)
svg = oucd.render_plantuml_svg(source)   # needs Java
```

## License

MIT. Extracted from [EKGF/grapharch](https://github.com/EKGF/grapharch).
