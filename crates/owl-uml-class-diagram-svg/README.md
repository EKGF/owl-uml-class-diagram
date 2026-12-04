# owl-uml-class-diagram-svg

Native SVG rendering of [`owl-uml-class-diagram`] class neighbourhoods: no
PlantUML, no Java, no Graphviz, no file system, no network and no threads.
The crate builds for `wasm32-unknown-unknown`.

```rust
use owl_uml_class_diagram::{ClassNeighborhood, Node, NodeKind};
use owl_uml_class_diagram_svg::{Theme, render};

let focus = Node {
    id: "https://example.org/Person".into(),
    label: "Person".into(),
    kind: NodeKind::Class,
    link: Some("#Person".into()),
    imported: false,
    datatype: false,
    from: None,
};
let rendering = render(&ClassNeighborhood::new(focus), Theme::Adaptive).unwrap();
assert!(rendering.svg().starts_with("<svg"));
assert!(rendering.description().starts_with("UML class diagram of Person."));
```

## Layout

A deterministic band layout for small diagrams: the focus class in the
centre, superclasses above and subclasses below joined by generalization
trees that share one hollow triangle, and other relations to the left and
right, with role names and multiplicities at the line ends. Lines are
orthogonal and never pass through a box; a relation that does not fit the
bands is routed around the outside of the drawing. Equal input gives
byte-identical output.

The notation comes from the core crate's UML projection
(`ClassNeighborhood::projection`): boxes, member rows, multiplicities, tags,
lines, notes and the description are exactly those GraphArch draws with
PlantUML; this crate only lays them out and draws them. A [`Scene`] can also
be built directly, or from any `UmlProjection` with
[`Scene::from_projection`].

## Text

Text is measured with the embedded advance widths of Liberation Sans 2.1.5
(SIL Open Font License 1.1, see `LICENSE-LIBERATION-FONTS`), which is
metric-compatible with Arial and Helvetica; the SVG names all three. No
glyph outlines are embedded.

## Theming

[`Theme::Adaptive`] colours the drawing with CSS custom properties
(`--ouc-text`, `--ouc-muted`, `--ouc-line`, `--ouc-box`, `--ouc-box-stroke`,
`--ouc-focus`, `--ouc-focus-stroke`, `--ouc-note`, `--ouc-note-stroke`) on
`svg.ouc`, with dark values under `prefers-color-scheme: dark`.
[`Theme::Fixed`] writes fixed colours as presentation attributes and no CSS,
for PDF and Typst embedding.

## Accessibility

Each document has a `<title>` and a `<desc>` holding one plain sentence per
drawn element. Boxes, member rows and relation labels with a link are SVG
hyperlinks with their own titles. Only HTTP(S), fragment and relative links
are accepted.

[`owl-uml-class-diagram`]: https://crates.io/crates/owl-uml-class-diagram
