//! Layout invariants that hold for every fixture.
mod support;

use {
    owl_uml_class_diagram_svg::{Rect, Theme},
    support::Fixture,
};

#[test]
fn boxes_never_overlap() {
    for fixture in Fixture::all() {
        let layout =
            fixture.scene.render(Theme::Fixed).unwrap().layout().clone();
        let boxes = layout.boxes();
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                assert!(
                    !a.overlaps(b),
                    "{}: {a:?} overlaps {b:?}",
                    fixture.name
                );
            }
        }
    }
}

#[test]
fn everything_lies_inside_the_view_box() {
    for fixture in Fixture::all() {
        let rendering = fixture.scene.render(Theme::Fixed).unwrap();
        let layout = rendering.layout();
        let view = layout.view_box();
        for rect in layout.boxes().iter().copied().chain(layout.label_bounds())
        {
            assert!(
                view.contains(&rect),
                "{}: {rect:?} outside {view:?}",
                fixture.name
            );
        }
        for (a, b) in layout.segments() {
            let segment = Rect::new(a.x.min(b.x), a.y.min(b.y), 0.0, 0.0);
            assert!(
                view.contains(&segment),
                "{}: {a:?} outside",
                fixture.name
            );
        }
        let header = format!("viewBox=\"0 0 {} {}\"", view.width, view.height);
        assert!(
            rendering.svg().contains(&header),
            "{}",
            fixture.name
        );
    }
}

#[test]
fn lines_never_pass_through_a_box_other_than_their_ends() {
    for fixture in Fixture::all() {
        let scene = &fixture.scene;
        let layout =
            fixture.scene.render(Theme::Fixed).unwrap().layout().clone();
        for (relation, points) in layout.routes() {
            let relation = &scene.relations()[relation];
            let ends: Vec<usize> = scene
                .boxes()
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    b.id() == relation.source() || b.id() == relation.target()
                })
                .map(|(i, _)| i)
                .collect();
            for (index, rect) in layout.boxes().iter().enumerate() {
                if ends.contains(&index) {
                    continue;
                }
                for pair in points.windows(2) {
                    assert!(
                        !rect.crossed_by(pair[0], pair[1]),
                        "{}: a line of {:?} crosses box {index}",
                        fixture.name,
                        relation.source()
                    );
                }
            }
        }
    }
}

#[test]
fn labels_never_overlap_boxes() {
    for fixture in Fixture::all() {
        let layout =
            fixture.scene.render(Theme::Fixed).unwrap().layout().clone();
        for label in layout.label_bounds() {
            for rect in layout.boxes() {
                assert!(
                    !label.overlaps(rect),
                    "{}: label {label:?} over {rect:?}",
                    fixture.name
                );
            }
        }
    }
}

#[test]
fn output_is_deterministic() {
    for fixture in Fixture::all() {
        for theme in [Theme::Adaptive, Theme::Fixed] {
            let first = fixture.scene.render(theme).unwrap();
            let second = fixture.scene.clone().render(theme).unwrap();
            assert_eq!(first.svg(), second.svg(), "{}", fixture.name);
        }
    }
}

#[test]
fn documents_are_accessible_and_self_contained() {
    for fixture in Fixture::all() {
        let rendering = fixture.scene.render(Theme::Fixed).unwrap();
        let svg = rendering.svg();
        assert!(svg.contains("<title id=\""), "{}", fixture.name);
        assert!(svg.contains("<desc id=\""), "{}", fixture.name);
        assert!(!svg.contains("<style"), "fixed theme has no CSS");
        assert!(!svg.contains("<image") && !svg.contains("@import"));
        assert!(svg.len() < 512 * 1024);
        let adaptive = fixture.scene.render(Theme::Adaptive).unwrap();
        assert!(adaptive.svg().contains("prefers-color-scheme:dark"));
    }
}

#[test]
fn linked_regions_retain_measured_bounds_for_document_consumers() {
    let mut links = 0;
    for fixture in Fixture::all() {
        let drawing = fixture.scene.render(Theme::Fixed).unwrap();
        for anchor in drawing.svg().split("<a ").skip(1) {
            links += 1;
            let header = anchor.split('>').next().unwrap();
            let value = header
                .split("data-ouc-hitbox=\"")
                .nth(1)
                .expect(
                    "every linked box, member and label retains its measured \
                     hit region",
                )
                .split('"')
                .next()
                .unwrap();
            let values: Vec<f64> = value
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            assert_eq!(values.len(), 4);
            assert!(values.iter().all(|n| n.is_finite()));
            assert!(values[2] > 0.0 && values[3] > 0.0);
            assert!(
                drawing
                    .layout()
                    .view_box()
                    .inflated(0.1)
                    .contains(&Rect::new(
                        values[0], values[1], values[2], values[3]
                    ))
            );
        }
    }
    assert!(
        links > 5,
        "exercise class, member and association links"
    );
}

#[test]
fn generalizations_take_placement_precedence_over_associations() {
    use {
        owl_uml_class_diagram::{ClassNeighborhood, Options, Triples},
        owl_uml_class_diagram_svg::Scene,
        oxrdf::NamedNode,
    };
    for reverse in [
        "",
        "ex:context a owl:ObjectProperty; rdfs:domain ex:Entity; rdfs:range \
         ex:Core.",
    ] {
        let source = format!(
            r#"
@prefix ex:<https://example.org/>.
@prefix owl:<http://www.w3.org/2002/07/owl#>.
@prefix rdfs:<http://www.w3.org/2000/01/rdf-schema#>.
ex:Core a owl:Class; rdfs:subClassOf ex:Entity.
ex:state a owl:ObjectProperty; rdfs:domain ex:Core; rdfs:range ex:Entity.
{reverse}
"#
        );
        let neighborhood = ClassNeighborhood::from_triples(
            futures::executor::block_on(Triples::from_turtle(&source)).unwrap(),
            &NamedNode::new("https://example.org/Core").unwrap(),
            &Options::default(),
        )
        .unwrap();
        let scene = Scene::from_neighborhood(&neighborhood).unwrap();
        let drawing = scene.render(Theme::Fixed).unwrap();
        let index = scene
            .boxes()
            .iter()
            .position(|node| node.id().as_str() == "https://example.org/Entity")
            .unwrap();
        let parent = drawing.layout().boxes()[index];
        let child = drawing.layout().boxes()[0];
        assert!(
            parent.bottom() < child.y,
            "parent {parent:?} must be above child {child:?}"
        );
    }
}
