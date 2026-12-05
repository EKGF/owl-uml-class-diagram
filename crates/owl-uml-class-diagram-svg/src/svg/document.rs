//! The SVG document: root element, accessible name and description.
use {
    super::{Theme, number::Num},
    crate::{
        Error,
        layout::{Layout, Rect},
        scene::{Link, Scene},
        text::{Escaped, FAMILY},
    },
    std::fmt::Write,
};

/// The largest SVG document written.
pub const SVG_LIMIT: usize = 512 * 1024;

/// An SVG document being written.
pub(crate) struct Document<'a> {
    pub(super) theme: Theme,
    pub(super) out:   String,
    scene:            &'a Scene,
    layout:           &'a Layout,
}
impl<'a> Document<'a> {
    pub(crate) fn new(
        scene: &'a Scene,
        layout: &'a Layout,
        theme: Theme,
    ) -> Self {
        Self { theme, out: String::new(), scene, layout }
    }

    /// The complete document, titled and described for assistive technology.
    pub(crate) fn write(
        mut self,
        title: &str,
        description: &str,
    ) -> Result<String, Error> {
        let view = self.layout.view_box();
        let id = Self::identity(self.scene.focus().id.as_str());
        let linked = self.scene.boxes.iter().any(|b| b.link.is_some()) ||
            self.scene.relations.iter().any(|r| r.link.is_some());
        let role = if linked {
            "graphics-document document"
        } else {
            "img"
        };
        let family = format!(" font-family=\"{}\"", Escaped(FAMILY));
        let _ = write!(
            self.out,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"ouc\" \
             width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" \
             role=\"{role}\" aria-labelledby=\"{id}-title\" \
             aria-describedby=\"{id}-desc\"{family}><title \
             id=\"{id}-title\">{}</title><desc id=\"{id}-desc\">{}</desc>{}",
            Escaped(title),
            Escaped(description),
            self.theme.style(),
            w = Num(view.width),
            h = Num(view.height),
        );
        for path in &self.layout.paths {
            self.path(path);
        }
        for (index, class_box) in self.scene.boxes.iter().enumerate() {
            let rect = self.layout.rects[index];
            let content = &self.layout.contents[index];
            self.class_box(class_box, content, rect, index == 0);
        }
        for label in &self.layout.labels {
            self.label(label);
        }
        self.out.push_str("</svg>");
        if self.out.len() > SVG_LIMIT {
            return Err(Error::TooLarge { limit: SVG_LIMIT });
        }
        Ok(self.out)
    }

    /// Opens a hyperlink titled `title`; whether one was opened.
    pub(super) fn open_link(
        &mut self,
        link: Option<&Link>,
        title: &str,
        bounds: Rect,
    ) -> bool {
        let Some(link) = link else {
            return false;
        };
        let _ = write!(
            self.out,
            "<a href=\"{}\" data-ouc-hitbox=\"{} {} {} {}\"><title>{}</title>",
            Escaped(link.as_str()),
            Num(bounds.x),
            Num(bounds.y),
            Num(bounds.width),
            Num(bounds.height),
            Escaped(title)
        );
        true
    }

    /// A stable element identity prefix derived from the focus identity, so
    /// several diagrams can share one HTML page.
    fn identity(focus: &str) -> String {
        let hash = focus.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        });
        format!("ouc-{:08x}", hash >> 32)
    }
}
