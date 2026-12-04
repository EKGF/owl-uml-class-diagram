//! Points, rectangles and axis-aligned segments.

/// A point in diagram coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// The horizontal coordinate.
    pub x: f64,
    /// The vertical coordinate, growing downwards.
    pub y: f64,
}
impl Point {
    /// A point.
    pub const fn new(x: f64, y: f64) -> Self { Self { x, y } }

    pub(crate) fn shifted(self, dx: f64, dy: f64) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }
}

/// An axis-aligned rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// The left edge.
    pub x:      f64,
    /// The top edge.
    pub y:      f64,
    /// The width.
    pub width:  f64,
    /// The height.
    pub height: f64,
}
impl Rect {
    /// A rectangle.
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }

    /// The right edge.
    pub fn right(&self) -> f64 { self.x + self.width }

    /// The bottom edge.
    pub fn bottom(&self) -> f64 { self.y + self.height }

    /// The centre.
    pub fn center(&self) -> Point {
        Point::new(
            self.x + self.width / 2.0,
            self.y + self.height / 2.0,
        )
    }

    /// Whether the interiors of two rectangles intersect.
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.right() &&
            other.x < self.right() &&
            self.y < other.bottom() &&
            other.y < self.bottom()
    }

    /// Whether `other` lies entirely inside this rectangle.
    pub fn contains(&self, other: &Rect) -> bool {
        other.x >= self.x &&
            other.y >= self.y &&
            other.right() <= self.right() &&
            other.bottom() <= self.bottom()
    }

    /// This rectangle grown by `margin` on every side.
    pub fn inflated(&self, margin: f64) -> Rect {
        Rect::new(
            self.x - margin,
            self.y - margin,
            self.width + 2.0 * margin,
            self.height + 2.0 * margin,
        )
    }

    /// The smallest rectangle covering both.
    pub fn union(&self, other: &Rect) -> Rect {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Rect::new(
            x,
            y,
            self.right().max(other.right()) - x,
            self.bottom().max(other.bottom()) - y,
        )
    }

    pub(crate) fn translated(&self, dx: f64, dy: f64) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.width, self.height)
    }

    /// Whether the axis-aligned segment from `a` to `b` passes through the
    /// interior of this rectangle.
    pub fn crossed_by(&self, a: Point, b: Point) -> bool {
        let segment = Rect::new(
            a.x.min(b.x),
            a.y.min(b.y),
            (a.x - b.x).abs(),
            (a.y - b.y).abs(),
        );
        segment.x < self.right() &&
            self.x < segment.right() &&
            segment.y < self.bottom() &&
            self.y < segment.bottom()
    }
}

#[cfg(test)]
mod tests {
    use super::{Point, Rect};

    #[test]
    fn segments_crossing_a_box_are_detected_but_touching_ones_are_not() {
        let r = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(r.crossed_by(Point::new(5.0, -5.0), Point::new(5.0, 15.0)));
        assert!(r.crossed_by(Point::new(-5.0, 5.0), Point::new(15.0, 5.0)));
        assert!(!r.crossed_by(Point::new(10.0, -5.0), Point::new(10.0, 15.0)));
        assert!(!r.crossed_by(Point::new(-5.0, 12.0), Point::new(15.0, 12.0)));
    }
}
