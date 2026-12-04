//! The drawable result of a layout: lines, arrowheads and labels.
use {
    super::{Point, Rect},
    crate::scene::Link,
};

/// The dash pattern of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stroke {
    Solid,
    Dashed,
    Dotted,
}

/// The adornment at the last point of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Head {
    None,
    /// A hollow triangle: generalization.
    Triangle,
    /// An open arrow: navigability or dependency.
    Open,
}
impl Head {
    /// How far the head reaches back from its tip.
    pub(crate) fn length(self) -> f64 {
        match self {
            Head::None => 0.0,
            Head::Triangle => 12.0,
            Head::Open => 10.0,
        }
    }
}

/// An orthogonal polyline.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Path {
    pub(crate) points:   Vec<Point>,
    pub(crate) stroke:   Stroke,
    pub(crate) head:     Head,
    /// The relation this path draws, for its accessible title.
    pub(crate) relation: usize,
}
impl Path {
    pub(crate) fn segments(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.points.windows(2).map(|w| (w[0], w[1]))
    }
}

/// The horizontal alignment of a label at its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Align {
    Start,
    End,
}

/// A multi-line label.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Label {
    pub(crate) lines:    Vec<String>,
    /// The anchor x and the first baseline.
    pub(crate) anchor:   Point,
    pub(crate) align:    Align,
    pub(crate) link:     Option<Link>,
    pub(crate) bounds:   Rect,
    pub(crate) relation: usize,
}
