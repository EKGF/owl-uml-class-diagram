//! Generalization trees between adjacent rows, sharing one triangle.
use {
    super::Router,
    crate::{
        layout::{
            Point,
            band::Row,
            content::LABEL,
            primitives::{Align, Head, Label},
        },
        scene::{RelationKind, Tag},
    },
};

const STRAIGHT_OVERLAP: f64 = 30.0;
const FIRST_LANE: f64 = 20.0;
const LANE: f64 = 10.0;
const TAGS: f64 = 16.0;

/// The generalizations from children in one row to one parent above.
struct Group {
    parent:    usize,
    relations: Vec<usize>, // bounded: relation budget.
}

impl Router<'_> {
    pub(super) fn trees(&mut self) {
        for upper in [Row::Top2, Row::Top, Row::Middle, Row::Bottom] {
            let groups = self.groups(upper);
            if groups.is_empty() {
                continue;
            }
            let (_, gap_top) = self.grid.extent(upper);
            let tagged = groups.iter().any(|g| !self.tags(g).is_empty());
            for (lane, group) in groups.iter().enumerate() {
                let bus = gap_top +
                    FIRST_LANE +
                    if tagged { TAGS } else { 0.0 } +
                    lane as f64 * LANE;
                self.tree(group, bus);
            }
        }
    }

    fn groups(&self, upper: Row) -> Vec<Group> {
        let mut groups: Vec<Group> = Vec::new(); // bounded: relation budget.
        for (k, relation) in self.scene.relations.iter().enumerate() {
            let (child, parent) = self.endpoints[k];
            if relation.kind != RelationKind::Generalization ||
                self.grid.bands[parent].row() != upper ||
                !Self::directly_below(self.grid.bands[child].row(), upper)
            {
                continue;
            }
            match groups.iter_mut().find(|g| g.parent == parent) {
                Some(group) => group.relations.push(k),
                None => groups.push(Group { parent, relations: vec![k] }),
            }
        }
        let rects = &self.grid.rects;
        groups.sort_by(|a, b| rects[a.parent].x.total_cmp(&rects[b.parent].x));
        groups
    }

    fn directly_below(child: Row, upper: Row) -> bool {
        matches!(
            (upper, child),
            (Row::Top2, Row::Top) |
                (Row::Top, Row::Middle) |
                (Row::Middle, Row::Bottom) |
                (Row::Bottom, Row::Bottom2)
        )
    }

    fn tags(&self, group: &Group) -> Vec<Tag> {
        let mut tags: Vec<Tag> = Vec::new(); // bounded: tags per relation.
        for k in &group.relations {
            for tag in &self.scene.relations[*k].tags {
                if !tags.contains(tag) {
                    tags.push(tag.clone());
                }
            }
        }
        tags
    }

    fn tree(&mut self, group: &Group, bus: f64) {
        let parent = self.grid.rects[group.parent];
        let tip = parent.center().x;
        if let [only] = group.relations[..] {
            let child = self.grid.rects[self.endpoints[only].0];
            let low = parent.x.max(child.x);
            let high = parent.right().min(child.right());
            if high - low >= STRAIGHT_OVERLAP {
                let x = tip.clamp(low + 10.0, high - 10.0);
                let points = vec![
                    Point::new(x, child.y),
                    Point::new(x, parent.bottom()),
                ];
                if self.clear(&points, &[group.parent, self.endpoints[only].0])
                {
                    self.push(only, points, Head::Triangle);
                    self.routed[only] = true;
                    self.group_tags(group, Point::new(x, parent.bottom()));
                }
                return;
            }
        }
        let mut drawn = false;
        let mut first = None;
        for k in &group.relations {
            let child_index = self.endpoints[*k].0;
            let child = self.grid.rects[child_index];
            let x = self.child_port(child_index, group.parent);
            let points = vec![
                Point::new(x, child.y),
                Point::new(x, bus),
                Point::new(tip, bus),
            ];
            if self.clear(&points, &[child_index]) {
                self.push(*k, points, Head::None);
                self.routed[*k] = true;
                first.get_or_insert(*k);
                drawn = true;
            }
        }
        if let (true, Some(k)) = (drawn, first) {
            let trunk =
                vec![Point::new(tip, bus), Point::new(tip, parent.bottom())];
            self.push(k, trunk, Head::Triangle);
            self.group_tags(group, Point::new(tip, parent.bottom()));
        }
    }

    /// Where a child leaves upwards, spread across its top for several parents.
    fn child_port(&self, child: usize, parent: usize) -> f64 {
        let rects = &self.grid.rects;
        let mut parents: Vec<usize> = self
            .scene
            .relations
            .iter()
            .enumerate()
            .filter(|(k, r)| {
                r.kind == RelationKind::Generalization &&
                    self.endpoints[*k].0 == child &&
                    Self::directly_below(
                        self.grid.bands[child].row(),
                        self.grid.bands[self.endpoints[*k].1].row(),
                    )
            })
            .map(|(k, _)| self.endpoints[k].1)
            .collect(); // bounded: relation budget.
        parents.sort_by(|a, b| rects[*a].x.total_cmp(&rects[*b].x));
        parents.dedup();
        let slot = parents.iter().position(|p| *p == parent).unwrap_or(0);
        let rect = rects[child];
        rect.x + rect.width * (slot as f64 + 1.0) / (parents.len() as f64 + 1.0)
    }

    fn group_tags(&mut self, group: &Group, tip: Point) {
        let text = Tag::group(&self.tags(group));
        if text.is_empty() {
            return;
        }
        let relation = group.relations[0];
        let end = self.ends[relation][1].clone();
        let anchor = Point::new(
            tip.x + 10.0,
            tip.y + Head::Triangle.length() + LABEL.ascent(),
        );
        self.labels.push(Label::new(
            vec![text],
            anchor,
            Align::Start,
            &end,
            relation,
        ));
    }
}
