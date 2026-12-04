# Class neighbourhood JSON schema

Current version: **2** (`owl_uml_class_diagram::SCHEMA_VERSION`). The Rust
types in `owl_uml_class_diagram::schema` are the normative definition; this page
summarises them. Unknown fields are rejected.

```json
{ "schema": 2, "diagram": { ... } }
```

## `diagram`

| Field | Type | Meaning |
| --- | --- | --- |
| `focus` | Node | The focus class. |
| `edges` | Edge[] | At most 18 facts, in at most 5 complete relationship groups. |
| `shapes` | Shape[] | SHACL node shapes targeting drawn classes (omitted when empty). |
| `axioms` | ClassAxiom[] | At most 8 axioms relating the focus to anonymous OWL expressions. |
| `limited` | bool | Facts beyond the budget existed and were omitted. |
| `context` | Context | Notation context of neighbours (omitted when empty). |

**Node**: `id` (IRI, `expression-<sha256>` for an anonymous expression, or a
typed literal), `label`, `kind`, `link` (nullable), and optional `imported`,
`datatype`, `from` (vocabulary shown under a label another box shares).

`kind` is one of `Class`, `Resource`, `RDF property`, `Object property`,
`Datatype property`, `Annotation property`, `OWL restriction`,
`OWL expression`, `OWL union`, `Literal value`.

**Edge**: `from`, `relation` (compact predicate), `predicate` (IRI), `to`,
optional `inferred` (derived, not asserted).

**Shape**: `class`, `source`, `fields`, `omitted`. **Field**: `property`,
`property_shape`, `range`, `object`, `minimum`, `maximum`, `facts`.

**ClassAxiom**: `class`, `relation` (`subclass`, `equivalent`, `disjoint`,
`superclass`), `id`, `expression`. A ClassExpression is one of `named`,
`restriction` (`property` + `quantifier`), `union`, `intersection`,
`complement`, `one_of`. A quantifier is `some`, `all`, `value`, `myself`, or
`count` (`bound`: `minimum` | `exact` | `maximum`, `count`, optional `filler`).

**Context**: `axioms` (restrictions of visible neighbours), `properties`
(PropertyUse: `class`, `property`, `ranges`, `inherited`), `inverses`
(`property`, `inverse`).

UML members and multiplicities are derived from these facts when drawing
(see `ClassNeighborhood::to_plantuml`).

## History

- 2: shapes, axioms, context; document wrapped as `{schema, diagram}`.
- 1: focus, edges, limited.
