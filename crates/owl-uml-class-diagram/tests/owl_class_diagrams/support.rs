//! Shared fixture for one documented class diagram.
use {
    anyhow::Result,
    owl_uml_class_diagram::{ClassNeighborhood, Options, Triples},
    oxrdf::NamedNode,
};
/// A documentation body for `https://example.org/{focus}` holding its
/// class diagram block, compacting IRIs with the given namespace prefixes.
pub(super) async fn diagram_with_prefixes(
    source: &str,
    prefixes: &[(&str, &str)],
    focus: &str,
) -> Result<String> {
    let text = format!(
        r#"
@prefix ex: <https://example.org/> .
@prefix owl: <http://www.w3.org/2002/07/owl#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
{source}
"#
    );
    let triples = Triples::from_turtle(&text).await?;
    let focus = NamedNode::new(format!("https://example.org/{focus}"))?;
    if !triples.declares_class(&focus) {
        return Ok(String::new());
    }
    let options = prefixes.iter().fold(
        Options::default(),
        |options, (namespace, prefix)| options.with_prefix(*prefix, *namespace),
    );
    let neighborhood =
        ClassNeighborhood::from_triples(triples, &focus, &options)?;
    let plantuml = neighborhood.to_plantuml();
    let document: serde_json::Value =
        serde_json::from_str(&neighborhood.to_json()?)?;
    let drawing = serde_json::to_string(&Retained {
        diagram:     &document["diagram"],
        source:      &plantuml.source,
        description: &plantuml.description,
        engine:      "",
        svg:         "",
    })?;
    Ok(format!("```class-diagram\n{drawing}\n```\n"))
}

#[derive(serde::Serialize)]
struct Retained<'a> {
    diagram:     &'a serde_json::Value,
    source:      &'a str,
    description: &'a str,
    engine:      &'a str,
    svg:         &'a str,
}

/// One retained projection: its PlantUML source, accessible description and
/// semantic input.
#[derive(serde::Deserialize)]
pub(super) struct Drawing {
    pub source:      String,
    pub description: String,
    pub diagram:     serde_json::Value,
}
impl Drawing {
    pub fn parse(body: &str) -> Result<Self> {
        Ok(serde_json::from_str(
            body.split("```class-diagram\n")
                .nth(1)
                .expect("a class diagram")
                .split("\n```")
                .next()
                .expect("a closed class diagram block"),
        )?)
    }

    /// Lines of the PlantUML source containing every given fragment.
    pub fn lines(&self, fragments: &[&str]) -> Vec<&str> {
        self.source
            .lines()
            .filter(|line| fragments.iter().all(|f| line.contains(f)))
            .collect()
    }

    /// The source states no raw OWL, RDF or RDFS construct.
    pub fn assert_uml_only(&self) {
        for raw in [
            "owl:",
            "rdfs:",
            "rdf:",
            "Anonymous OWL",
            "OWL expression",
            "OWL restriction",
            "Literal value",
            "<<Resource>>",
        ] {
            assert!(
                !self.source.contains(raw),
                "{raw} in {}",
                self.source
            );
        }
    }
}
