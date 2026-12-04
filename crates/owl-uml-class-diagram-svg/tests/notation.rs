//! The scene follows the core crate's UML projection.
mod support;

use {
    owl_uml_class_diagram_svg::{Link, RelationKind, Stereotype, Theme},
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
fn members_and_lines_come_from_the_projection() {
    let scene = vehicle();
    let rows: Vec<String> = scene
        .focus()
        .members()
        .iter()
        .map(|m| format!("{m:?}"))
        .collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(
        scene
            .boxes()
            .iter()
            .any(|b| b.stereotype() == Some(Stereotype::Any))
    );
    assert!(
        scene
            .boxes()
            .iter()
            .all(|b| b.stereotype() != Some(Stereotype::Datatype))
    );
    let kinds = |kind: RelationKind| {
        scene
            .relations()
            .iter()
            .filter(|r| r.kind() == kind)
            .count()
    };
    assert_eq!(kinds(RelationKind::Generalization), 3);
    assert_eq!(kinds(RelationKind::Constraint), 1);
    assert_eq!(kinds(RelationKind::Dependency), 1);
}

#[test]
fn the_description_is_the_projection_description() {
    let text = owl_uml_class_diagram::ClassNeighborhood::parse(
        &std::fs::read_to_string(Fixture::dir().join("fixtures/vehicle.json"))
            .unwrap(),
    )
    .unwrap()
    .projection()
    .describe();
    assert_eq!(
        vehicle().render(Theme::Fixed).unwrap().description(),
        text
    );
}

#[test]
fn unsafe_links_are_refused() {
    assert!(Link::try_new("javascript:alert(1)").is_err());
}

#[test]
fn a_class_associated_with_itself_is_drawn_as_a_self_loop() {
    let scene = Fixture::all()
        .into_iter()
        .find(|f| f.name == "knows")
        .unwrap()
        .scene;
    let focus = scene.focus().id().clone();
    let loops: Vec<_> = scene
        .relations()
        .iter()
        .filter(|r| r.source() == &focus && r.target() == &focus)
        .collect();
    assert_eq!(loops.len(), 2, "knows and mentors loop on Person");
    let rendering = scene.render(Theme::Fixed).unwrap();
    let focus_box = rendering.layout().boxes()[0];
    for (relation, points) in rendering.layout().routes() {
        let r = &scene.relations()[relation];
        if r.source() == &focus && r.target() == &focus {
            assert!(
                points.len() >= 4,
                "a loop has at least three segments"
            );
            assert!(
                points.iter().any(|p| p.x > focus_box.right()),
                "loop on the right"
            );
        }
    }
    assert!(
        rendering.svg().contains(">knows<") &&
            rendering.svg().contains(">mentors<")
    );
}
