# Gallery parity fixtures

Each directory holds `input.nt` (all source triples as N-Triples),
`prefixes.json` and one `<class>.json` per class: the `diagram`, PlantUML
`source` and `description` that GraphArch
([EKGF/grapharch](https://github.com/EKGF/grapharch) commit
`99c8f1b6062a41865b478e30e0a3223743ba6b56`) produced for those triples with
its OWL class diagram documentor. Node links were renamed from
`./grapharch-node/` to `./owl-uml-node/`. `tests/gallery_parity.rs` asserts
that this crate produces the same output.

| Directory | Source | License | `input.nt` SHA-256 |
| --- | --- | --- | --- |
| `dprod` | GraphArch `examples/dprod/content/{ontology,shapes}.ttl`, copied from EKGF/dprod `89de8ff5c95149d79120f4062fcf5d1e0a82e641` | CC BY 4.0 | `4bd35a5efe397d43fe8574a9bd7eac177597e04e1fbf2d64235b79521d9eda81` |
| `ekgf` | GraphArch `examples/ekg-ontologies/sources/*.ttl` | CC0 1.0 | `726ad496310e22c369746d5571a605028206f45f043fa2baee376809c3045107` |
| `fibo-be` | edmcouncil/fibo `BE/**/*.rdf` at `33a92cd34285d532c158da97bb42add089f135d3` | MIT | `40bd54638cadd5d952833aaf05fa07951c9f4d00d50cda79a685c02937a504f9` |

Classes: all four DPROD classes, and the first twelve classes in IRI order
that GraphArch documents for ekgf and fibo-be.
