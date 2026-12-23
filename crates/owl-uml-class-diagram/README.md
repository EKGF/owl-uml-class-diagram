# owl-uml-class-diagram

UML class neighbourhood diagrams from OWL/RDF. Given triples and a focus
class, it computes the bounded neighbourhood a UML class diagram draws:
superclasses, subclasses, disjointness, properties whose domain or range is
the class, OWL restrictions and class expressions, SHACL shapes, and the
notation context of neighbouring classes. At most eighteen relationship facts
are drawn, in complete groups; `limited` records that more existed.

The result is typed Rust ([`schema`]) and versioned JSON
([`SCHEMA_VERSION`]). It also writes PlantUML source with a plain-language
description, without running PlantUML.

The crate has no file system or network access and builds for
`wasm32-unknown-unknown`.

```rust
use owl_uml_class_diagram::{ClassNeighborhood, Options, Triples};
use oxrdf::NamedNode;

let triples = futures::executor::block_on(Triples::from_turtle(r#"
    @prefix ex: <https://example.org/> .
    @prefix owl: <http://www.w3.org/2002/07/owl#> .
    @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
    ex:Person a owl:Class ; rdfs:subClassOf ex:Agent .
    ex:Agent a owl:Class .
"#)).unwrap();
let focus = NamedNode::new("https://example.org/Person").unwrap();
let options = Options::default().with_prefix("ex", "https://example.org/");
let neighborhood =
    ClassNeighborhood::from_triples(triples, &focus, &options).unwrap();
assert_eq!(neighborhood.diagram().edges[0].to.label, "ex:Agent");
let json = neighborhood.to_json().unwrap();
assert!(ClassNeighborhood::parse(&json).is_ok());
assert!(neighborhood.to_plantuml().source.starts_with("@startuml"));
```

## Inputs

[`Triples`] separates three roles:

- **asserted**: the ontology of the focus class;
- **inferred**: reasoner output, drawn and flagged `inferred` unless asserted;
- **context**: read only to type and label neighbours (for example imported
  vocabularies).

Blank nodes are supported; anonymous expressions get stable content-derived
identities.

## JSON schema

See [`schema`] and `docs/schema.md` in the repository.

Extracted from [EKGF/grapharch](https://github.com/EKGF/grapharch).
