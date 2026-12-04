//! Relations between horizontally adjacent boxes, through their channel.
use {
    super::{Router, labels::Side},
    crate::layout::{Point, channel::Channel, primitives::Label},
};

const STRAIGHT_OVERLAP: f64 = 16.0;
const LANE_MARGIN: f64 = 10.0;

/// One relation crossing a channel, with its ports.
struct Crossing {
    relation: usize,
    left:     usize,
    right:    usize,
    left_y:   f64,
    right_y:  f64,
}

impl Router<'_> {
    pub(super) fn laterals(&mut self) {
        let mut pairs: Vec<(Vec<usize>, Vec<usize>)> = self
            .grid
            .columns
            .windows(2)
            .map(|w| (w[0].clone(), w[1].clone()))
            .collect(); // bounded: five columns.
        for (_, members) in &self.grid.rows {
            pairs.extend(members.windows(2).map(|w| (vec![w[0]], vec![w[1]])));
        }
        for (left, right) in pairs {
            self.channel(&left, &right);
        }
    }

    fn channel(&mut self, left: &[usize], right: &[usize]) {
        let edges: Vec<(usize, usize, usize)> =
            Channel::edges(self.scene, left, right)
                .into_iter()
                .filter(|(k, _, _)| !self.routed[*k])
                .collect(); // bounded: relation budget.
        if edges.is_empty() {
            return;
        }
        let rects = &self.grid.rects;
        let mut crossings: Vec<Crossing> = edges
            .iter()
            .map(|(k, l, r)| {
                Crossing {
                    relation: *k,
                    left:     *l,
                    right:    *r,
                    left_y:   self.port(*k, *l, &edges, true),
                    right_y:  self.port(*k, *r, &edges, false),
                }
            })
            .collect(); // bounded: relation budget.
        for crossing in &mut crossings {
            let alone = |b: usize| {
                edges.iter().filter(|e| e.1 == b || e.2 == b).count() == 1 &&
                    self.loops(b) == 0
            };
            let (l, r) = (rects[crossing.left], rects[crossing.right]);
            let low = l.y.max(r.y);
            let high = l.bottom().min(r.bottom());
            if alone(crossing.left) &&
                alone(crossing.right) &&
                high - low >= STRAIGHT_OVERLAP
            {
                let y = ((low + high) / 2.0).round();
                crossing.left_y = y;
                crossing.right_y = y;
            }
        }
        let start = left
            .iter()
            .map(|i| rects[*i].right())
            .fold(f64::MIN, f64::max);
        let end = right.iter().map(|i| rects[*i].x).fold(f64::MAX, f64::min);
        let left_room = crossings
            .iter()
            .map(|c| {
                self.end_lines(c.relation, c.left).width() +
                    self.reach(c.relation, c.left)
            })
            .fold(0.0, f64::max);
        let right_room = crossings
            .iter()
            .map(|c| {
                self.end_lines(c.relation, c.right).width() +
                    self.reach(c.relation, c.right)
            })
            .fold(0.0, f64::max);
        // Lanes run beyond any self-loops and their labels.
        let left_room = left_room.max(Channel::loop_room(self.scene, left));
        let zone_start = start + left_room + LANE_MARGIN;
        let zone_end = (end - right_room - LANE_MARGIN).max(zone_start);
        let mut up: Vec<&Crossing> =
            crossings.iter().filter(|c| c.right_y < c.left_y).collect(); // bounded: relation budget.
        let mut down: Vec<&Crossing> =
            crossings.iter().filter(|c| c.right_y > c.left_y).collect(); // bounded: relation budget.
        up.sort_by(|a, b| a.left_y.total_cmp(&b.left_y));
        down.sort_by(|a, b| b.left_y.total_cmp(&a.left_y));
        let lanes = up.len() + down.len();
        let mut lane_of: Vec<(usize, f64)> = Vec::new(); // bounded: relation budget.
        for (slot, crossing) in up.iter().chain(down.iter()).enumerate() {
            let x = zone_start +
                (zone_end - zone_start) * (slot as f64 + 1.0) /
                    (lanes as f64 + 1.0);
            lane_of.push((crossing.relation, x.round()));
        }
        for crossing in &crossings {
            self.cross(
                crossing,
                lane_of
                    .iter()
                    .find(|l| l.0 == crossing.relation)
                    .map(|l| l.1),
            );
        }
    }

    /// The port height on `side_box` for one of several crossing relations.
    fn port(
        &mut self,
        relation: usize,
        side_box: usize,
        edges: &[(usize, usize, usize)],
        left: bool,
    ) -> f64 {
        let rects = &self.grid.rects;
        let mut here: Vec<(usize, usize)> = edges
            .iter()
            .filter(|e| {
                if left {
                    e.1 == side_box
                } else {
                    e.2 == side_box
                }
            })
            .map(|e| (e.0, if left { e.2 } else { e.1 }))
            .collect(); // bounded: relation budget.
        here.sort_by(|a, b| {
            rects[a.1]
                .center()
                .y
                .total_cmp(&rects[b.1].center().y)
                .then(a.0.cmp(&b.0))
        });
        // Self-loops take the top slots of a right side.
        let loops = if left { self.loops(side_box) } else { 0 };
        if left {
            self.right_ports[side_box] = here.len();
        }
        let slot =
            loops + here.iter().position(|h| h.0 == relation).unwrap_or(0);
        let rect = rects[side_box];
        let slots = loops + here.len();
        (rect.y + rect.height * (slot as f64 + 1.0) / (slots as f64 + 1.0))
            .round()
    }

    fn end_lines(
        &self,
        relation: usize,
        at: usize,
    ) -> &crate::layout::end_text::EndLines {
        let source = self.endpoints[relation].0 == at;
        &self.ends[relation][if source { 0 } else { 1 }]
    }

    /// The arrowhead length at the end of `relation` on box `at`.
    pub(super) fn reach(&self, relation: usize, at: usize) -> f64 {
        if self.endpoints[relation].1 == at {
            self.style(relation).1.length()
        } else {
            0.0
        }
    }

    fn cross(&mut self, crossing: &Crossing, lane: Option<f64>) {
        let rects = &self.grid.rects;
        let a = Point::new(rects[crossing.left].right(), crossing.left_y);
        let b = Point::new(rects[crossing.right].x, crossing.right_y);
        let mut points = match lane {
            Some(x) => vec![a, Point::new(x, a.y), Point::new(x, b.y), b],
            None => vec![a, b],
        };
        if !self.clear(&points, &[crossing.left, crossing.right]) {
            return;
        }
        let k = crossing.relation;
        let source_is_left = self.endpoints[k].0 == crossing.left;
        if !source_is_left {
            points.reverse();
        }
        let head = self.style(k).1;
        self.push(k, points, head);
        self.routed[k] = true;
        for (at, port, side) in [
            (crossing.left, a, Side::Right),
            (crossing.right, b, Side::Left),
        ] {
            let lines = self.end_lines(k, at).clone();
            let reach = self.reach(k, at);
            self.labels
                .extend(Label::at_end(&lines, port, side, reach, k));
        }
    }
}
