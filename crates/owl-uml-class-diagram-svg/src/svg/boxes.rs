//! Class and note boxes.
use {
    super::{Document, number::Num, theme::Role},
    crate::{
        layout::{Content, Line, Rect},
        scene::ClassBox,
        text::{Escaped, Weight},
    },
    std::fmt::Write,
};

const FOLD: f64 = 10.0;

impl Document<'_> {
    pub(super) fn class_box(
        &mut self,
        class_box: &ClassBox,
        content: &Content,
        rect: Rect,
        focus: bool,
    ) {
        let open =
            self.open_link(class_box.link.as_ref(), &class_box.name, rect);
        let (fill, stroke) = match (focus, content.note) {
            (_, true) => (Role::Note, Role::NoteStroke),
            (true, false) => (Role::Focus, Role::FocusStroke),
            (false, false) => (Role::Box, Role::BoxStroke),
        };
        let paint = self.theme.paint(Some(fill), Some(stroke));
        let width = if focus { "1.6" } else { "1" };
        let dash = if class_box.placeholder {
            " stroke-dasharray=\"2 3\""
        } else {
            ""
        };
        let (x, y, w, h) = (
            Num(rect.x),
            Num(rect.y),
            Num(rect.width),
            Num(rect.height),
        );
        if content.note {
            let fold_x = Num(rect.right() - FOLD);
            let fold_y = Num(rect.y + FOLD);
            let (r, b) = (Num(rect.right()), Num(rect.bottom()));
            let _ = write!(
                self.out,
                "<path d=\"M{x} {y}H{fold_x}L{r} {fold_y}V{b}H{x}Z\"{paint} \
                 stroke-width=\"1\"/>"
            );
            let line = self.theme.paint(None, Some(stroke));
            let _ = write!(
                self.out,
                "<path d=\"M{fold_x} {y}V{fold_y}H{r}\"{line} \
                 stroke-width=\"1\"/>"
            );
        } else {
            let _ = write!(
                self.out,
                "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" \
                 height=\"{h}\"{paint} stroke-width=\"{width}\"{dash}/>"
            );
        }
        if let Some(separator) = content.separator {
            let line = self.theme.paint(None, Some(stroke));
            let sy = Num(rect.y + separator);
            let _ = write!(
                self.out,
                "<path d=\"M{x} {sy}H{}\"{line} stroke-width=\"1\"/>",
                Num(rect.right())
            );
        }
        for line in content.lines.iter().filter(|l| l.centred) {
            self.line(line, rect);
        }
        if open {
            self.out.push_str("</a>");
        }
        // Member rows carry their own links, outside the box link.
        for line in content.lines.iter().filter(|l| !l.centred) {
            let open = self.open_link(
                line.link.as_ref(),
                &line.text,
                Rect::new(
                    rect.x + line.indent,
                    rect.y + line.baseline - line.font.ascent(),
                    line.font.width(&line.text),
                    line.font.line_height(),
                ),
            );
            self.line(line, rect);
            if open {
                self.out.push_str("</a>");
            }
        }
    }

    fn line(&mut self, line: &Line, rect: Rect) {
        let (x, anchor) = if line.centred {
            (
                rect.x + rect.width / 2.0,
                " text-anchor=\"middle\"",
            )
        } else {
            (rect.x + line.indent, "")
        };
        let weight = if line.font.weight == Weight::Bold {
            " font-weight=\"bold\""
        } else {
            ""
        };
        let italic = if line.italic {
            " font-style=\"italic\""
        } else {
            ""
        };
        let paint = self.theme.paint(Some(Role::Text), None);
        let _ = write!(
            self.out,
            "<text x=\"{}\" y=\"{}\" \
             font-size=\"{}\"{anchor}{weight}{italic}{paint}>{}</text>",
            Num(x),
            Num(rect.y + line.baseline),
            Num(line.font.size),
            Escaped(&line.text)
        );
    }
}
