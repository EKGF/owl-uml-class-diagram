//! The projection rows and lines of one restriction notation.
use {
    super::notation::Notation,
    crate::{
        Node,
        layout::Layout,
        projection::{Association, ClassConstraint, Member, NodeIndex},
        verbalization::{Qualifiers, Verbalization},
    },
    std::collections::BTreeMap,
};

impl<'a> Notation<'a> {
    /// A diagram box this notation needs beside the restricted class.
    pub fn target(&self) -> Option<&'a Node> {
        match self {
            Self::Association { target, .. } => Some(*target),
            _ => None,
        }
    }

    /// Add the sentence describing this notation on `class`.
    pub fn describe(&self, class: &Node, words: &mut Verbalization) {
        match self {
            Self::Hidden => {},
            Self::Member { name, types, multiplicity, tags, .. } => {
                let types: Vec<String> =
                    types.iter().map(|t| t.type_label()).collect(); // bounded: four ranges.
                words.attribute(
                    class,
                    name,
                    &types.join(" and "),
                    &Qualifiers {
                        multiplicity: multiplicity.map(|m| m.to_string()),
                        tags,
                    },
                );
            },
            Self::Association {
                property,
                target,
                multiplicity,
                tags,
                reversed,
            } => {
                let qualifiers = Qualifiers {
                    multiplicity: multiplicity.map(|m| m.to_string()),
                    tags,
                };
                if *reversed {
                    words.association(
                        target,
                        class,
                        &property.label,
                        &qualifiers,
                    );
                } else {
                    words.association(
                        class,
                        target,
                        &property.label,
                        &qualifiers,
                    );
                }
            },
            Self::Prohibition { property, filler } => {
                words.constraint(
                    class,
                    &Prohibition::new(property, *filler).text(),
                );
            },
        }
    }

    /// A class-compartment attribute row.
    pub fn member(&self, ids: &BTreeMap<&str, usize>) -> Option<Member> {
        let Self::Member { name, property, types, multiplicity, tags } = self
        else {
            return None;
        };
        Some(Member {
            name:         name.clone(),
            types:        types.iter().map(|t| t.type_label()).collect(), /* bounded: four ranges. */
            multiplicity: multiplicity.map(|m| m.to_string()),
            tags:         tags.clone(),
            link:         Some(NodeIndex(ids[property.id.as_str()])),
        })
    }

    /// A class-constraint row stating a prohibition.
    pub fn constraint(
        &self,
        ids: &BTreeMap<&str, usize>,
    ) -> Option<ClassConstraint> {
        let Self::Prohibition { property, filler } = self else {
            return None;
        };
        Some(Prohibition::new(property, *filler).row(ids))
    }

    /// An association from the restricted class.
    pub fn association(
        &self,
        class: &Node,
        ids: &BTreeMap<&str, usize>,
        layout: &Layout<'_>,
    ) -> Option<Association> {
        let Self::Association {
            property,
            target,
            multiplicity,
            tags,
            reversed,
        } = self
        else {
            return None;
        };
        let multiplicity = multiplicity.map(|m| m.to_string());
        let index = |node: &Node| NodeIndex(ids[node.id.as_str()]);
        Some(
            if *reversed {
                // Each value of the class is reached from 1..* filler values:
                // the count belongs at the filler's end of the association.
                Association {
                    from:                index(target),
                    to:                  index(class),
                    property:            index(property),
                    source_multiplicity: multiplicity,
                    target_multiplicity: None,
                    tags:                tags.clone(),
                    placement:           layout
                        .association(&target.id, &class.id),
                }
            } else {
                Association {
                    from:                index(class),
                    to:                  index(target),
                    property:            index(property),
                    source_multiplicity: None,
                    target_multiplicity: multiplicity,
                    tags:                tags.clone(),
                    placement:           layout
                        .association(&class.id, &target.id),
                }
            },
        )
    }
}
/// A prohibited property, optionally only within a named filler.
pub(crate) struct Prohibition<'a> {
    property: &'a Node,
    filler:   Option<&'a Node>,
}
impl<'a> Prohibition<'a> {
    pub fn new(property: &'a Node, filler: Option<&'a Node>) -> Self {
        Self { property, filler }
    }

    /// The constraint text, `no p` or `no p in C`.
    pub fn text(&self) -> String {
        match self.filler {
            Some(filler) => {
                format!(
                    "no {} in {}",
                    self.property.label,
                    filler.type_label()
                )
            },
            None => format!("no {}", self.property.label),
        }
    }

    /// The class constraint row after the attributes.
    pub fn row(&self, ids: &BTreeMap<&str, usize>) -> ClassConstraint {
        ClassConstraint {
            text: self.text(),
            link: NodeIndex(ids[self.property.id.as_str()]),
        }
    }
}
