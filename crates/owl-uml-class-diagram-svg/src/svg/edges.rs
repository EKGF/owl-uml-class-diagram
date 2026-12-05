//! Relation lines, arrowheads and end labels.
use {
    super::{Document, number::Num, theme::Role},
    crate::{
        layout::{Align, Head, LABEL, Label, Path, Point, Stroke},
        text::Escaped,
    },
    std::fmt::Write,
};

const LINE: f64 = 15.0;
const HALF_BASE: f64 = 7.0;
const SPREAD: f64 = 5.0;

impl Document<'_> {
    pub(super) fn path(&mut self, path: &Path) {
        let mut points = path.points.clone();
        let n = points.len();
        if n < 2 {
            return;
        }
        let tip = points[n - 1];
        let (ux, uy) = Self::unit(points[n - 2], tip);
        if path.head == Head::Triangle {
            points[n - 1] = tip.shifted(
                -ux * Head::Triangle.length(),
                -uy * Head::Triangle.length(),
            );
        }
        let mut d = format!("M{} {}", Num(points[0].x), Num(points[0].y));
        for point in &points[1..] {
            let _ = write!(d, "L{} {}", Num(point.x), Num(point.y));
        }
        let dash = match path.stroke {
            Stroke::Solid => "",
            Stroke::Dashed => " stroke-dasharray=\"6 4\"",
            Stroke::Dotted => " stroke-dasharray=\"2 3\"",
        };
        let paint = self.theme.paint(None, Some(Role::Line));
        let _ = write!(
            self.out,
            "<path d=\"{d}\"{paint} stroke-width=\"1.2\"{dash}/>"
        );
        self.head(path.head, tip, (ux, uy));
    }

    fn head(&mut self, head: Head, tip: Point, (ux, uy): (f64, f64)) {
        let length = head.length();
        let back = tip.shifted(-ux * length, -uy * length);
        let (px, py) = (-uy, ux);
        match head {
            Head::None => {},
            Head::Triangle => {
                let a = back.shifted(px * HALF_BASE, py * HALF_BASE);
                let b = back.shifted(-px * HALF_BASE, -py * HALF_BASE);
                let paint = self.theme.paint(Some(Role::Box), Some(Role::Line));
                let _ = write!(
                    self.out,
                    "<path d=\"M{} {}L{} {}L{} {}Z\"{paint} \
                     stroke-width=\"1.2\"/>",
                    Num(tip.x),
                    Num(tip.y),
                    Num(a.x),
                    Num(a.y),
                    Num(b.x),
                    Num(b.y)
                );
            },
            Head::Open => {
                let a = back.shifted(px * SPREAD, py * SPREAD);
                let b = back.shifted(-px * SPREAD, -py * SPREAD);
                let paint = self.theme.paint(None, Some(Role::Line));
                let _ = write!(
                    self.out,
                    "<path d=\"M{} {}L{} {}L{} {}\"{paint} \
                     stroke-width=\"1.2\"/>",
                    Num(a.x),
                    Num(a.y),
                    Num(tip.x),
                    Num(tip.y),
                    Num(b.x),
                    Num(b.y)
                );
            },
        }
    }

    fn unit(from: Point, to: Point) -> (f64, f64) {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let length = (dx * dx + dy * dy).sqrt();
        if length == 0.0 {
            (0.0, -1.0)
        } else {
            (dx / length, dy / length)
        }
    }

    pub(super) fn label(&mut self, label: &Label) {
        let text = label.lines.join(" ");
        let open = self.open_link(label.link.as_ref(), &text, label.bounds);
        let anchor = match label.align {
            Align::Start => "",
            Align::End => " text-anchor=\"end\"",
        };
        let paint = self.theme.paint(Some(Role::Muted), None);
        let _ = write!(
            self.out,
            "<text x=\"{}\" y=\"{}\" font-size=\"{}\"{anchor}{paint}>",
            Num(label.anchor.x),
            Num(label.anchor.y),
            Num(LABEL.size)
        );
        for (index, line) in label.lines.iter().enumerate() {
            let dy = if index == 0 {
                "0".to_owned()
            } else {
                Num(LINE).to_string()
            };
            let _ = write!(
                self.out,
                "<tspan x=\"{}\" dy=\"{dy}\">{}</tspan>",
                Num(label.anchor.x),
                Escaped(line)
            );
        }
        self.out.push_str("</text>");
        if open {
            self.out.push_str("</a>");
        }
    }
}
