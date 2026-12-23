# Use from Rust

From your Cargo project, add the core crate, the native SVG renderer, and
`oxrdf` for constructing the class IRI. The Rust crates can be installed
directly from this repository. Pin both Git dependencies to the same revision.

```sh
cargo add --git https://github.com/EKGF/owl-uml-class-diagram.git \
  --rev 2d1ffd165b6fb02c52d74c1994315c190362c10b \
  owl-uml-class-diagram owl-uml-class-diagram-svg
cargo add oxrdf@0.3 futures@0.3
```

Put this in `src/main.rs`, keep [`example.ttl`](example-input.md) at the project root, and run
`cargo run`.

```rust
use owl_uml_class_diagram::{ClassNeighborhood, Options, Triples};
use owl_uml_class_diagram_svg::{Theme, render};
use oxrdf::NamedNode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let turtle = std::fs::read_to_string("example.ttl")?;
    let neighborhood = ClassNeighborhood::from_triples(
        futures::executor::block_on(Triples::from_turtle(&turtle))?,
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
