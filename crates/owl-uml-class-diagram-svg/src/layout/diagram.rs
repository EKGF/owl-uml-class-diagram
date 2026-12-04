//! The complete layout of one scene.
use {
    super::{
        Content,
        Label,
        Path,
        Point,
        Rect,
        band::Band,
        grid::Grid,
        route::Router,
    },
    crate::scene::Scene,
};

const MARGIN: f64 = 12.0;

/// Positioned boxes, routed lines and placed labels, with the origin at the
/// top-left corner of the drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub(crate) contents: Vec<Content>,
    pub(crate) rects:    Vec<Rect>,
    pub(crate) paths:    Vec<Path>,
    pub(crate) labels:   Vec<Label>,
    pub(crate) size:     (f64, f64),
}
impl Layout {
    /// Lays out every box and relation of `scene`.
    pub fn of(scene: &Scene) -> Self {
        let contents: Vec<Content> = scene
            .boxes
            .iter()
            .enumerate()
            .map(|(i, b)| Content::measure(b, i == 0))
            .collect(); // bounded: box budget.
        let heights: Vec<f64> = contents.iter().map(|c| c.height).collect(); // bounded: box budget.
        let bands = Band::assign(scene, &heights);
        let sizes: Vec<(f64, f64)> =
            contents.iter().map(|c| (c.width, c.height)).collect(); // bounded: box budget.
        let grid = Grid::place(scene, &sizes, bands);
        let router = Router::route(scene, &grid);
        let mut layout = Self {
            contents,
            rects: grid.rects.clone(),
            paths: router.paths,
            labels: router.labels,
            size: (0.0, 0.0),
        };
        layout.normalize();
        layout
    }

    /// Moves the drawing so its bounds start at the margin.
    fn normalize(&mut self) {
        let mut bounds = self.rects[0];
        for rect in self
            .rects
            .iter()
            .chain(self.labels.iter().map(|l| &l.bounds))
        {
            bounds = bounds.union(rect);
        }
        for point in self.paths.iter().flat_map(|p| &p.points) {
            bounds = bounds.union(&Rect::new(point.x, point.y, 0.0, 0.0));
        }
        let (dx, dy) = (
            (MARGIN - bounds.x).round(),
            (MARGIN - bounds.y).round(),
        );
        for rect in &mut self.rects {
            *rect = rect.translated(dx, dy);
        }
        for label in &mut self.labels {
            label.bounds = label.bounds.translated(dx, dy);
            label.anchor = label.anchor.shifted(dx, dy);
        }
        for point in self.paths.iter_mut().flat_map(|p| &mut p.points) {
            *point = point.shifted(dx, dy);
        }
        self.size = (
            (bounds.width + 2.0 * MARGIN).ceil(),
            (bounds.height + 2.0 * MARGIN).ceil(),
        );
    }

    /// The box rectangles, focus first, in scene order.
    pub fn boxes(&self) -> &[Rect] { &self.rects }

    /// The bounds of every label.
    pub fn label_bounds(&self) -> impl Iterator<Item = Rect> + '_ {
        self.labels.iter().map(|l| l.bounds)
    }

    /// Every line segment, as start and end point.
    pub fn segments(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.paths.iter().flat_map(Path::segments)
    }

    /// Every routed line as the index of the relation it draws and its
    /// points. A relation may be drawn by several lines, such as a shared
    /// generalization trunk.
    pub fn routes(&self) -> impl Iterator<Item = (usize, &[Point])> + '_ {
        self.paths.iter().map(|p| (p.relation, p.points.as_slice()))
    }

    /// The drawing area, from the origin.
    pub fn view_box(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
}
