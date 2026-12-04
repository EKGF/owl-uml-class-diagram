# owl-uml-class-diagram

Typed UML class neighbourhoods from OWL/RDF. A neighbourhood is the bounded
set of facts around one focus class (at most eighteen relationships), with
nodes, edges, labels and multiplicities, serialized as versioned JSON.

No rendering, no file system and no network: the crate builds for
`wasm32-unknown-unknown`.

```rust
use owl_uml_class_diagram::{ClassNeighborhood, Node, NodeKind};

let focus = Node {
    id: "https://example.org/Person".into(),
    label: "Person".into(),
    kind: NodeKind::Class,
    link: None,
    imported: false,
    datatype: false,
    from: None,
};
let json = ClassNeighborhood::new(focus).to_json().unwrap();
assert_eq!(ClassNeighborhood::parse(&json).unwrap().edges.len(), 0);
```

Extracted from [EKGF/grapharch](https://github.com/EKGF/grapharch).
