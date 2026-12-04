//! Ordinary UML qualifiers from unambiguous constraints; provenance stays
//! retained.
use {
    super::{
        Diagram,
        Node,
        constraints::Field,
        multiplicity::Cardinality,
        projection::{
            Association,
            ClassConstraint,
            Member,
            NodeIndex,
            Relation,
        },
        restriction::Prohibition,
        verbalization::{Qualifiers, Verbalization},
    },
    std::collections::BTreeMap,
};

pub(super) struct Property<'a> {
    pub property: &'a Node,
    pub range:    Option<&'a Node>,
    pub object:   bool,
    count:        Option<Cardinality>,
}
impl<'a> Property<'a> {
    fn from_fields(fields: &[&'a Field]) -> Self {
        let first = fields[0];
        let same_type = fields.iter().all(|field| {
            field.object == first.object &&
                field.range.as_ref().map(|n| &n.id) ==
                    first.range.as_ref().map(|n| &n.id)
        });
        let same_count = fields.iter().all(|field| {
            (field.minimum.unwrap_or(0), field.maximum) ==
                (first.minimum.unwrap_or(0), first.maximum)
        });
        Self {
            property: &first.property,
            range:    same_type.then_some(first.range.as_ref()).flatten(),
            object:   same_type && first.object,
            count:    same_count.then(|| first.cardinality()).flatten(),
        }
    }

    /// A maximum of zero values, drawn as a class constraint.
    pub fn prohibited(&self) -> bool {
        self.count == Some(Cardinality::Prohibited)
    }
}
pub(super) fn properties(diagram: &Diagram) -> Vec<(&Node, Property<'_>)> {
    let mut groups = BTreeMap::<(&str, &str), (&Node, Vec<&Field>)>::new(); // bounded: 128 retained simple fields.
    for shape in &diagram.shapes {
        for field in &shape.fields {
            groups
                .entry((&shape.class.id, &field.property.id))
                .or_insert_with(|| (&shape.class, Vec::new()))
                .1
                .push(field);
        }
    }
    groups
        .into_values()
        .map(|(class, fields)| (class, Property::from_fields(&fields)))
        .collect() // bounded: at most 128 property views, not source facts.
}
pub(super) fn constrained(
    diagram: &Diagram,
    class: &str,
    property: &str,
) -> bool {
    diagram.shapes.iter().any(|s| {
        s.class.id == class &&
            s.fields.iter().any(|f| f.property.id == property)
    })
}
/// The SHACL attribute rows and prohibitions of `node`.
pub(super) fn members(
    members: &mut Vec<Member>,
    constraints: &mut Vec<ClassConstraint>,
    node: &Node,
    diagram: &Diagram,
    ids: &BTreeMap<&str, usize>,
    words: &mut Verbalization,
) {
    let shorthand = super::shorthand::Shorthand::new(diagram);
    for (_, field) in properties(diagram)
        .into_iter()
        .filter(|(class, _)| class.id == node.id)
    {
        if field.prohibited() {
            let prohibition = Prohibition::new(field.property, None);
            words.constraint(node, &prohibition.text());
            constraints.push(prohibition.row(ids));
            continue;
        }
        if field.object {
            continue;
        }
        if field.range.is_none() &&
            shorthand.associations.iter().any(|association| {
                association.domain.id == node.id &&
                    association.node.id == field.property.id
            })
        {
            continue;
        }
        let multiplicity = field
            .count
            .and_then(Cardinality::multiplicity)
            .map(|m| m.to_string());
        words.attribute(
            node,
            &field.property.label,
            &field.range.map(|r| r.label.clone()).unwrap_or_default(),
            &Qualifiers {
                multiplicity: multiplicity.clone(),
                tags:         &[],
            },
        );
        members.push(Member {
            name: field.property.label.clone(),
            types: field.range.map(|r| r.label.clone()).into_iter().collect(),
            multiplicity,
            tags: Vec::new(),
            link: Some(NodeIndex(ids[field.property.id.as_str()])),
        });
    }
}
/// The SHACL multiplicity of an association drawn from OWL.
pub(super) fn association_count(
    diagram: &Diagram,
    class: &str,
    property: &str,
    range: &str,
) -> Option<String> {
    properties(diagram)
        .into_iter()
        .find(|(c, f)| {
            c.id == class &&
                f.property.id == property &&
                f.range.is_none_or(|r| r.id == range)
        })
        .and_then(|(_, f)| f.count.and_then(Cardinality::multiplicity))
        .map(|m| m.to_string())
}
/// Associations stated only by SHACL object property shapes.
pub(super) fn associations(
    relations: &mut Vec<Relation>,
    diagram: &Diagram,
    ids: &BTreeMap<&str, usize>,
    words: &mut Verbalization,
    has_owl: impl Fn(&str, &Property<'_>) -> bool,
) {
    let layout = super::layout::Layout::new(diagram);
    for (class, field) in
        properties(diagram).into_iter().filter(|(_, f)| f.object)
    {
        let Some(range) = field.range else { continue };
        if field.prohibited() || has_owl(&class.id, &field) {
            continue;
        }
        let multiplicity = field
            .count
            .and_then(Cardinality::multiplicity)
            .map(|m| m.to_string());
        words.association(class, range, &field.property.label, &Qualifiers {
            multiplicity: multiplicity.clone(),
            tags:         &[],
        });
        relations.push(Relation::Association(Association {
            from:                NodeIndex(ids[class.id.as_str()]),
            to:                  NodeIndex(ids[range.id.as_str()]),
            property:            NodeIndex(ids[field.property.id.as_str()]),
            source_multiplicity: None,
            target_multiplicity: multiplicity,
            tags:                Vec::new(),
            placement:           layout.association(&class.id, &range.id),
        }));
    }
}
