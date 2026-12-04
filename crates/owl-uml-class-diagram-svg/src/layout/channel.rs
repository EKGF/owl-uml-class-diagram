//! The vertical channel between two horizontally adjacent boxes or columns.
use {
    super::{Rect, end_text::EndText},
    crate::scene::Scene,
};

const EMPTY: f64 = 36.0;
const MIN: f64 = 56.0;
const MARGIN: f64 = 12.0;
const LANE: f64 = 10.0;
pub(crate) const LINE: f64 = 15.0;
const PORT_MIN: f64 = 34.0;

/// The width a channel needs and the height its ports need.
pub(crate) struct Channel {
    pub(crate) width: f64,
    /// Minimum heights of boxes with several ports on this channel.
    growth:           Vec<(usize, f64)>, // bounded: box budget.
}
impl Channel {
    pub(crate) fn between(
        scene: &Scene,
        left: &[usize],
        right: &[usize],
    ) -> Self {
        let edges = Self::edges(scene, left, right);
        if edges.is_empty() {
            return Self { width: EMPTY, growth: Vec::new() };
        }
        let mut left_width: f64 = 0.0;
        let mut right_width: f64 = 0.0;
        let mut needs: Vec<(usize, usize, f64)> = Vec::new(); // bounded: box budget.
        for (relation, l, r) in &edges {
            let ends =
                EndText::of(&scene.relations[*relation]).map(|e| e.lines());
            let source_left =
                scene.index(&scene.relations[*relation].source) == Some(*l);
            let (at_left, at_right) = if source_left {
                (&ends[0], &ends[1])
            } else {
                (&ends[1], &ends[0])
            };
            left_width = left_width.max(at_left.width());
            right_width = right_width.max(at_right.width());
            for (index, lines) in [(*l, at_left), (*r, at_right)] {
                let spacing =
                    (lines.count() as f64 * LINE + 14.0).max(PORT_MIN);
                match needs.iter_mut().find(|n| n.0 == index) {
                    Some(need) => {
                        need.1 += 1;
                        need.2 = need.2.max(spacing);
                    },
                    None => needs.push((index, 1, spacing)),
                }
            }
        }
        let lanes = edges.len() as f64;
        Self {
            width:  (MARGIN * 2.0 +
                left_width +
                right_width +
                2.0 * LANE +
                lanes * LANE)
                .max(MIN)
                .ceil(),
            growth: needs
                .into_iter()
                .filter(|(_, ports, _)| *ports > 1)
                .map(|(index, ports, spacing)| {
                    (index, spacing * (ports as f64 + 1.0))
                })
                .collect(),
        }
    }

    /// Relations between a left and a right box, as `(relation, left, right)`.
    pub(crate) fn edges(
        scene: &Scene,
        left: &[usize],
        right: &[usize],
    ) -> Vec<(usize, usize, usize)> {
        scene
            .relations
            .iter()
            .enumerate()
            .filter_map(|(k, relation)| {
                let s = scene.index(&relation.source)?;
                let t = scene.index(&relation.target)?;
                if left.contains(&s) && right.contains(&t) {
                    Some((k, s, t))
                } else if left.contains(&t) && right.contains(&s) {
                    Some((k, t, s))
                } else {
                    None
                }
            })
            .collect() // bounded: relation budget.
    }

    pub(crate) fn grow(&self, rects: &mut [Rect]) {
        for (index, height) in &self.growth {
            let rect = &mut rects[*index];
            rect.height = rect.height.max(*height).ceil();
        }
    }
}
