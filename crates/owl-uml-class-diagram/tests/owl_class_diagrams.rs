//! Class neighbourhoods ported from GraphArch's OWL class diagram tests.
use anyhow::Result;

async fn diagram(source: &str) -> Result<String> {
    diagram_with_prefix(source, "ex").await
}

async fn diagram_with_prefix(source: &str, prefix: &str) -> Result<String> {
    diagram_with_focus(source, prefix, "Core").await
}

async fn diagram_with_focus(
    source: &str,
    prefix: &str,
    focus: &str,
) -> Result<String> {
    support::diagram_with_prefixes(
        source,
        &[("https://example.org/", prefix)],
        focus,
    )
    .await
}

#[tokio::test]
async fn owl_classes_have_generated_assertion_neighborhoods() -> Result<()> {
    let body = diagram(r#"
ex:Core a owl:Class ; rdfs:label "Core" ; rdfs:subClassOf ex:Parent .
ex:Child a owl:Class ; rdfs:subClassOf ex:Core .
ex:connects a owl:ObjectProperty ; rdfs:domain ex:Core, ex:Other ; rdfs:range ex:Target .
ex:required a <http://www.w3.org/ns/shacl#PropertyShape> ; <http://www.w3.org/ns/shacl#targetClass> ex:Core .
"#).await?;
    assert!(body.contains("```class-diagram"), "{body}");
    for expected in [
        "ex:Parent",
        "ex:Child",
        "ex:connects",
        "ex:Other",
        "ex:Target",
    ] {
        assert!(body.contains(expected), "missing {expected}");
    }
    assert!(!body.contains("Multiple domains and ranges apply together"));
    assert!(!body.contains("OWL neighborhood diagrams"));
    assert!(!body.contains("ex:required"));
    Ok(())
}

#[tokio::test]
async fn isolated_class_still_has_a_diagram_but_properties_do_not() -> Result<()>
{
    let body = diagram("ex:Core a owl:Class .").await?;
    assert!(body.contains("```class-diagram"));
    assert!(!body.contains("No direct class, domain or range relationships"));
    assert!(
        !diagram("ex:Core a owl:ObjectProperty .")
            .await?
            .contains("```class-diagram")
    );
    Ok(())
}

#[tokio::test]
async fn restrictions_cycles_and_large_neighborhoods_are_explicit() -> Result<()>
{
    let body = diagram(r#"
ex:Core a owl:Class ; rdfs:subClassOf ex:Other, [ a owl:Restriction ; owl:onProperty ex:p ; owl:someValuesFrom ex:Target ] .
ex:Other a owl:Class ; rdfs:subClassOf ex:Core .
"#).await?;
    assert!(body.contains("{qualified}"), "{body}");
    assert!(!body.contains("Anonymous OWL"), "{body}");
    let source = "ex:Core a owl:Class .\n".to_owned() +
        &(0..30)
            .map(|i| {
                format!("ex:C{i} a owl:Class ; rdfs:subClassOf ex:Core .\n")
            })
            .collect::<String>();
    let body = diagram(&source).await?;
    assert_eq!(body.matches("```class-diagram").count(), 1);
    assert!(!body.contains("Diagram limit"));
    assert!(body.contains("\"limited\":true"));
    #[derive(serde::Deserialize)]
    struct Retained {
        diagram: Neighborhood,
    }
    #[derive(serde::Deserialize)]
    struct Neighborhood {
        edges: Vec<serde::de::IgnoredAny>,
    }
    let json = body
        .split("```class-diagram\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let retained: Retained = serde_json::from_str(json)?;
    assert_eq!(
        retained.diagram.edges.len(),
        5,
        "a high-degree class must stay a small navigable neighborhood"
    );
    Ok(())
}

#[tokio::test]
async fn list_expressions_and_cardinalities_use_uml_notation() -> Result<()> {
    // Check each semantic construct independently: the combined neighborhood
    // can exceed the layout budget with different platform font metrics.
    let union = diagram(
        r#"
ex:Core a owl:Class ; owl:equivalentClass [ owl:unionOf (ex:A ex:B) ] .
"#,
    )
    .await?;
    assert_eq!(
        union.matches(" : {complete}").count(),
        2,
        "{union}"
    );
    assert!(union.contains("ex:A"));
    assert!(union.contains("ex:B"));
    let restriction = diagram(r#"
ex:Core a owl:Class ; rdfs:subClassOf [ a owl:Restriction ; owl:onProperty ex:p ; owl:minCardinality 2 ] .
"#).await?;
    assert!(restriction.contains("[2..*]"), "{restriction}");
    assert!(!restriction.contains("Literal value"));
    assert!(!restriction.contains("Anonymous OWL"));
    assert!(!union.contains("urn:grapharch:skolem:"));
    assert!(!restriction.contains("urn:grapharch:skolem:"));
    Ok(())
}

#[tokio::test]
async fn different_anonymous_restrictions_are_separate_associations()
-> Result<()> {
    let body = diagram(r#"ex:Core a owl:Class ; rdfs:subClassOf [ a owl:Restriction ; owl:onProperty ex:p ; owl:someValuesFrom ex:A ], [ a owl:Restriction ; owl:onProperty ex:q ; owl:someValuesFrom ex:B ] ."#).await?;
    assert_eq!(
        body.matches("\\\\n{qualified}").count(),
        2,
        "{body}"
    );
    assert!(!body.contains("Anonymous OWL"));
    Ok(())
}

#[tokio::test]
async fn a_small_neighborhood_keeps_property_domain_and_range_in_one_diagram()
-> Result<()> {
    let body = diagram(r#"
ex:Core a owl:Class .
ex:StandardsRelease a owl:Class ; owl:disjointWith ex:Core .
ex:artifactChecksum a owl:DatatypeProperty ; rdfs:domain ex:Core ; rdfs:range <http://www.w3.org/2001/XMLSchema#string> .
ex:artifactMediaType a owl:DatatypeProperty ; rdfs:domain ex:Core ; rdfs:range <http://www.w3.org/2001/XMLSchema#string> .
ex:artifactUrl a owl:DatatypeProperty ; rdfs:domain ex:Core ; rdfs:range <http://www.w3.org/2001/XMLSchema#anyURI> .
ex:publicationArtifact a owl:ObjectProperty ; rdfs:range ex:Core .
"#).await?;
    assert_eq!(
        body.matches("```class-diagram").count(),
        1,
        "eight related assertions must not be split into detached panels"
    );
    Ok(())
}

#[tokio::test]
async fn oversized_property_groups_are_omitted_whole() -> Result<()> {
    let mut source = "ex:Core a owl:Class . ex:p a owl:ObjectProperty ; \
                      rdfs:domain ex:Core .\n"
        .to_owned();
    for i in 0..100 {
        source.push_str(&format!("ex:p rdfs:range ex:Target{i} .\n"));
    }
    let body = diagram(&source).await?;
    assert!(!body.contains("Diagram limit"));
    assert!(body.contains("\"limited\":true"));
    assert!(
        !body.contains("\"label\":\"ex:p\""),
        "a partial property group would misrepresent its domains/ranges"
    );
    Ok(())
}

#[tokio::test]
async fn generated_layout_and_engine_identity_are_retained_with_the_assertions()
-> Result<()> {
    let body =
        diagram("ex:Core a owl:Class ; rdfs:subClassOf ex:Parent .").await?;
    assert!(
        body.contains("!pragma layout smetana"),
        "generated PlantUML must be retained"
    );
    Ok(())
}

#[tokio::test]
async fn named_classes_use_uml_class_and_generalization_notation() -> Result<()>
{
    let body = diagram(
        "ex:Core a owl:Class ; rdfs:subClassOf ex:Parent . ex:Parent a \
         owl:Class . ex:p a owl:ObjectProperty ; rdfs:domain ex:Core ; \
         rdfs:range ex:Parent .",
    )
    .await?;
    #[derive(serde::Deserialize)]
    struct Retained {
        source: String,
    }
    let json = body
        .split("```class-diagram\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let retained: Retained = serde_json::from_str(json)?;
    assert!(
        retained.source.contains("class \"ex:"),
        "OWL classes need UML class declarations"
    );
    assert!(!retained.source.contains("owl:Class"));
    assert!(
        retained.source.contains("n0 -up-|> n1"),
        "generalization must point from child to parent"
    );
    assert!(
        retained
            .source
            .contains("n0 -up-> n1 [[./owl-uml-node/n2]]"),
        "single-domain properties use a linked association"
    );
    assert!(!retained.source.contains("*--"));
    Ok(())
}

#[path = "owl_class_diagrams/shorthand.rs"]
mod shorthand;

#[path = "owl_class_diagrams/constraints.rs"]
mod constraints;

#[path = "owl_class_diagrams/existentials.rs"]
mod existentials;

#[path = "owl_class_diagrams/range_only.rs"]
mod range_only;

#[path = "owl_class_diagrams/qualified_minimum.rs"]
mod qualified_minimum;

#[path = "owl_class_diagrams/qualified_exact.rs"]
mod qualified_exact;

#[path = "owl_class_diagrams/qualified_maximum.rs"]
mod qualified_maximum;

#[path = "owl_class_diagrams/qualified_data.rs"]
mod qualified_data;

#[path = "owl_class_diagrams/union_domains.rs"]
mod union_domains;

#[path = "owl_class_diagrams/property_edges.rs"]
mod property_edges;

#[path = "owl_class_diagrams/ontology_labels.rs"]
mod ontology_labels;

#[path = "owl_class_diagrams/uml_restrictions.rs"]
mod uml_restrictions;

#[path = "owl_class_diagrams/support.rs"]
mod support;

#[path = "owl_class_diagrams/uml_notation.rs"]
mod uml_notation;

#[path = "owl_class_diagrams/uml_expressions.rs"]
mod uml_expressions;
