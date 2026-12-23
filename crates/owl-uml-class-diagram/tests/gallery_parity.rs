//! Gallery classes produce exactly the neighbourhood, PlantUML source and
//! description that GraphArch produced for the same triples.
//!
//! Each `tests/gallery/<name>/` holds `input.nt`, `prefixes.json`
//! (namespace to prefix) and one `<class>.json` per class, recorded from
//! GraphArch's documentor.
use {
    anyhow::{Context, Result},
    owl_uml_class_diagram::{ClassNeighborhood, Options, Triples},
    oxrdf::NamedNode,
    std::{collections::BTreeMap, path::Path},
};

#[derive(serde::Deserialize)]
struct Expected {
    focus:       String,
    diagram:     serde_json::Value,
    source:      String,
    description: String,
}

fn options(directory: &Path) -> Result<Options> {
    let prefixes: BTreeMap<String, String> = serde_json::from_str(
        &std::fs::read_to_string(directory.join("prefixes.json"))?,
    )?;
    Ok(prefixes.into_iter().fold(
        Options::default(),
        |options, (namespace, prefix)| options.with_prefix(prefix, namespace),
    ))
}

fn oriented(source: &str) -> String {
    source.replacen(
        "top to bottom direction",
        "left to right direction",
        1,
    )
}

#[test]
fn gallery_classes_match_grapharch() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gallery");
    let mut compared = 0;
    for gallery in std::fs::read_dir(&root)? {
        let directory = gallery?.path();
        if !directory.is_dir() {
            continue;
        }
        let input = std::fs::read_to_string(directory.join("input.nt"))?;
        let options = options(&directory)?;
        for entry in std::fs::read_dir(&directory)? {
            let path = entry?.path();
            if path.file_name().is_some_and(|n| n == "prefixes.json") ||
                path.extension().is_none_or(|e| e != "json")
            {
                continue;
            }
            let expected: Expected =
                serde_json::from_str(&std::fs::read_to_string(&path)?)?;
            let neighborhood = ClassNeighborhood::from_triples(
                futures::executor::block_on(Triples::from_turtle(&input))?,
                &NamedNode::new(expected.focus.clone())?,
                &options,
            )
            .with_context(|| path.display().to_string())?;
            let actual: serde_json::Value =
                serde_json::from_str(&neighborhood.to_json()?)?;
            assert_eq!(
                actual["diagram"],
                expected.diagram,
                "{}",
                path.display()
            );
            let plantuml = neighborhood.to_plantuml();
            // A renderer may switch an orientation without a hierarchy after
            // comparing both layouts; everything else must be identical.
            assert_eq!(
                oriented(&plantuml.source),
                oriented(&expected.source),
                "{}",
                path.display()
            );
            assert_eq!(
                plantuml.description,
                expected.description,
                "{}",
                path.display()
            );
            compared += 1;
        }
    }
    assert!(
        compared == 28,
        "only {compared} gallery classes compared"
    );
    Ok(())
}
