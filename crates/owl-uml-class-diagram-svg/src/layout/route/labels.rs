//! Placement of end texts beside a line end.
use crate::layout::{
    Point,
    Rect,
    channel::LINE,
    content::LABEL,
    end_text::EndLines,
    primitives::{Align, Label},
};

const GAP: f64 = 4.0;
const OFFSET: f64 = 6.0;

/// The side of a box a line leaves or enters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Top,
    Right,
    Bottom,
    Left,
}
impl Side {
    /// The outward direction of this side.
    pub(super) fn direction(self) -> (f64, f64) {
        match self {
            Side::Top => (0.0, -1.0),
            Side::Right => (1.0, 0.0),
            Side::Bottom => (0.0, 1.0),
            Side::Left => (-1.0, 0.0),
        }
    }
}

impl Label {
    pub(crate) fn new(
        lines: Vec<String>,
        anchor: Point,
        align: Align,
        end: &EndLines,
        relation: usize,
    ) -> Self {
        let width = lines.iter().map(|l| LABEL.width(l)).fold(0.0, f64::max);
        let top = anchor.y - LABEL.ascent();
        let height = lines.len() as f64 * LINE;
        let x = match align {
            Align::Start => anchor.x,
            Align::End => anchor.x - width,
        };
        Self {
            lines,
            anchor,
            align,
            link: end.link.clone(),
            bounds: Rect::new(x, top, width, height),
            relation,
        }
    }

    /// The labels of one end at `port` on `side` of a box, keeping clear of
    /// an arrowhead `reach` long.
    pub(super) fn at_end(
        end: &EndLines,
        port: Point,
        side: Side,
        reach: f64,
        relation: usize,
    ) -> Vec<Label> {
        let mut labels = Vec::new(); // bounded: two per end.
        let upper_height = end.upper.len() as f64 * LINE;
        match side {
            Side::Left | Side::Right => {
                let (dx, _) = side.direction();
                let x = port.x + dx * (OFFSET + reach);
                let align = if dx > 0.0 { Align::Start } else { Align::End };
                if !end.upper.is_empty() {
                    let first = port.y - GAP - upper_height + LABEL.ascent();
                    labels.push(Label::new(
                        end.upper.clone(),
                        Point::new(x, first),
                        align,
                        end,
                        relation,
                    ));
                }
                if !end.lower.is_empty() {
                    let first = port.y + GAP + LABEL.ascent();
                    labels.push(Label::new(
                        end.lower.clone(),
                        Point::new(x, first),
                        align,
                        end,
                        relation,
                    ));
                }
            },
            Side::Top | Side::Bottom => {
                let x = port.x + OFFSET;
                let lines: Vec<String> =
                    end.upper.iter().chain(&end.lower).cloned().collect(); // bounded: wrapped label lines.
                if lines.is_empty() {
                    return labels;
                }
                let height = lines.len() as f64 * LINE;
                let first = if side == Side::Top {
                    port.y - reach - GAP - height + LABEL.ascent()
                } else {
                    port.y + reach + GAP + LABEL.ascent()
                };
                labels.push(Label::new(
                    lines,
                    Point::new(x, first),
                    Align::Start,
                    end,
                    relation,
                ));
            },
        }
        labels
    }
}
