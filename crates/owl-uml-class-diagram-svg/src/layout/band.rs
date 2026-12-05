//! The deterministic band of every box around the focus.
use crate::scene::{RelationKind, Scene};

/// A horizontal row of the band layout, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Row {
    Top2,
    Top,
    Middle,
    Bottom,
    Bottom2,
}
impl Row {
    fn above(self) -> Row {
        match self {
            Row::Top2 | Row::Top => Row::Top2,
            Row::Middle => Row::Top,
            Row::Bottom => Row::Middle,
            Row::Bottom2 => Row::Bottom,
        }
    }

    fn below(self) -> Row {
        match self {
            Row::Top2 => Row::Top,
            Row::Top => Row::Middle,
            Row::Middle => Row::Bottom,
            Row::Bottom | Row::Bottom2 => Row::Bottom2,
        }
    }
}

/// A column of the middle row, left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Column {
    Left2,
    Left,
    Focus,
    Right,
    Right2,
}
impl Column {
    pub(crate) const ALL: [Column; 5] = [
        Column::Left2,
        Column::Left,
        Column::Focus,
        Column::Right,
        Column::Right2,
    ];

    fn outward(self) -> Column {
        match self {
            Column::Left2 | Column::Left => Column::Left2,
            Column::Right2 | Column::Right => Column::Right2,
            Column::Focus => Column::Focus,
        }
    }
}

/// Where a box sits: a middle-row column, or another row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Band {
    Middle(Column),
    Row(Row),
}
impl Band {
    pub(crate) fn row(self) -> Row {
        match self {
            Band::Middle(_) => Row::Middle,
            Band::Row(row) => row,
        }
    }

    /// Bands of every box: superclasses above, subclasses below, other
    /// relations to the left and right, balanced by measured height.
    pub(crate) fn assign(scene: &Scene, heights: &[f64]) -> Vec<Band> {
        let mut bands: Vec<Option<Band>> = vec![None; scene.boxes.len()]; // bounded: box budget.
        bands[0] = Some(Band::Middle(Column::Focus));
        let mut sides = Sides::default();
        loop {
            let mut changed = false;
            // Hierarchy must claim its endpoints before an association can
            // place the same class beside the focus.
            for relation in scene
                .relations
                .iter()
                .filter(|relation| {
                    relation.kind == RelationKind::Generalization
                })
                .chain(scene.relations.iter().filter(|relation| {
                    relation.kind != RelationKind::Generalization
                }))
            {
                let (Some(s), Some(t)) = (
                    scene.index(&relation.source),
                    scene.index(&relation.target),
                ) else {
                    continue;
                };
                let generalization =
                    relation.kind == RelationKind::Generalization;
                let (anchor, other, other_is_parent) =
                    match (bands[s], bands[t]) {
                        (Some(a), None) => (a, t, true),
                        (None, Some(a)) => (a, s, false),
                        _ => continue,
                    };
                let band = if generalization {
                    Self::hierarchy(
                        anchor,
                        other_is_parent,
                        &mut sides,
                        heights[other],
                    )
                } else {
                    Self::beside(anchor, &mut sides, heights[other])
                };
                bands[other] = Some(band);
                changed = true;
            }
            if changed {
                continue;
            }
            // A box unrelated to anything placed starts a group of its own
            // beside the focus; its relations then follow it.
            match bands.iter().position(Option::is_none) {
                Some(index) => {
                    bands[index] = Some(Band::Middle(
                        sides.next(Column::Focus, heights[index]),
                    ))
                },
                None => break,
            }
        }
        bands
            .into_iter()
            .enumerate()
            .map(|(index, band)| {
                band.unwrap_or_else(|| {
                    Band::Middle(sides.next(Column::Focus, heights[index]))
                })
            })
            .collect()
    }

    fn hierarchy(
        anchor: Band,
        parent: bool,
        sides: &mut Sides,
        height: f64,
    ) -> Band {
        match (anchor, parent) {
            (Band::Middle(Column::Focus), true) => Band::Row(Row::Top),
            (Band::Middle(Column::Focus), false) => Band::Row(Row::Bottom),
            (Band::Middle(column), true) => Band::Middle(column.outward()),
            (Band::Middle(column), false) => Band::Middle(column.outward()),
            (Band::Row(Row::Top), false) => {
                Band::Middle(sides.next(Column::Focus, height))
            },
            (Band::Row(Row::Bottom), true) => {
                Band::Middle(sides.next(Column::Focus, height))
            },
            (Band::Row(row), true) => Band::Row(row.above()),
            (Band::Row(row), false) => Band::Row(row.below()),
        }
    }

    fn beside(anchor: Band, sides: &mut Sides, height: f64) -> Band {
        match anchor {
            Band::Middle(column) => Band::Middle(sides.next(column, height)),
            Band::Row(row) => Band::Row(row),
        }
    }
}

/// The running heights of the left and right columns, for balance.
#[derive(Default)]
struct Sides {
    left:  f64,
    right: f64,
}
impl Sides {
    fn next(&mut self, anchor: Column, height: f64) -> Column {
        match anchor {
            Column::Focus => {
                if self.right <= self.left {
                    self.right += height;
                    Column::Right
                } else {
                    self.left += height;
                    Column::Left
                }
            },
            column => column.outward(),
        }
    }
}
