//! A relation from a class to itself, drawn as a loop at its top-right
//! corner: up from the top side, across beyond the right side, and back
//! into the right side, with the role name and multiplicity beside the
//! right-side end.
use {
    super::{Router, labels::Side},
    crate::layout::{Point, primitives::Label},
};

/// How far a loop reaches beyond its box.
const REACH: f64 = 20.0;
/// How far apart nested loops on one box are.
pub(crate) const LOOP_STEP: f64 = 12.0;
/// The horizontal room a loop takes beside its box, before its labels.
pub(crate) const LOOP_ROOM: f64 = REACH + 6.0;
const EXIT: f64 = 12.0;

impl Router<'_> {
    pub(super) fn self_loops(&mut self) {
        let mut nested: Vec<(usize, usize)> = Vec::new(); // bounded: box budget.
        for k in 0..self.routed.len() {
            let (source, target) = self.endpoints[k];
            if source != target {
                continue;
            }
            let depth = match nested.iter_mut().find(|n| n.0 == source) {
                Some(n) => {
                    n.1 += 1;
                    n.1
                },
                None => {
                    nested.push((source, 0));
                    0
                },
            };
            self.self_loop(k, source, depth as f64);
        }
    }

    /// How many self-loops box `index` has.
    pub(super) fn loops(&self, index: usize) -> usize {
        self.endpoints
            .iter()
            .filter(|e| e.0 == index && e.1 == index)
            .count()
    }

    fn self_loop(&mut self, relation: usize, index: usize, depth: f64) {
        let rect = self.grid.rects[index];
        let reach = REACH + depth * LOOP_STEP;
        let exit = Point::new(
            (rect.right() - EXIT - depth * LOOP_STEP).max(rect.x + 4.0),
            rect.y,
        );
        // Loops take the top slots of the right side, above lateral ports.
        let slots = (self.loops(index) + self.right_ports[index]) as f64;
        let entry = Point::new(
            rect.right(),
            (rect.y + rect.height * (depth + 1.0) / (slots + 1.0)).round(),
        );
        let points = vec![
            exit,
            Point::new(exit.x, rect.y - reach),
            Point::new(rect.right() + reach, rect.y - reach),
            Point::new(rect.right() + reach, entry.y),
            entry,
        ];
        let head = self.style(relation).1;
        self.push(relation, points, head);
        self.routed[relation] = true;
        // The texts sit outside the loop, beside its right-side end.
        let target = self.ends[relation][1].clone();
        // Beyond the outermost loop of this box, so no loop crosses them.
        let outermost = REACH + (self.loops(index) as f64 - 1.0) * LOOP_STEP;
        let beside = Point::new(rect.right() + outermost, entry.y);
        self.labels.extend(Label::at_end(
            &target,
            beside,
            Side::Right,
            0.0,
            relation,
        ));
        let source = self.ends[relation][0].clone();
        self.labels.extend(Label::at_end(
            &source,
            Point::new(rect.right() + outermost, rect.y - reach),
            Side::Right,
            0.0,
            relation,
        ));
    }
}
