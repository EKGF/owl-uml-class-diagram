//! The UML notation drawn for schema-1 facts.
mod support;

use {
    owl_uml_class_diagram_svg::{RelationKind, Stereotype, Tag, Theme},
    support::Fixture,
};

fn vehicle() -> owl_uml_class_diagram_svg::Scene {
    Fixture::all()
        .into_iter()
        .find(|f| f.name == "vehicle")
        .unwrap()
        .scene
}

#[test]
fn datatype_properties_become_attributes_and_object_properties_associations() {
    let scene = vehicle();
    let rows: Vec<String> = scene
        .focus()
        .members()
        .iter()
        .map(|m| format!("{m:?}"))
        .collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    let description =
        scene.render(Theme::Fixed).unwrap().description().to_owned();
    assert!(
        description.contains(
            "Vehicle has vehicle identification number : xsd:string."
        )
    );
    assert!(description.contains(
        "Vehicle is associated with Person (people:Person) by has owner."
    ));
    assert!(
        description.contains(
            "Any resource is associated with Country by registered in."
        )
    );
    assert!(
        scene
            .boxes()
            .iter()
            .all(|b| b.stereotype() != Some(Stereotype::Datatype))
    );
}

#[test]
fn disjoint_siblings_tag_their_generalizations_and_equivalence_is_a_dashed_line()
 {
    let scene = vehicle();
    let disjoint = scene
        .relations()
        .iter()
        .filter(|r| r.kind() == RelationKind::Generalization)
        .filter(|r| format!("{r:?}").contains("Disjoint"))
        .count();
    assert_eq!(disjoint, 2);
    assert!(
        scene
            .relations()
            .iter()
            .any(|r| r.kind() == RelationKind::Constraint)
    );
    let _ = Tag::Disjoint;
}

#[test]
fn unsafe_links_are_refused() {
    assert!(
        owl_uml_class_diagram_svg::Link::try_new("javascript:alert(1)")
            .is_err()
    );
}
