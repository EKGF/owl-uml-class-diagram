//! Fallback routing around the outside of every box.
use {
    super::{Router, labels::Side},
    crate::layout::{
        Point,
        Rect,
        band::{Band, Column, Row},
        primitives::Label,
    },
};

const RING: f64 = 24.0;
const LANE: f64 = 12.0;
const PORT_STEP: f64 = 10.0;

impl Router<'_> {
    pub(super) fn rings(&mut self) {
        for k in 0..self.routed.len() {
            if !self.routed[k] {
                self.ring(k);
            }
        }
    }

    fn ring(&mut self, relation: usize) {
        let lane = self.ring_lanes;
        self.ring_lanes += 1;
        let bounds = self
            .grid
            .rects
            .iter()
            .fold(self.grid.rects[0], |a, r| a.union(r))
            .inflated(RING + lane as f64 * LANE);
        let (source, target) = self.endpoints[relation];
        let (exit_port, exit_side) = self.exit(source, &bounds, lane);
        let (entry_port, entry_side) = self.exit(target, &bounds, lane);
        let exit = Self::project(exit_port, exit_side, &bounds);
        let entry = Self::project(entry_port, entry_side, &bounds);
        let mut points = vec![exit_port, exit];
        points.extend(Self::walk(&bounds, exit, entry));
        points.push(entry);
        points.push(entry_port);
        points.dedup();
        let head = self.style(relation).1;
        self.push(relation, points, head);
        self.routed[relation] = true;
        for (at, port, side) in [
            (source, exit_port, exit_side),
            (target, entry_port, entry_side),
        ] {
            let lines = self.ends[relation][usize::from(at == target)].clone();
            let reach = self.reach(relation, at);
            self.labels
                .extend(Label::at_end(&lines, port, side, reach, relation));
        }
    }

    /// The first side of `index` whose straight stub reaches the ring clear.
    fn exit(&self, index: usize, bounds: &Rect, lane: usize) -> (Point, Side) {
        let rect = self.grid.rects[index];
        let offset = lane as f64 * PORT_STEP;
        let candidates = match self.grid.bands[index] {
            Band::Row(row) if row < Row::Middle => {
                [Side::Top, Side::Right, Side::Left, Side::Bottom]
            },
            Band::Row(_) => [Side::Bottom, Side::Right, Side::Left, Side::Top],
            Band::Middle(Column::Left | Column::Left2) => {
                [Side::Left, Side::Top, Side::Bottom, Side::Right]
            },
            Band::Middle(_) => {
                [Side::Right, Side::Top, Side::Bottom, Side::Left]
            },
        };
        let port = |side: Side| {
            match side {
                Side::Top => {
                    Point::new(
                        (rect.right() - 14.0 - offset).max(rect.x + 4.0),
                        rect.y,
                    )
                },
                Side::Bottom => {
                    Point::new(
                        (rect.right() - 14.0 - offset).max(rect.x + 4.0),
                        rect.bottom(),
                    )
                },
                Side::Left => {
                    Point::new(
                        rect.x,
                        (rect.bottom() - 10.0 - offset).max(rect.y + 4.0),
                    )
                },
                Side::Right => {
                    Point::new(
                        rect.right(),
                        (rect.bottom() - 10.0 - offset).max(rect.y + 4.0),
                    )
                },
            }
        };
        candidates
            .iter()
            .map(|side| (port(*side), *side))
            .find(|(p, side)| {
                self.clear(&[*p, Self::project(*p, *side, bounds)], &[index])
            })
            .unwrap_or_else(|| (port(candidates[0]), candidates[0]))
    }

    /// Where a stub from `port` leaving through `side` meets the ring.
    fn project(port: Point, side: Side, bounds: &Rect) -> Point {
        match side {
            Side::Top => Point::new(port.x, bounds.y),
            Side::Bottom => Point::new(port.x, bounds.bottom()),
            Side::Left => Point::new(bounds.x, port.y),
            Side::Right => Point::new(bounds.right(), port.y),
        }
    }

    /// The corners passed walking the ring the shorter way from `a` to `b`.
    fn walk(bounds: &Rect, a: Point, b: Point) -> Vec<Point> {
        let (w, h) = (bounds.width, bounds.height);
        let perimeter = 2.0 * (w + h);
        let corners = [
            (0.0, Point::new(bounds.x, bounds.y)),
            (w, Point::new(bounds.right(), bounds.y)),
            (w + h, Point::new(bounds.right(), bounds.bottom())),
            (2.0 * w + h, Point::new(bounds.x, bounds.bottom())),
        ];
        let at = |p: Point| -> f64 {
            if p.y <= bounds.y {
                p.x - bounds.x
            } else if p.x >= bounds.right() {
                w + p.y - bounds.y
            } else if p.y >= bounds.bottom() {
                w + h + bounds.right() - p.x
            } else {
                2.0 * w + h + bounds.bottom() - p.y
            }
        };
        let (ta, tb) = (at(a), at(b));
        let clockwise = (tb - ta).rem_euclid(perimeter);
        let mut passed: Vec<(f64, Point)> = Vec::new(); // bounded: four corners.
        for (t, corner) in corners {
            if clockwise <= perimeter / 2.0 {
                let d = (t - ta).rem_euclid(perimeter);
                if d > 0.0 && d < clockwise {
                    passed.push((d, corner));
                }
            } else {
                let d = (ta - t).rem_euclid(perimeter);
                if d > 0.0 && d < perimeter - clockwise {
                    passed.push((d, corner));
                }
            }
        }
        passed.sort_by(|x, y| x.0.total_cmp(&y.0));
        passed.into_iter().map(|(_, p)| p).collect()
    }
}
