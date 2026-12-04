//! Class boxes, their stereotypes and compartments.
use {
    super::projector::Projector,
    crate::{
        Node,
        NodeKind,
        constraint_projection,
        projection::{ClassBox, Member, Stereotype, UmlBox},
        verbalization::Qualifiers,
    },
};

impl<'a> Projector<'a> {
    pub(super) fn node(&mut self, node: &'a Node) {
        let owns_attributes = self
            .shorthand
            .attributes
            .iter()
            .any(|a| a.domain.id == node.id);
        if node.kind.is_class_like() || owns_attributes {
            let stereotype = self.stereotype(node);
            self.words.class(node, stereotype.map(Stereotype::name));
            let mut class = ClassBox {
                node: self.id(node),
                stereotype,
                members: Vec::new(),
                constraints: Vec::new(),
            };
            self.members(node, &mut class);
            self.boxes.push(UmlBox::Class(class));
        } else {
            self.words.element(node);
            self.boxes.push(UmlBox::Element(self.id(node)));
        }
    }

    /// Only discriminating stereotypes: a declared OWL class has none.
    fn stereotype(&self, node: &Node) -> Option<Stereotype> {
        if self.enumeration(node).is_some() {
            Some(Stereotype::Enumeration)
        } else if node.metaclass().is_some() {
            Some(Stereotype::Metaclass)
        } else if node.datatype {
            Some(Stereotype::Datatype)
        } else if node.kind == NodeKind::Resource {
            Some(Stereotype::External)
        } else {
            None
        }
    }

    fn enumeration(&self, node: &Node) -> Option<&'a [Node]> {
        self.shorthand
            .plan
            .enumerations
            .iter()
            .find(|e| e.class.id == node.id)
            .map(|e| e.literals)
    }

    fn members(&mut self, node: &'a Node, class: &mut ClassBox) {
        for literal in self.enumeration(node).unwrap_or_default() {
            self.words.literal(node, literal);
            class.members.push(Member {
                name:         literal.label.clone(),
                types:        Vec::new(),
                multiplicity: None,
                tags:         Vec::new(),
                link:         None,
            });
        }
        for attribute in self.shorthand.attributes.iter().filter(|a| {
            a.domain.id == node.id &&
                !self.shorthand.supersedes(&node.id, &a.node.id, "") &&
                !constraint_projection::constrained(
                    self.diagram,
                    &node.id,
                    &a.node.id,
                )
        }) {
            let types: Vec<String> =
                attribute.types.iter().map(|t| t.label.clone()).collect(); // bounded: eighteen retained facts.
            self.words.attribute(
                node,
                &attribute.node.label,
                &types.join(" and "),
                &Qualifiers { multiplicity: None, tags: &[] },
            );
            class.members.push(Member {
                name: attribute.node.label.clone(),
                types,
                multiplicity: None,
                tags: Vec::new(),
                link: Some(self.id(attribute.node)),
            });
        }
        for (_, notation) in self
            .shorthand
            .restrictions
            .iter()
            .chain(&self.shorthand.neighbours)
            .filter(|(r, _)| r.class.id == node.id)
        {
            notation.describe(node, &mut self.words);
            class.members.extend(notation.member(&self.identifiers));
            class
                .constraints
                .extend(notation.constraint(&self.identifiers));
        }
        constraint_projection::members(
            &mut class.members,
            &mut class.constraints,
            node,
            self.diagram,
            &self.identifiers,
            &mut self.words,
        );
    }
}
