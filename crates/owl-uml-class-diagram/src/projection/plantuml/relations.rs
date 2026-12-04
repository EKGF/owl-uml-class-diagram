//! Association, generalization, constraint and fact lines.
use {
    super::{
        boxes::tags,
        writer::{NODE_LINK, Writer, arrow, id},
    },
    crate::{
        escape::Escaped,
        projection::{
            Association,
            Bidirectional,
            ConstraintKind,
            Generalization,
            Relation,
        },
    },
};

impl Writer<'_> {
    pub(super) fn relation(&mut self, relation: &Relation) {
        let line = match relation {
            Relation::AnyDomain { property, target } => {
                format!(
                    "unknownDomain ..> {} [[{NODE_LINK}{}]] : {}\n",
                    id(*target),
                    property.0,
                    Escaped::wrapped(&self.projection.node(*property).label)
                )
            },
            Relation::Association(association) => self.association(association),
            Relation::Bidirectional(link) => self.bidirectional(link),
            Relation::Generalization(generalization) => {
                Self::generalization(generalization)
            },
            Relation::Constraint { first, second, kind, placement } => {
                let text = match kind {
                    ConstraintKind::Disjoint => "{disjoint}".to_owned(),
                    ConstraintKind::Equivalent => {
                        Escaped::inline("«equivalent»").to_string()
                    },
                };
                format!(
                    "{} {} {} : {text}\n",
                    id(*first),
                    arrow(*placement, "", true),
                    id(*second)
                )
            },
            Relation::Fact { from, to, label, placement } => {
                format!(
                    "{} {} {} : {}\n",
                    id(*from),
                    arrow(*placement, ">", false),
                    id(*to),
                    Escaped::wrapped(label)
                )
            },
        };
        self.output.push_str(&line);
    }

    fn association(&self, association: &Association) -> String {
        let end = |multiplicity: &Option<String>| {
            multiplicity
                .as_ref()
                .map(|m| format!("\"{m}\" "))
                .unwrap_or_default()
        };
        let label = format!(
            "{}{}",
            Escaped::wrapped(&self.projection.node(association.property).label),
            if association.tags.is_empty() {
                String::new()
            } else {
                format!("\\n{}", tags(&association.tags))
            },
        );
        format!(
            "{} {}{} {}{} [[{NODE_LINK}{}]] : {label}\n",
            id(association.from),
            end(&association.source_multiplicity),
            arrow(association.placement, ">", false),
            end(&association.target_multiplicity),
            id(association.to),
            association.property.0,
        )
    }

    fn bidirectional(&self, link: &Bidirectional) -> String {
        format!(
            "{} \"{}\" {} \"{}{}\" {} [[{NODE_LINK}{}]]{}\n",
            id(link.from),
            Escaped::wrapped(&self.projection.node(link.inverse).label),
            arrow(link.placement, "", false),
            Escaped::wrapped(&self.projection.node(link.property).label),
            link.target_multiplicity
                .as_ref()
                .map(|m| format!("\\n{m}"))
                .unwrap_or_default(),
            id(link.to),
            link.property.0,
            if link.tags.is_empty() {
                String::new()
            } else {
                format!(" : {}", tags(&link.tags))
            },
        )
    }

    fn generalization(generalization: &Generalization) -> String {
        let mut labels: Vec<&str> =
            generalization.tags.iter().map(String::as_str).collect(); // bounded: two constraints and inference origin.
        if generalization.inferred {
            labels.push("inferred");
        }
        format!(
            "{} {} {}{}\n",
            id(generalization.child),
            arrow(
                generalization.placement,
                "|>",
                generalization.inferred
            ),
            id(generalization.parent),
            if labels.is_empty() {
                String::new()
            } else {
                format!(" : {{{}}}", labels.join(", "))
            }
        )
    }
}
