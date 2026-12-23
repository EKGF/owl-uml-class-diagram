//! Neighbourhood fixtures and the scenes drawn from them.
use {
    owl_uml_class_diagram::{ClassNeighborhood, Options, Triples},
    owl_uml_class_diagram_svg::Scene,
    oxrdf::NamedNode,
    std::path::PathBuf,
};

/// A named scene under test.
pub struct Fixture {
    pub name:  &'static str,
    pub scene: Scene,
}
impl Fixture {
    /// Every fixture: the schema-1 documents and the built rich scene.
    pub fn all() -> Vec<Fixture> {
        let mut fixtures: Vec<Fixture> = ["person", "vehicle", "order"]
            .into_iter()
            .map(|name| Fixture { name, scene: Self::neighborhood(name) })
            .collect();
        fixtures.push(Fixture { name: "rich", scene: super::rich_scene() });
        fixtures.push(Fixture { name: "knows", scene: Self::turtle("knows") });
        fixtures
    }

    fn neighborhood(name: &str) -> Scene {
        let path = Self::dir().join("fixtures").join(format!("{name}.json"));
        let text = std::fs::read_to_string(&path).expect("fixture is readable");
        let neighborhood =
            ClassNeighborhood::parse(&text).expect("fixture is valid");
        Scene::from_neighborhood(&neighborhood).expect("fixture is drawable")
    }

    /// The scene of `ex:Person` read from `fixtures/<name>.ttl`.
    fn turtle(name: &str) -> Scene {
        let path = Self::dir().join("fixtures").join(format!("{name}.ttl"));
        let text = std::fs::read_to_string(&path).expect("fixture is readable");
        let neighborhood = ClassNeighborhood::from_triples(
            futures::executor::block_on(Triples::from_turtle(&text))
                .expect("fixture is Turtle"),
            &NamedNode::new("https://example.org/Person").expect("an IRI"),
            &Options::default().with_prefix("ex", "https://example.org/"),
        )
        .expect("fixture has a neighbourhood");
        Scene::from_neighborhood(&neighborhood).expect("fixture is drawable")
    }

    pub fn dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests")
    }
}
