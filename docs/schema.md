# Class neighbourhood JSON schema

Current version: **3** (`owl_uml_class_diagram::SCHEMA_VERSION`). The Rust
types in `owl_uml_class_diagram::schema` are the normative definition; this page
summarises them. Unknown fields are rejected.

Two documents share the version:

- the **neighbourhood**, `{ "schema": 3, "diagram": { ... } }`: the bounded facts read
  from RDF (`ClassNeighborhood::to_json`);
- the **UML projection**, `{ "schema": 3, "nodes": [...], ... }`: the UML reading of
  those facts with notation decided (`ClassNeighborhood::projection`). Renderers
  draw from the projection; `to_plantuml` is a thin writer over it.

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

## UML projection

| Field | Type | Meaning |
| --- | --- | --- |
| `schema` | 3 | |
| `nodes` | Node[] | Every node in identity order; everything else refers to nodes by position (`NodeIndex`). |
| `focus` | index | The documented class. |
| `hierarchy` | bool | Generalizations are drawn: rank top to bottom. |
| `boxes` | UmlBox[] | `{"class": ClassBox}` or `{"element": index}` (a non-class such as a property). |
| `relations` | Relation[] | Lines, in drawing order. |
| `notes` | Note[] | `class`, `text`: constraint notes such as `{not D}` or OCL. |
| `description` | string[] | One sentence per drawn element; `describe()` prefixes `UML class diagram of <focus>.` |

**ClassBox**: `node`, optional `stereotype` (`enumeration`, `metaclass`,
`datatype`, `external`), `members`, `constraints`. A **Member** row has `name`
(property, path `p.q`, `inverse of p`, or an enumeration literal), `types`
(drawn joined by ` and `), `multiplicity` (`1`, `0..1`, `1..*`, `*`, ...),
`tags` (`qualified`, `all values`, `= v`, `redefines`, `xor`, `defining`) and
`link` (the property; absent for a literal). A **ClassConstraint** row is
`text` (`no p`, `no p in C`, drawn in braces) and `link`.

A **Relation** is one of:

- `any_domain`: `property`, `target`; a dotted line from an `«any»` box for a
  property with a range but no domain;
- `association`: `from`, `to`, `property` (the target role name),
  `source_multiplicity`, `target_multiplicity`, `tags`, `placement`;
- `bidirectional`: `from`, `to`, `property` (role at `to`), `inverse` (role
  at `from`), `target_multiplicity`, `tags`, `placement`;
- `generalization`: `child`, `parent`, `tags` (`disjoint`, `complete`),
  `inferred`, `placement`;
- `constraint`: `first`, `second`, `kind` (`disjoint` or `equivalent`),
  `placement`; a dashed line;
- `fact`: `from`, `to`, `label`, `placement`; any other asserted fact.

`placement` is `free`, `up` (the target above), `down` or `side`.

## History

- 3: the UML projection document.
- 2: shapes, axioms, context; document wrapped as `{schema, diagram}`.
- 1: focus, edges, limited.
