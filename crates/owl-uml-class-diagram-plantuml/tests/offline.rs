//! Behaviour that needs no Java runtime.
use {
    owl_uml_class_diagram_plantuml::{
        Error,
        FontMapping,
        JavaRuntime,
        MAX_SOURCE_BYTES,
        PlantUmlSource,
        Sha256Digest,
    },
    std::ffi::OsString,
};

#[test]
fn a_source_holds_exactly_one_diagram_within_budget() {
    assert!(PlantUmlSource::try_new("@startuml\nclass A\n@enduml\n").is_ok());
    for text in [
        "class A",
        "@startuml\n@enduml\n@startuml\n@enduml\n",
        "@startuml\n@@@format svg\n@enduml\n",
    ] {
        assert!(matches!(
            PlantUmlSource::try_new(text),
            Err(Error::Source(_))
        ));
    }
    let large = format!(
        "@startuml\n{}\n@enduml\n",
        "a".repeat(MAX_SOURCE_BYTES)
    );
    assert!(matches!(
        PlantUmlSource::try_new(large),
        Err(Error::TooLarge { .. })
    ));
}

#[test]
fn java_detection_prefers_the_override_and_fails_explicitly() {
    let missing = std::env::temp_dir().join("owl-uml-no-java-here");
    let detected = JavaRuntime::detect_in(|name| {
        (name == "OWL_UML_JAVA_HOME").then(|| OsString::from(&missing))
    });
    assert!(matches!(detected, Err(Error::JavaLauncher(_))));
    assert!(matches!(
        JavaRuntime::detect_in(|_| None),
        Err(Error::JavaMissing)
    ));
}

#[test]
fn digests_are_validated() {
    assert!(Sha256Digest::try_new(&"a".repeat(64)).is_ok());
    assert!(Sha256Digest::try_new("abc").is_err());
}

#[test]
fn the_font_mapping_names_every_bundled_face() -> Result<(), Error> {
    let directory = std::env::temp_dir()
        .join(format!("owl-uml-fonts-{}", std::process::id()));
    let mapping = FontMapping::install(&directory)?;
    let text = std::fs::read_to_string(mapping.path()).map_err(|source| {
        Error::Io { context: "read mapping".to_owned(), source }
    })?;
    assert!(text.starts_with("version=1\n"));
    assert!(text.contains("sansserif.plain.latin-1=Liberation Sans\n"));
    assert_eq!(text.matches("filename.").count(), 12);
    assert!(directory.join("LiberationSans-Regular.ttf").is_file());
    // Test scratch space; a leftover directory is harmless.
    let _ = std::fs::remove_dir_all(&directory);
    Ok(())
}
