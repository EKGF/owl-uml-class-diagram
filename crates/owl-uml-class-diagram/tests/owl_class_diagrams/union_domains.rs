use super::*;

#[tokio::test]
async fn explicit_union_domain_is_a_readable_association_source() -> Result<()>
{
    let body = diagram(r#"
ex:Core a owl:Class; rdfs:label "Profile".
ex:Collector a owl:Class; rdfs:label "Collector".
ex:Documentor a owl:Class; rdfs:label "Documentor".
ex:navigationProfile a owl:ObjectProperty; rdfs:label "navigation profile";
 rdfs:domain [ a owl:Class; owl:unionOf (ex:Collector ex:Documentor) ]; rdfs:range ex:Core.
"#).await?;
    let value: serde_json::Value = serde_json::from_str(
        body.split("```class-diagram\n")
            .nth(1)
            .unwrap()
            .split("\n```")
            .next()
            .unwrap(),
    )?;
    let source = value["source"].as_str().unwrap();
    assert_eq!(
        source.matches(": navigation profile\\n{xor}").count(),
        2,
        "{source}"
    );
    assert!(!source.contains(" or "), "{source}");
    for raw in [
        "Anonymous OWL",
        "rdfs:domain",
        "rdfs:range",
        "rdfs:Resource",
        "Object property",
    ] {
        assert!(!source.contains(raw), "{source}");
    }
    assert_eq!(
        value["diagram"]["edges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| {
                e["predicate"] == "http://www.w3.org/2002/07/owl#unionOf"
            })
            .count(),
        2
    );
    Ok(())
}

#[tokio::test]
async fn union_domain_with_an_additional_class_constraint_stays_explicit()
-> Result<()> {
    let body = diagram(r#"
ex:Core a owl:Class.
ex:Collector a owl:Class; rdfs:label "Collector".
ex:Documentor a owl:Class; rdfs:label "Documentor".
ex:navigationProfile a owl:ObjectProperty; rdfs:label "navigation profile";
 rdfs:domain [ a owl:Class; owl:unionOf (ex:Collector ex:Documentor); rdfs:subClassOf ex:Restricted ]; rdfs:range ex:Core.
"#).await?;
    let value: serde_json::Value = serde_json::from_str(
        body.split("```class-diagram\n")
            .nth(1)
            .unwrap()
            .split("\n```")
            .next()
            .unwrap(),
    )?;
    let source = value["source"].as_str().unwrap();
    assert!(source.contains("Anonymous OWL"), "{source}");
    assert!(
        !source.contains("Collector or Documentor"),
        "{source}"
    );
    assert!(!source.contains("rdfs:Resource"), "{source}");
    Ok(())
}

#[tokio::test]
async fn incomplete_or_non_named_union_domains_stay_explicit() -> Result<()> {
    for expression in [
        "[ a owl:Class; owl:unionOf [ <http://www.w3.org/1999/02/22-rdf-syntax-ns#first> ex:Collector ] ]",
        "[ a owl:Class; owl:unionOf (ex:Collector [ a owl:Class ]) ]",
        "[ a owl:Class; owl:unionOf (ex:Collector ex:Documentor); owl:intersectionOf (ex:Collector ex:Documentor) ]",
        "[ a owl:Class; owl:unionOf (ex:Collector ex:Documentor), (ex:Documentor ex:Collector) ]",
        "[ a owl:Class; owl:unionOf (ex:Collector ex:Collector) ]",
    ] {
        let body = diagram(&format!(r#"
ex:Core a owl:Class.
ex:Collector a owl:Class; rdfs:label "Collector".
ex:Documentor a owl:Class; rdfs:label "Documentor".
ex:navigationProfile a owl:ObjectProperty; rdfs:label "navigation profile";
 rdfs:domain {expression}; rdfs:range ex:Core.
"#)).await?;
        let value = projection(&body)?;
        let source = value["source"].as_str().unwrap();
        assert!(source.contains("Anonymous OWL"), "{expression}: {source}");
        assert!(!source.contains("Collector or Documentor"), "{source}");
        assert!(!source.contains("rdfs:Resource"), "{source}");
    }
    Ok(())
}

#[tokio::test]
async fn cyclic_union_domain_stays_explicit() -> Result<()> {
    let body = diagram(
        r#"
ex:Core a owl:Class.
ex:Collector a owl:Class; rdfs:label "Collector".
ex:navigationProfile a owl:ObjectProperty; rdfs:label "navigation profile";
 rdfs:domain [ a owl:Class; owl:unionOf _:cycle ]; rdfs:range ex:Core.
_:cycle <http://www.w3.org/1999/02/22-rdf-syntax-ns#first> ex:Collector;
 <http://www.w3.org/1999/02/22-rdf-syntax-ns#rest> _:cycle.
"#,
    )
    .await?;
    let value = projection(&body)?;
    let source = value["source"].as_str().unwrap();
    assert!(source.contains("Anonymous OWL"), "{source}");
    assert!(!source.contains("rdfs:Resource"), "{source}");
    Ok(())
}

fn projection(body: &str) -> Result<serde_json::Value> {
    Ok(serde_json::from_str(
        body.split("```class-diagram\n")
            .nth(1)
            .unwrap()
            .split("\n```")
            .next()
            .unwrap(),
    )?)
}
