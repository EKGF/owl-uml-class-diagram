//! Class boxes, element rectangles and notes.
use {
    super::writer::{NODE_LINK, Writer, id},
    crate::{
        Node,
        escape::Escaped,
        projection::{ClassBox, ClassConstraint, Member, Note, UmlBox},
    },
};

impl Writer<'_> {
    pub(super) fn uml_box(&mut self, drawn: &UmlBox) {
        match drawn {
            UmlBox::Class(class) => self.class(class),
            UmlBox::Element(index) => {
                let node = self.projection.node(*index);
                self.output.push_str(&format!(
                    "rectangle \"<<{}>>\\n{}\" as {} [[{NODE_LINK}{}]] {}\n",
                    Escaped::inline(&node.kind.to_string()),
                    Escaped::wrapped(&node.label),
                    id(*index),
                    index.0,
                    self.color(node)
                ));
            },
        }
    }

    fn color(&self, node: &Node) -> &'static str {
        if node.id == self.projection.node(self.projection.focus).id {
            "#E9EDFF"
        } else if node.kind.is_property() {
            "#FFF5E9"
        } else {
            "#FFFFFF"
        }
    }

    fn class(&mut self, class: &ClassBox) {
        let node = self.projection.node(class.node);
        let stereotype = class
            .stereotype
            .map(|s| format!(" <<{}>>", s.name()))
            .unwrap_or_default();
        self.output.push_str(&format!(
            "class \"{}\" as {}{stereotype} [[{NODE_LINK}{}]] {} {{\n",
            Self::name(node),
            id(class.node),
            class.node.0,
            self.color(node)
        ));
        for member in &class.members {
            self.member(member);
        }
        // Constraint rows follow the attributes. A PlantUML separator would
        // be emitted inside the preceding member's link and break hit regions.
        for constraint in &class.constraints {
            self.constraint(constraint);
        }
        self.output.push_str("}\n");
    }

    /// The label, and the vocabulary under a name another box shares.
    fn name(node: &Node) -> String {
        match &node.from {
            Some(from) => {
                format!(
                    "{}\\n{}",
                    Escaped::wrapped(&node.label),
                    Escaped::inline(&format!("(from {from})"))
                )
            },
            None => Escaped::wrapped(&node.label).to_string(),
        }
    }

    fn member(&mut self, member: &Member) {
        let mut line = format!("  {{field}} {}", Escaped::inline(&member.name));
        if !member.types.is_empty() {
            line.push_str(&format!(
                " : {}",
                Escaped::inline(&member.types.join(" and "))
            ));
        }
        if let Some(multiplicity) = &member.multiplicity {
            line.push_str(&format!(" [{multiplicity}]"));
        }
        if !member.tags.is_empty() {
            line.push_str(&format!(" {}", tags(&member.tags)));
        }
        if let Some(link) = member.link {
            line.push_str(&format!(" [[[{NODE_LINK}{}]]]", link.0));
        }
        line.push('\n');
        self.output.push_str(&line);
    }

    fn constraint(&mut self, constraint: &ClassConstraint) {
        self.output.push_str(&format!(
            "  {{field}} {{{}}} [[[{NODE_LINK}{}]]]\n",
            Escaped::inline(&constraint.text),
            constraint.link.0
        ));
    }

    pub(super) fn any_domain(&mut self) {
        self.output.push_str(&format!(
            "class \"{}\" as unknownDomain #white;line:gray;line.dotted\n",
            Escaped::inline("«any»")
        ));
    }

    pub(super) fn note(&mut self, index: usize, note: &Note) {
        self.output.push_str(&format!(
            "note \"{}\" as N{index}\nN{index} .. {}\n",
            Escaped::paragraph(&note.text),
            id(note.class)
        ));
    }
}
/// `{a, b}` with each tag escaped.
pub(super) fn tags(tags: &[String]) -> String {
    let escaped: Vec<String> = tags
        .iter()
        .map(|tag| Escaped::inline(tag).to_string())
        .collect(); // bounded: five qualifiers.
    format!("{{{}}}", escaped.join(", "))
}
