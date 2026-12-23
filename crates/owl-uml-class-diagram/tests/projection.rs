//! The UML projection document and the fact limit option.
use {
    anyhow::Result,
    owl_uml_class_diagram::{
        ClassNeighborhood,
        Error,
        FactLimit,
        Options,
        Triples,
        schema::{Relation, UmlBox, UmlProjection},
    },
    oxrdf::NamedNode,
    std::{collections::BTreeMap, path::Path},
};

const ONTOLOGY: &str = r#"
@prefix ex: <https://example.org/> .
@prefix owl: <http://www.w3.org/2002/07/owl#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
ex:Core a owl:Class ; rdfs:subClassOf ex:Parent ,
  [ a owl:Restriction ; owl:onProperty ex:owns ;
    owl:minQualifiedCardinality "1"^^xsd:nonNegativeInteger ;
    owl:onClass ex:Thing ] .
ex:Parent a owl:Class .
ex:Thing a owl:Class .
ex:A a owl:Class ; rdfs:subClassOf ex:Core .
ex:B a owl:Class ; rdfs:subClassOf ex:Core .
ex:C a owl:Class ; rdfs:subClassOf ex:Core .
ex:owns a owl:ObjectProperty .
ex:name a owl:DatatypeProperty ; rdfs:domain ex:Core ; rdfs:range xsd:string .
"#;

fn neighborhood(options: &Options) -> Result<ClassNeighborhood> {
    Ok(ClassNeighborhood::from_triples(
        futures::executor::block_on(Triples::from_turtle(ONTOLOGY))?,
        &NamedNode::new("https://example.org/Core")?,
        options,
    )?)
}

#[test]
fn projection_states_uml_notation_as_data() -> Result<()> {
    let options = Options::default().with_prefix("ex", "https://example.org/");
    let projection = neighborhood(&options)?.projection();
    let core = projection
        .boxes
        .iter()
        .find_map(|b| {
            match b {
                UmlBox::Class(class) if class.node == projection.focus => {
                    Some(class)
                },
                _ => None,
            }
        })
        .expect("the focus class box");
    assert!(core.members.iter().any(|m| m.name == "ex:name"));
    let association = projection
        .relations
        .iter()
        .find_map(|r| {
            match r {
                Relation::Association(a) => Some(a),
                _ => None,
            }
        })
        .expect("the qualified association");
    assert_eq!(
        association.target_multiplicity.as_deref(),
        Some("1..*")
    );
    assert_eq!(association.tags, ["qualified"]);
    assert_eq!(
        projection
            .relations
            .iter()
            .filter(|r| matches!(r, Relation::Generalization(_)))
            .count(),
        4
    );
    let json = serde_json::to_string(&projection)?;
    let parsed: UmlProjection = serde_json::from_str(&json)?;
    assert_eq!(parsed, projection);
    assert!(parsed.is_current());
    Ok(())
}

#[test]
fn the_fact_limit_bounds_drawn_relationships() -> Result<()> {
    let full = neighborhood(&Options::default())?;
    assert!(!full.diagram().limited);
    let limited = neighborhood(
        &Options::default().with_fact_limit(FactLimit::try_new(2)?),
    )?;
    assert!(limited.diagram().limited);
    assert!(limited.diagram().edges.len() <= 2);
    assert!(limited.diagram().edges.len() < full.diagram().edges.len());
    assert!(matches!(
        FactLimit::try_new(0),
        Err(Error::FactLimit { requested: 0, .. })
    ));
    assert!(FactLimit::try_new(FactLimit::MAX + 1).is_err());
    assert_eq!(FactLimit::default(), FactLimit::DEFAULT);
    Ok(())
}

/// Each gallery class's projection equals its recorded golden document.
/// Regenerate with `UPDATE_GOLDEN=1`.
#[test]
fn gallery_projections_match_their_golden_documents() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gallery");
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    let mut compared = 0;
    for gallery in std::fs::read_dir(&root)? {
        let directory = gallery?.path();
        if !directory.is_dir() {
            continue;
        }
        let input = std::fs::read_to_string(directory.join("input.nt"))?;
        let prefixes: BTreeMap<String, String> = serde_json::from_str(
            &std::fs::read_to_string(directory.join("prefixes.json"))?,
        )?;
        let options = prefixes.into_iter().fold(
            Options::default(),
            |options, (namespace, prefix)| {
                options.with_prefix(prefix, namespace)
            },
        );
        let golden = directory.join("projection");
        for entry in std::fs::read_dir(&directory)? {
            let path = entry?.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name == "prefixes.json" || !name.ends_with(".json") {
                continue;
            }
            let expected: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path)?)?;
            let focus = expected["focus"].as_str().expect("a focus IRI");
            let projection = ClassNeighborhood::from_triples(
                futures::executor::block_on(Triples::from_turtle(&input))?,
                &NamedNode::new(focus)?,
                &options,
            )?
            .projection();
            let actual = serde_json::to_string_pretty(&projection)? + "\n";
            let file = golden.join(name);
            if update {
                std::fs::create_dir_all(&golden)?;
                std::fs::write(&file, &actual)?;
            }
            assert_eq!(
                actual,
                std::fs::read_to_string(&file)?,
                "{}",
                file.display()
            );
            assert_eq!(
                projection.describe(),
                expected["description"].as_str().unwrap_or_default()
            );
            compared += 1;
        }
    }
    assert_eq!(compared, 28);
    Ok(())
}
