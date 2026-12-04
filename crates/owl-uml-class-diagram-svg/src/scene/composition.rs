//! The bounded set of boxes and relations around one focus class.
use {
    super::{BoxId, ClassBox, Relation},
    crate::Error,
};

/// At most this many boxes are drawn.
pub const BOX_LIMIT: usize = 48;
/// At most this many relations are drawn.
pub const RELATION_LIMIT: usize = 64;
const ROW_LIMIT: usize = 64;
const TEXT_LIMIT: usize = 1024;

/// What to draw: the focus box, its neighbours and their relations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    pub(crate) boxes:       Vec<ClassBox>,
    pub(crate) relations:   Vec<Relation>,
    pub(crate) limited:     bool,
    /// A description decided by the producer, replacing the derived one.
    pub(crate) description: Option<String>,
}
impl Scene {
    /// A scene of the focus box alone.
    pub fn new(focus: ClassBox) -> Result<Self, Error> {
        Self::check_box(&focus)?;
        Ok(Self {
            boxes:       vec![focus],
            relations:   Vec::new(),
            limited:     false,
            description: None,
        })
    }

    /// The focus box.
    pub fn focus(&self) -> &ClassBox { &self.boxes[0] }

    /// Every box, focus first, in insertion order.
    pub fn boxes(&self) -> &[ClassBox] { &self.boxes }

    /// Every relation in insertion order.
    pub fn relations(&self) -> &[Relation] { &self.relations }

    /// Whether facts beyond the budget were omitted.
    pub fn limited(&self) -> bool { self.limited }

    /// Marks the scene as a bounded excerpt.
    pub fn mark_limited(&mut self) { self.limited = true; }

    /// Adds a box; a box with a known identity is rejected.
    pub fn add_box(&mut self, class_box: ClassBox) -> Result<(), Error> {
        Self::check_box(&class_box)?;
        if self.find(&class_box.id).is_some() {
            return Err(Error::DuplicateBox(class_box.id.to_string()));
        }
        if self.boxes.len() >= BOX_LIMIT {
            return Err(Error::Budget { what: "box" });
        }
        self.boxes.push(class_box);
        Ok(())
    }

    /// Adds a relation between two known, distinct boxes.
    pub fn add_relation(&mut self, relation: Relation) -> Result<(), Error> {
        for end in [&relation.source, &relation.target] {
            if self.find(end).is_none() {
                return Err(Error::UnknownBox(end.to_string()));
            }
        }
        if relation.source == relation.target {
            return Err(Error::SelfRelation(relation.source.to_string()));
        }
        if self.relations.len() >= RELATION_LIMIT {
            return Err(Error::Budget { what: "relation" });
        }
        let texts = [
            relation.caption.as_deref(),
            relation.source_end.role.as_deref(),
            relation.target_end.role.as_deref(),
        ];
        if texts.into_iter().flatten().any(|t| t.len() > TEXT_LIMIT) {
            return Err(Error::Budget { what: "label text" });
        }
        self.relations.push(relation);
        Ok(())
    }

    /// The box with identity `id`.
    pub fn find(&self, id: &BoxId) -> Option<&ClassBox> {
        self.boxes.iter().find(|b| &b.id == id)
    }

    /// The index of the box with identity `id`.
    pub(crate) fn index(&self, id: &BoxId) -> Option<usize> {
        self.boxes.iter().position(|b| &b.id == id)
    }

    fn check_box(class_box: &ClassBox) -> Result<(), Error> {
        if class_box.members.len() + class_box.constraints.len() > ROW_LIMIT {
            return Err(Error::Budget { what: "member row" });
        }
        let long_member = class_box
            .members
            .iter()
            .any(|m| m.text().len() > TEXT_LIMIT);
        if class_box.name.len() > TEXT_LIMIT || long_member {
            return Err(Error::Budget { what: "box text" });
        }
        Ok(())
    }
}
