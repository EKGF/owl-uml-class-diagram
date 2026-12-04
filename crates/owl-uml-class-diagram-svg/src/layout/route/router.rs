//! The routing pass over every relation.
use crate::{
    layout::{
        Point,
        end_text::{EndLines, EndText},
        grid::Grid,
        primitives::{Head, Label, Path, Stroke},
    },
    scene::{RelationKind, Scene, Tag},
};

/// Routed paths and labels of every relation.
pub(crate) struct Router<'a> {
    pub(super) scene:       &'a Scene,
    pub(super) grid:        &'a Grid,
    pub(crate) paths:       Vec<Path>, // bounded: relation budget.
    pub(crate) labels:      Vec<Label>, // bounded: four per relation.
    pub(super) routed:      Vec<bool>, // bounded: relation budget.
    pub(super) ring_lanes:  usize,
    pub(super) ends:        Vec<[EndLines; 2]>, // bounded: relation budget.
    /// The source and target box of each relation.
    pub(super) endpoints:   Vec<(usize, usize)>, // bounded: relation budget.
    /// Lateral lines leaving each box's right side.
    pub(super) right_ports: Vec<usize>, // bounded: box budget.
}
impl<'a> Router<'a> {
    pub(crate) fn route(scene: &'a Scene, grid: &'a Grid) -> Self {
        let mut router = Self {
            scene,
            grid,
            paths: Vec::new(),
            labels: Vec::new(),
            routed: vec![false; scene.relations.len()],
            ring_lanes: 0,
            right_ports: vec![0; grid.rects.len()],
            ends: scene
                .relations
                .iter()
                .map(|r| EndText::of(r).map(|e| e.lines()))
                .collect(),
            endpoints: scene
                .relations
                .iter()
                .map(|r| {
                    (
                        scene.index(&r.source).unwrap_or(0),
                        scene.index(&r.target).unwrap_or(0),
                    )
                })
                .collect(),
        };
        router.trees();
        router.laterals();
        router.self_loops();
        router.rings();
        router
    }

    /// The line style and target head of a relation.
    pub(super) fn style(&self, relation: usize) -> (Stroke, Head) {
        let relation = &self.scene.relations[relation];
        match relation.kind {
            RelationKind::Generalization
                if relation.tags.contains(&Tag::Inferred) =>
            {
                (Stroke::Dashed, Head::Triangle)
            },
            RelationKind::Generalization => (Stroke::Solid, Head::Triangle),
            RelationKind::Association { navigable: true } => {
                (Stroke::Solid, Head::Open)
            },
            RelationKind::Association { navigable: false } => {
                (Stroke::Solid, Head::None)
            },
            RelationKind::Dependency => (Stroke::Dashed, Head::Open),
            RelationKind::Constraint => (Stroke::Dashed, Head::None),
            RelationKind::Anchor => (Stroke::Dotted, Head::None),
        }
    }

    /// Whether a polyline avoids every box but the listed ones.
    pub(super) fn clear(&self, points: &[Point], except: &[usize]) -> bool {
        points.windows(2).all(|w| {
            self.grid
                .rects
                .iter()
                .enumerate()
                .filter(|(i, _)| !except.contains(i))
                .all(|(_, r)| !r.inflated(2.0).crossed_by(w[0], w[1]))
        })
    }

    pub(super) fn push(
        &mut self,
        relation: usize,
        points: Vec<Point>,
        head: Head,
    ) {
        let (stroke, _) = self.style(relation);
        self.paths.push(Path { points, stroke, head, relation });
    }
}
