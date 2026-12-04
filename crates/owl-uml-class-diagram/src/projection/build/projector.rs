//! The projection state of one diagram and its drawing order.
use {
    crate::{
        Diagram,
        Node,
        constraint_projection,
        layout::Layout,
        projection::{NodeIndex, Note, Relation, UmlBox, UmlProjection},
        schema::SCHEMA_VERSION,
        shorthand::Shorthand,
        verbalization::Verbalization,
    },
    std::collections::{BTreeMap, BTreeSet},
};

pub(crate) struct Projector<'a> {
    pub(super) diagram:     &'a Diagram,
    pub(super) nodes:       BTreeMap<&'a str, &'a Node>, /* bounded: thirty-seven nodes. */
    pub(super) identifiers: BTreeMap<&'a str, usize>, /* bounded: thirty-seven nodes. */
    pub(super) shorthand:   Shorthand<'a>,
    pub(super) layout:      Layout<'a>,
    pub(super) visible:     BTreeSet<&'a str>, // bounded: thirty-seven nodes.
    pub(super) words:       Verbalization,
    pub(super) boxes:       Vec<UmlBox>, // bounded: thirty-seven nodes.
    pub(super) relations:   Vec<Relation>, // bounded: the drawn elements.
    pub(super) notes:       Vec<Note>,   // bounded: eight axioms.
}
impl<'a> Projector<'a> {
    pub fn new(diagram: &'a Diagram) -> Self {
        let nodes: BTreeMap<&str, &Node> = diagram
            .nodes()
            .map(|node| (node.id.as_str(), node))
            .collect(); // bounded: at most thirty-seven nodes.
        let identifiers = nodes
            .keys()
            .enumerate()
            .map(|(index, id)| (*id, index))
            .collect(); // bounded: thirty-seven nodes.
        let shorthand = Shorthand::new(diagram);
        let mut visible = shorthand.visible.clone();
        for (class, field) in constraint_projection::properties(diagram) {
            visible.insert(class.id.as_str());
            if field.object &&
                !field.prohibited() &&
                let Some(range) = field.range
            {
                visible.insert(range.id.as_str());
            }
        }
        Self {
            diagram,
            nodes,
            identifiers,
            shorthand,
            layout: Layout::new(diagram),
            visible,
            words: Verbalization::default(),
            boxes: Vec::new(),
            relations: Vec::new(),
            notes: Vec::new(),
        }
    }

    pub fn project(mut self) -> UmlProjection {
        let nodes: Vec<_> = self.nodes.values().copied().collect(); // bounded: thirty-seven nodes.
        for node in &nodes {
            if self.visible.contains(node.id.as_str()) {
                self.node(node);
            }
        }
        self.placeholder();
        self.associations();
        self.restrictions();
        self.generalizations();
        self.remaining_facts();
        self.notes();
        UmlProjection {
            schema:      SCHEMA_VERSION,
            focus:       self.id(&self.diagram.focus),
            hierarchy:   self.layout.has_hierarchy(),
            nodes:       nodes.into_iter().cloned().collect(), /* bounded: thirty-seven nodes. */
            boxes:       self.boxes,
            relations:   self.relations,
            notes:       self.notes,
            description: self.words.into_sentences(),
        }
    }

    pub(super) fn id(&self, node: &Node) -> NodeIndex {
        NodeIndex(self.identifiers[node.id.as_str()])
    }
}
