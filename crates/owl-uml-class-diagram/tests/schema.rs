//! The versioned JSON schema round-trips and rejects invalid documents.
use owl_uml_class_diagram::{ClassNeighborhood, Error};

const PERSON: &str = include_str!("fixtures/person.json");

#[test]
fn golden_fixture_round_trips() {
    let parsed = ClassNeighborhood::parse(PERSON).unwrap();
    assert_eq!(parsed.edges.len(), 1);
    assert!(parsed.edges[0].to.imported);
    assert_eq!(parsed.to_json().unwrap().trim(), PERSON.trim());
}

#[test]
fn another_schema_version_is_rejected() {
    let source = PERSON.replacen("\"schema\": 1", "\"schema\": 2", 1);
    assert!(matches!(
        ClassNeighborhood::parse(&source),
        Err(Error::SchemaVersion { found: 2, .. })
    ));
}

#[test]
fn conflicting_node_identities_are_rejected() {
    let source = PERSON
        .replacen("\"label\": \"Agent\"", "\"label\": \"Person\"", 1)
        .replacen(
            "https://example.org/Agent",
            "https://example.org/Person",
            1,
        );
    assert!(matches!(
        ClassNeighborhood::parse(&source),
        Err(Error::ConflictingNode(_))
    ));
}

#[test]
fn unknown_fields_are_rejected() {
    let source = PERSON.replacen("\"limited\"", "\"extra\": 1, \"limited\"", 1);
    assert!(matches!(
        ClassNeighborhood::parse(&source),
        Err(Error::Json(_))
    ));
}
