//! Rendered SVG documents match their reviewed golden files byte for byte.
//! Set `OUC_BLESS=1` to rewrite the golden files after a reviewed change.
mod support;

use {owl_uml_class_diagram_svg::Theme, support::Fixture};

#[test]
fn rendered_documents_match_their_golden_files() {
    let bless = std::env::var_os("OUC_BLESS").is_some();
    let mut mismatches = Vec::new();
    for fixture in Fixture::all() {
        for (theme, suffix) in
            [(Theme::Adaptive, "adaptive"), (Theme::Fixed, "fixed")]
        {
            let svg = fixture.scene.render(theme).unwrap().into_svg();
            let path = Fixture::dir()
                .join("golden")
                .join(format!("{}-{suffix}.svg", fixture.name));
            if bless {
                std::fs::write(&path, &svg).unwrap();
                continue;
            }
            let expected = std::fs::read_to_string(&path).unwrap_or_default();
            if expected.replace("\r\n", "\n") != svg {
                mismatches.push(path.display().to_string());
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "golden mismatch: {mismatches:?}"
    );
}
