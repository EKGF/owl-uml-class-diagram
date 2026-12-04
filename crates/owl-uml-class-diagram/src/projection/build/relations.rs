//! Associations, generalizations, constraint lines and notes.
use {
    super::projector::Projector,
    crate::{
        constraint_projection,
        generalization::Generalizations,
        projection::{
            Association,
            Bidirectional,
            ConstraintKind,
            Generalization,
            Note,
            Relation,
        },
        verbalization::Qualifiers,
    },
};
const EQUIVALENT: &str = "http://www.w3.org/2002/07/owl#equivalentClass";

impl Projector<'_> {
    pub(super) fn placeholder(&mut self) {
        for property in &self.shorthand.range_only {
            self.words
                .placeholder(property.range, &property.property.label);
            self.relations.push(Relation::AnyDomain {
                property: self.id(property.property),
                target:   self.id(property.range),
            });
        }
    }

    pub(super) fn associations(&mut self) {
        let associations: Vec<_> = self
            .shorthand
            .associations
            .iter()
            .filter(|a| {
                !self.shorthand.supersedes(
                    &a.domain.id,
                    &a.node.id,
                    &a.range.id,
                )
            })
            .collect(); // bounded: the drawn associations.
        for association in &associations {
            let multiplicity = constraint_projection::association_count(
                self.diagram,
                &association.domain.id,
                &association.node.id,
                &association.range.id,
            );
            let (from, to) = (association.domain, association.range);
            let tags = if association.alternative {
                vec!["xor".to_owned()]
            } else {
                Vec::new()
            };
            if let Some(inverse) =
                self.diagram.context.inverse(&association.node.id)
            {
                // The inverse's own association is the same line: draw it
                // once, from the property with the lower identity.
                let partner = associations.iter().any(|a| {
                    a.node.id == inverse.id &&
                        a.domain.id == to.id &&
                        a.range.id == from.id
                });
                if partner && inverse.id < association.node.id {
                    continue;
                }
                self.words.ends(
                    from,
                    to,
                    &association.node.label,
                    &inverse.label,
                );
                self.relations.push(Relation::Bidirectional(Bidirectional {
                    from: self.id(from),
                    to: self.id(to),
                    property: self.id(association.node),
                    inverse: self.id(inverse),
                    target_multiplicity: multiplicity,
                    tags,
                    placement: self.layout.association(&from.id, &to.id),
                }));
                continue;
            }
            self.words.association(
                from,
                to,
                &association.node.label,
                &Qualifiers {
                    multiplicity: multiplicity.clone(),
                    tags:         &tags,
                },
            );
            self.relations.push(Relation::Association(Association {
                from: self.id(from),
                to: self.id(to),
                property: self.id(association.node),
                source_multiplicity: None,
                target_multiplicity: multiplicity,
                tags,
                placement: self.layout.association(&from.id, &to.id),
            }));
        }
        let associations = &self.shorthand.associations;
        constraint_projection::associations(
            &mut self.relations,
            self.diagram,
            &self.identifiers,
            &mut self.words,
            |class, field| {
                associations.iter().any(|a| {
                    a.domain.id == class &&
                        a.node.id == field.property.id &&
                        field.range.is_some_and(|r| r.id == a.range.id)
                })
            },
        );
    }

    pub(super) fn restrictions(&mut self) {
        for (restriction, notation) in &self.shorthand.restrictions {
            if let Some(association) = notation.association(
                restriction.class,
                &self.identifiers,
                &self.layout,
            ) {
                notation.describe(restriction.class, &mut self.words);
                self.relations.push(Relation::Association(association));
            }
        }
    }

    pub(super) fn generalizations(&mut self) {
        let set = Generalizations::new(
            self.diagram,
            &self.shorthand.plan,
            &self.shorthand.consumed,
        );
        for arrow in &set.arrows {
            let mut tags = arrow.tags.clone(); // bounded: two constraints and inference origin.
            if arrow.inferred {
                tags.push("inferred");
            }
            self.words.generalization(arrow.child, arrow.parent, &tags);
            self.relations
                .push(Relation::Generalization(Generalization {
                    child:     self.id(arrow.child),
                    parent:    self.id(arrow.parent),
                    tags:      arrow
                        .tags
                        .iter()
                        .map(|t| (*t).to_owned())
                        .collect(), // bounded: two constraints.
                    inferred:  arrow.inferred,
                    placement: self
                        .layout
                        .generalization(&arrow.child.id, &arrow.parent.id),
                }));
        }
        for (first, second) in &set.disjoint {
            self.words.disjoint(first, second);
            self.relations.push(Relation::Constraint {
                first:     self.id(first),
                second:    self.id(second),
                kind:      ConstraintKind::Disjoint,
                placement: self.layout.association(&first.id, &second.id),
            });
        }
    }

    pub(super) fn remaining_facts(&mut self) {
        let drawn = Generalizations::new(
            self.diagram,
            &self.shorthand.plan,
            &self.shorthand.consumed,
        )
        .drawn;
        for (index, edge) in self.diagram.edges.iter().enumerate() {
            if self.shorthand.consumed.contains(&index) ||
                drawn.contains(&index)
            {
                continue;
            }
            if edge.predicate.as_deref() == Some(EQUIVALENT) &&
                edge.from.kind.is_class_like() &&
                edge.to.kind.is_class_like()
            {
                self.words.equivalent(&edge.from, &edge.to);
                self.relations.push(Relation::Constraint {
                    first:     self.id(&edge.from),
                    second:    self.id(&edge.to),
                    kind:      ConstraintKind::Equivalent,
                    placement: self
                        .layout
                        .association(&edge.from.id, &edge.to.id),
                });
                continue;
            }
            self.words.fact(&edge.from, &edge.relation, &edge.to);
            self.relations.push(Relation::Fact {
                from:      self.id(&edge.from),
                to:        self.id(&edge.to),
                label:     edge.relation.clone(),
                placement: self.layout.relation(edge),
            });
        }
    }

    pub(super) fn notes(&mut self) {
        for note in &self.shorthand.plan.notes {
            self.words.note(note.class, &note.text);
            self.notes.push(Note {
                class: self.id(note.class),
                text:  note.text.clone(),
            });
        }
    }
}
