# owl-uml-class-diagram

[![CI](https://github.com/EKGF/owl-uml-class-diagram/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/EKGF/owl-uml-class-diagram/actions/workflows/ci.yml)
[![Documentation](https://github.com/EKGF/owl-uml-class-diagram/actions/workflows/grapharch.yml/badge.svg?branch=main)](https://ekgf.github.io/owl-uml-class-diagram/)
[![PyPI](https://img.shields.io/pypi/v/owl-uml-class-diagram)](https://pypi.org/project/owl-uml-class-diagram/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](https://github.com/EKGF/owl-uml-class-diagram/blob/main/LICENSE)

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

## Generate a diagram

Save this Turtle example as `example.ttl`. Both examples render the
neighbourhood of `https://example.org/Person` to `person.svg`.

```turtle
@prefix ex: <https://example.org/> .
@prefix owl: <http://www.w3.org/2002/07/owl#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .

ex:Person a owl:Class .
ex:Employee a owl:Class ; rdfs:subClassOf ex:Person .
```

### Rust

From your Cargo project, add the core crate, the native SVG renderer, and
`oxrdf` for constructing the class IRI. The Rust crates can be installed
directly from this repository. Pin both Git dependencies to the same revision.

```sh
cargo add --git https://github.com/EKGF/owl-uml-class-diagram.git \
  --rev d87810fa6453aeb03404729b64b598fb729ae6a8 \
  owl-uml-class-diagram owl-uml-class-diagram-svg
cargo add oxrdf@0.3
```

Put this in `src/main.rs`, keep `example.ttl` at the project root, and run
`cargo run`.

```rust
use owl_uml_class_diagram::{ClassNeighborhood, Options, Triples};
use owl_uml_class_diagram_svg::{Theme, render};
use oxrdf::NamedNode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let turtle = std::fs::read_to_string("example.ttl")?;
    let neighborhood = ClassNeighborhood::from_triples(
        Triples::from_turtle(&turtle)?,
        &NamedNode::new("https://example.org/Person")?,
        &Options::default().with_prefix("ex", "https://example.org/"),
    )?;

    std::fs::write("person.svg", render(&neighborhood, Theme::Adaptive)?.into_svg())?;
    Ok(())
}
```

Use `neighborhood.projection()` to inspect the typed UML model or
`neighborhood.to_plantuml().source` to get PlantUML text. Add the
`owl-uml-class-diagram-plantuml` crate from the same Git revision if you
need Java-backed PlantUML rendering.

### Python

Install the package in a Python 3.9 or newer environment. To declare it as
a project dependency, add `"owl-uml-class-diagram"` to
`[project].dependencies` in `pyproject.toml`.

```sh
python -m pip install owl-uml-class-diagram
```

Save this as `example.py` beside `example.ttl` and run `python example.py`.

```python
from pathlib import Path

import owl_uml_class_diagram as oucd

turtle = Path("example.ttl").read_text(encoding="utf-8")
document = oucd.neighborhood(
    turtle, "https://example.org/Person", prefixes={"ex": "https://example.org/"}
)
Path("person.svg").write_text(oucd.render_svg(document), encoding="utf-8")
```

`oucd.projection(document)` returns the structured UML model.
`oucd.to_plantuml(document)` returns PlantUML text. Native SVG and PlantUML
source generation work without Java. `oucd.render_plantuml_svg(source)`
renders PlantUML with a Java runtime.

## Example gallery

These previews were rasterized from native SVG output from the renderer’s [regression fixtures](https://github.com/EKGF/owl-uml-class-diagram/tree/main/crates/owl-uml-class-diagram-svg/tests).

### Person hierarchy

A generalization arrow points from Person to its superclass, Agent.

![UML generalization diagram showing Person as a subclass of Agent](docs/gallery/person.png)

### Person relationships

The Person neighbourhood includes associations to Organization and self-associations with qualified multiplicities.

![Person class diagram with works-for, knows, and mentors associations](docs/gallery/knows.png)

### Order relationships

An Order connects to customers, products, invoices, shipments, warehouses, and currencies.

![Order class diagram with its related classes and labelled associations](docs/gallery/order.png)

### Vehicle hierarchy and attributes

The Vehicle diagram shows Car and Truck, inherited context, and typed attributes such as the vehicle identification number.

![Vehicle class diagram with subclasses, external classes, and typed attributes](docs/gallery/vehicle.png)

## License

MIT. Extracted from [EKGF/grapharch](https://github.com/EKGF/grapharch).
