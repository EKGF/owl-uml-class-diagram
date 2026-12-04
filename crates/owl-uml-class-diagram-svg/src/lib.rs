#![doc = include_str!("../README.md")]
mod describe;
mod error;
mod layout;
mod render;
mod scene;
mod svg;
mod text;

pub use {
    error::Error,
    layout::{Layout, Point, Rect},
    render::Rendering,
    scene::{
        BoxId,
        BoxShape,
        ClassBox,
        End,
        Link,
        Member,
        Relation,
        RelationKind,
        Scene,
        Stereotype,
        Tag,
    },
    svg::Theme,
};

/// Draws a class neighbourhood as a standalone, accessible SVG document.
pub fn render(
    neighborhood: &owl_uml_class_diagram::ClassNeighborhood,
    theme: Theme,
) -> Result<Rendering, Error> {
    Scene::from_neighborhood(neighborhood)?.render(theme)
}
