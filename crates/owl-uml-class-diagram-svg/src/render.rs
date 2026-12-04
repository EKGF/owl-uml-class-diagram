//! Rendering a scene to a standalone SVG document.
use crate::{
    Error,
    describe::Description,
    layout::Layout,
    scene::Scene,
    svg::{Document, Theme},
};

/// A rendered diagram: the SVG text, its description and its geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct Rendering {
    svg:         String,
    description: String,
    layout:      Layout,
}
impl Rendering {
    /// The standalone SVG document.
    pub fn svg(&self) -> &str { &self.svg }

    /// The plain-language description, also embedded as the SVG `<desc>`.
    pub fn description(&self) -> &str { &self.description }

    /// The geometry the SVG draws.
    pub fn layout(&self) -> &Layout { &self.layout }

    /// The SVG document, consuming the rendering.
    pub fn into_svg(self) -> String { self.svg }
}

impl Scene {
    /// Lays out and draws this scene.
    pub fn render(&self, theme: Theme) -> Result<Rendering, Error> {
        let layout = Layout::of(self);
        let description = self
            .description
            .clone()
            .unwrap_or_else(|| Description::of(self));
        let title = format!("UML class diagram of {}", self.focus().name());
        let svg =
            Document::new(self, &layout, theme).write(&title, &description)?;
        Ok(Rendering { svg, description, layout })
    }
}
