//! A scene drawn from the core crate's UML projection.
//!
//! The projection decides the notation: which boxes, member rows,
//! multiplicities, tags, lines and notes are drawn, and the description.
//! This module only maps it onto boxes and relations; the layout decides
//! where they go.
use {
    super::{
        BoxId,
        ClassBox,
        End,
        Link,
        Member,
        Relation,
        RelationKind,
        Scene,
        Stereotype,
        Tag,
        notation::{multiplicity, tag},
    },
    crate::Error,
    owl_uml_class_diagram::{
        ClassNeighborhood,
        schema::{self, ConstraintKind, NodeIndex, UmlBox, UmlProjection},
    },
};

const ANY: &str = "urn:owl-uml-class-diagram:any";
const NOTE: &str = "urn:owl-uml-class-diagram:note:";

impl Scene {
    /// The scene of a validated neighbourhood, drawn from its UML projection.
    pub fn from_neighborhood(
        neighborhood: &ClassNeighborhood,
    ) -> Result<Self, Error> {
        neighborhood.validate()?;
        let mut scene = Self::from_projection(&neighborhood.projection())?;
        if neighborhood.diagram().limited {
            scene.mark_limited();
        }
        Ok(scene)
    }

    /// The scene of a UML projection.
    pub fn from_projection(projection: &UmlProjection) -> Result<Self, Error> {
        Mapper { projection }.scene()
    }
}

struct Mapper<'a> {
    projection: &'a UmlProjection,
}
impl Mapper<'_> {
    fn scene(&self) -> Result<Scene, Error> {
        let focus = self
            .projection
            .boxes
            .iter()
            .find(|b| Self::box_node(b) == self.projection.focus)
            .map(|b| self.class_box(b))
            .unwrap_or_else(|| self.plain(self.projection.focus))?;
        let mut scene = Scene::new(focus)?;
        scene.description = Some(self.projection.describe());
        for drawn in &self.projection.boxes {
            if Self::box_node(drawn) != self.projection.focus {
                scene.add_box(self.class_box(drawn)?)?;
            }
        }
        for relation in &self.projection.relations {
            self.relation(&mut scene, relation)?;
        }
        for (index, note) in self.projection.notes.iter().enumerate() {
            let id = BoxId::try_new(format!("{NOTE}{index}"))?;
            scene.add_box(ClassBox::note(id.clone(), note.text.clone()))?;
            let class = self.id(note.class)?;
            scene.add_relation(Relation::new(
                RelationKind::Anchor,
                id,
                class,
            ))?;
        }
        Ok(scene)
    }

    fn box_node(drawn: &UmlBox) -> NodeIndex {
        match drawn {
            UmlBox::Class(class) => class.node,
            UmlBox::Element(index) => *index,
        }
    }

    fn class_box(&self, drawn: &UmlBox) -> Result<ClassBox, Error> {
        let class = match drawn {
            UmlBox::Element(index) => {
                let kind = self.projection.node(*index).kind;
                return Ok(self
                    .plain(*index)?
                    .with_stereotype(Stereotype::Kind(kind)));
            },
            UmlBox::Class(class) => class,
        };
        let mut class_box = self.plain(class.node)?;
        if let Some(stereotype) = class.stereotype {
            class_box = class_box.with_stereotype(match stereotype {
                schema::Stereotype::Enumeration => Stereotype::Enumeration,
                schema::Stereotype::Metaclass => Stereotype::Metaclass,
                schema::Stereotype::Datatype => Stereotype::Datatype,
                schema::Stereotype::External => Stereotype::External,
            });
        }
        for member in &class.members {
            let mut row = Member::new(member.name.clone());
            if !member.types.is_empty() {
                row = row.typed(member.types.join(" and "));
            }
            if let Some(m) = &member.multiplicity {
                row = row.with_multiplicity(multiplicity(m)?);
            }
            for text in &member.tags {
                row = row.with_tag(tag(text));
            }
            if let Some(link) =
                member.link.map(|l| self.link(l)).transpose()?.flatten()
            {
                row = row.linked(link);
            }
            class_box = class_box.with_member(row);
        }
        for constraint in &class.constraints {
            class_box =
                class_box.with_constraint(Tag::Text(constraint.text.clone()));
        }
        Ok(class_box)
    }

    /// A box named and linked after its node, without compartments.
    fn plain(&self, index: NodeIndex) -> Result<ClassBox, Error> {
        let node = self.projection.node(index);
        let mut class_box =
            ClassBox::class(self.id(index)?, node.label.clone());
        if let Some(from) = &node.from {
            class_box = class_box.from_vocabulary(from.clone());
        }
        if let Some(link) = self.link(index)? {
            class_box = class_box.linked(link);
        }
        Ok(class_box)
    }

    pub(super) fn id(&self, index: NodeIndex) -> Result<BoxId, Error> {
        BoxId::try_new(self.projection.node(index).id.clone())
    }

    pub(super) fn label(&self, index: NodeIndex) -> String {
        self.projection.node(index).label.clone()
    }

    pub(super) fn link(&self, index: NodeIndex) -> Result<Option<Link>, Error> {
        self.projection
            .node(index)
            .link
            .clone()
            .map(Link::try_new)
            .transpose()
    }

    fn relation(
        &self,
        scene: &mut Scene,
        relation: &schema::Relation,
    ) -> Result<(), Error> {
        let drawn = match relation {
            schema::Relation::AnyDomain { property, target } => {
                let any = BoxId::try_new(ANY)?;
                if scene.find(&any).is_none() {
                    scene.add_box(
                        ClassBox::class(any.clone(), "any")
                            .with_stereotype(Stereotype::Any),
                    )?;
                }
                self.linked(
                    Relation::new(
                        RelationKind::Dependency,
                        any,
                        self.id(*target)?,
                    )
                    .with_target_end(End::role(self.label(*property))),
                    *property,
                )?
            },
            schema::Relation::Association(a) => {
                let mut source = End::default();
                if let Some(m) = &a.source_multiplicity {
                    source = source.with_multiplicity(multiplicity(m)?);
                }
                let mut target = End::role(self.label(a.property));
                if let Some(m) = &a.target_multiplicity {
                    target = target.with_multiplicity(multiplicity(m)?);
                }
                for text in &a.tags {
                    target = target.with_tag(tag(text));
                }
                self.linked(
                    Relation::new(
                        RelationKind::Association { navigable: true },
                        self.id(a.from)?,
                        self.id(a.to)?,
                    )
                    .with_source_end(source)
                    .with_target_end(target),
                    a.property,
                )?
            },
            schema::Relation::Bidirectional(b) => {
                let mut target = End::role(self.label(b.property));
                if let Some(m) = &b.target_multiplicity {
                    target = target.with_multiplicity(multiplicity(m)?);
                }
                let mut line = Relation::new(
                    RelationKind::Association { navigable: false },
                    self.id(b.from)?,
                    self.id(b.to)?,
                )
                .with_source_end(End::role(self.label(b.inverse)))
                .with_target_end(target);
                for text in &b.tags {
                    line = line.with_tag(tag(text));
                }
                self.linked(line, b.property)?
            },
            schema::Relation::Generalization(g) => {
                let mut line = Relation::new(
                    RelationKind::Generalization,
                    self.id(g.child)?,
                    self.id(g.parent)?,
                );
                for text in &g.tags {
                    line = line.with_tag(tag(text));
                }
                if g.inferred {
                    line = line.with_tag(Tag::Inferred);
                }
                line
            },
            schema::Relation::Constraint { first, second, kind, .. } => {
                let line = Relation::new(
                    RelationKind::Constraint,
                    self.id(*first)?,
                    self.id(*second)?,
                );
                match kind {
                    ConstraintKind::Disjoint => line.with_tag(Tag::Disjoint),
                    ConstraintKind::Equivalent => {
                        line.with_caption("\u{ab}equivalent\u{bb}")
                    },
                }
            },
            schema::Relation::Fact { from, to, label, .. } => {
                Relation::new(
                    RelationKind::Association { navigable: true },
                    self.id(*from)?,
                    self.id(*to)?,
                )
                .with_caption(label.clone())
            },
        };
        scene.add_relation(drawn)
    }

    fn linked(
        &self,
        relation: Relation,
        property: NodeIndex,
    ) -> Result<Relation, Error> {
        Ok(match self.link(property)? {
            Some(link) => relation.linked(link),
            None => relation,
        })
    }
}
