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

## Documentation

- [Rust guide](docs/rust.md)
- [Python guide](docs/python.md)
- [Example gallery](docs/gallery/README.md)
- [JSON document schemas](docs/schema.md)

## License

MIT. Extracted from [EKGF/grapharch](https://github.com/EKGF/grapharch).
