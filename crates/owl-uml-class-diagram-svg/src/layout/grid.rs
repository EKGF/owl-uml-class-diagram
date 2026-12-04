//! Box positions of the band layout.
use {
    super::{
        Rect,
        band::{Band, Column, Row},
        channel::Channel,
    },
    crate::scene::{RelationKind, Scene},
};

const STACK_GAP: f64 = 24.0;
const ROW_GAP: f64 = 44.0;
const BUS_LANE: f64 = 10.0;
const TAG_SPACE: f64 = 16.0;

/// Placed boxes, and the rows and columns they were placed in.
pub(crate) struct Grid {
    pub(crate) bands:   Vec<Band>,
    pub(crate) rects:   Vec<Rect>,
    /// Non-empty middle columns, left to right, each top to bottom.
    pub(crate) columns: Vec<Vec<usize>>,
    /// Non-empty other rows, each left to right.
    pub(crate) rows:    Vec<(Row, Vec<usize>)>,
}
impl Grid {
    pub(crate) fn place(
        scene: &Scene,
        sizes: &[(f64, f64)],
        bands: Vec<Band>,
    ) -> Self {
        let mut grid = Self {
            rects: sizes
                .iter()
                .map(|(w, h)| Rect::new(0.0, 0.0, *w, *h))
                .collect(),
            columns: Column::ALL
                .iter()
                .map(|c| Self::members(&bands, Band::Middle(*c)))
                .filter(|m| !m.is_empty())
                .collect(),
            rows: Vec::new(),
            bands,
        };
        grid.place_middle(scene);
        for (row, inner) in [
            (Row::Top, Row::Middle),
            (Row::Top2, Row::Top),
            (Row::Bottom, Row::Middle),
            (Row::Bottom2, Row::Bottom),
        ] {
            grid.place_row(scene, row, inner);
        }
        grid
    }

    fn members(bands: &[Band], band: Band) -> Vec<usize> {
        (0..bands.len()).filter(|i| bands[*i] == band).collect()
    }

    fn place_middle(&mut self, scene: &Scene) {
        let order: Vec<Vec<usize>> = self.columns.clone(); // bounded: box budget.
        let channels: Vec<Channel> = (1..order.len())
            .map(|g| Channel::between(scene, &order[g - 1], &order[g]))
            .collect(); // bounded: five columns.
        for channel in &channels {
            channel.grow(&mut self.rects);
        }
        let focus = order.iter().position(|c| c.contains(&0)).unwrap_or(0);
        let widths: Vec<f64> = order
            .iter()
            .map(|c| c.iter().map(|i| self.rects[*i].width).fold(0.0, f64::max))
            .collect(); // bounded: five columns.
        let mut lefts = vec![0.0; order.len()];
        lefts[focus] = -widths[focus] / 2.0;
        for c in focus + 1..order.len() {
            lefts[c] = lefts[c - 1] + widths[c - 1] + channels[c - 1].width;
        }
        for c in (0..focus).rev() {
            lefts[c] = lefts[c + 1] - channels[c].width - widths[c];
        }
        for (c, column) in order.iter().enumerate() {
            let height: f64 =
                column.iter().map(|i| self.rects[*i].height).sum::<f64>() +
                    STACK_GAP * (column.len() as f64 - 1.0);
            let mut y = -height / 2.0;
            for i in column {
                let rect = &mut self.rects[*i];
                rect.x = match c.cmp(&focus) {
                    std::cmp::Ordering::Less => {
                        lefts[c] + widths[c] - rect.width
                    },
                    std::cmp::Ordering::Equal => -rect.width / 2.0,
                    std::cmp::Ordering::Greater => lefts[c],
                };
                rect.y = y;
                y += rect.height + STACK_GAP;
            }
        }
    }

    fn place_row(&mut self, scene: &Scene, row: Row, inner: Row) {
        let members = Self::members(&self.bands, Band::Row(row));
        if members.is_empty() {
            return;
        }
        let (members, anchored) = self.order(scene, &members, row);
        self.rows.push((row, members.clone()));
        let channels: Vec<Channel> = (1..members.len())
            .map(|g| {
                Channel::between(scene, &members[g - 1..g], &members[g..=g])
            })
            .collect(); // bounded: box budget.
        for channel in &channels {
            channel.grow(&mut self.rects);
        }
        let mut x = 0.0;
        for (k, i) in members.iter().enumerate() {
            self.rects[*i].x = x;
            x +=
                self.rects[*i].width + channels.get(k).map_or(0.0, |c| c.width);
        }
        let mean = |values: &mut dyn Iterator<Item = f64>| {
            let (sum, count) =
                values.fold((0.0, 0.0), |(s, n), v| (s + v, n + 1.0));
            sum / count
        };
        let shift = if anchored.is_empty() {
            -mean(&mut members.iter().map(|i| self.rects[*i].center().x))
        } else {
            mean(&mut anchored.iter().map(|a| a.1)) -
                mean(&mut anchored.iter().map(|a| self.rects[a.0].center().x))
        };
        let gap = ROW_GAP + self.bus_space(scene, row, inner);
        let (inner_top, inner_bottom) = match self.extent(inner) {
            (top, _) if top == f64::MAX => self.extent(Row::Middle),
            extent => extent,
        };
        for i in &members {
            let rect = &mut self.rects[*i];
            rect.x += shift;
            rect.y = if row < Row::Middle {
                inner_top - gap - rect.height
            } else {
                inner_bottom + gap
            };
        }
    }

    /// The left-to-right order of a row: members related to boxes in rows
    /// already placed sorted by their mean centre, then each remaining member
    /// alternately right and left of a related member already ordered. Also
    /// returns the anchored members with their preferred centres.
    fn order(
        &self,
        scene: &Scene,
        members: &[usize],
        row: Row,
    ) -> (Vec<usize>, Vec<(usize, f64)>) {
        let mut anchored: Vec<(usize, f64)> = members
            .iter()
            .filter_map(|i| Some((*i, self.anchored_x(scene, *i, row)?)))
            .collect(); // bounded: box budget.
        anchored.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        let mut sequence: Vec<usize> = anchored.iter().map(|a| a.0).collect(); // bounded: box budget.
        let mut beside: Vec<(usize, usize, bool)> = Vec::new(); // bounded: box budget.
        let mut pending: Vec<usize> = members
            .iter()
            .copied()
            .filter(|i| !sequence.contains(i))
            .collect(); // bounded: box budget.
        while !pending.is_empty() {
            let found = pending.iter().enumerate().find_map(|(k, index)| {
                let anchor = scene.relations.iter().find_map(|r| {
                    let s = scene.index(&r.source)?;
                    let t = scene.index(&r.target)?;
                    let other = if s == *index {
                        t
                    } else if t == *index {
                        s
                    } else {
                        return None
                    };
                    sequence.contains(&other).then_some(other)
                })?;
                Some((k, *index, anchor))
            });
            let Some((k, index, anchor)) = found else {
                sequence.append(&mut pending);
                break;
            };
            pending.remove(k);
            let count = beside.iter().filter(|b| b.0 == anchor).count();
            let right = count % 2 == 0;
            let at = sequence.iter().position(|i| *i == anchor).unwrap_or(0);
            // Past the members already placed on this side of the anchor.
            let placed = beside
                .iter()
                .filter(|b| b.0 == anchor && b.2 == right)
                .count();
            let position = if right {
                at + 1 + placed
            } else {
                at - placed.min(at)
            };
            sequence.insert(position.min(sequence.len()), index);
            beside.push((anchor, index, right));
        }
        (sequence, anchored)
    }

    /// The mean centre of related boxes in rows already placed.
    fn anchored_x(&self, scene: &Scene, index: usize, row: Row) -> Option<f64> {
        let mut sum = 0.0;
        let mut count = 0.0;
        for relation in &scene.relations {
            let (Some(s), Some(t)) = (
                scene.index(&relation.source),
                scene.index(&relation.target),
            ) else {
                continue;
            };
            let other = if s == index {
                t
            } else if t == index {
                s
            } else {
                continue
            };
            let placed = match self.bands[other] {
                Band::Middle(_) => true,
                Band::Row(r) => {
                    self.rows.iter().any(|(x, _)| *x == r) && r != row
                },
            };
            if placed {
                sum += self.rects[other].center().x;
                count += 1.0;
            }
        }
        (count > 0.0).then_some(sum / count)
    }

    /// Vertical space for generalization buses between two rows.
    fn bus_space(&self, scene: &Scene, row: Row, inner: Row) -> f64 {
        let (upper, lower) = if row < inner {
            (row, inner)
        } else {
            (inner, row)
        };
        let mut parents = Vec::new(); // bounded: relation budget.
        let mut tagged = false;
        for relation in scene
            .relations
            .iter()
            .filter(|r| r.kind == RelationKind::Generalization)
        {
            let (Some(s), Some(t)) = (
                scene.index(&relation.source),
                scene.index(&relation.target),
            ) else {
                continue;
            };
            if self.bands[s].row() == lower && self.bands[t].row() == upper {
                if !parents.contains(&t) {
                    parents.push(t);
                }
                tagged |= !relation.tags.is_empty();
            }
        }
        parents.len() as f64 * BUS_LANE + if tagged { TAG_SPACE } else { 0.0 }
    }

    /// The top and bottom of a row's boxes.
    pub(crate) fn extent(&self, row: Row) -> (f64, f64) {
        let rects = self
            .bands
            .iter()
            .enumerate()
            .filter(|(i, b)| {
                b.row() == row && (row == Row::Middle || self.is_placed(*i))
            })
            .map(|(i, _)| self.rects[i]);
        rects.fold((f64::MAX, f64::MIN), |(top, bottom), r| {
            (top.min(r.y), bottom.max(r.bottom()))
        })
    }

    fn is_placed(&self, index: usize) -> bool {
        self.rows.iter().any(|(_, m)| m.contains(&index))
    }
}
