//! The UML shorthand of a class neighbourhood.
//!
//! Generalizations, disjointness and equivalence become UML lines. A
//! property with a declared domain and range is one association per
//! domain–range pair; a datatype property, or one without a range, is an
//! attribute of each domain; a property without a domain gets an «any»
//! placeholder source. A property taking part in any other fact stays a box.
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
    },
    crate::Error,
    owl_uml_class_diagram::{ClassNeighborhood, Edge, Node, NodeKind},
    std::collections::{BTreeMap, BTreeSet},
};

const SUBCLASS: &str = "http://www.w3.org/2000/01/rdf-schema#subClassOf";
const DISJOINT: &str = "http://www.w3.org/2002/07/owl#disjointWith";
const EQUIVALENT: &str = "http://www.w3.org/2002/07/owl#equivalentClass";
const ANY: &str = "urn:owl-uml-class-diagram:any";

impl Scene {
    /// The UML scene of a validated neighbourhood.
    pub fn from_neighborhood(
        neighborhood: &ClassNeighborhood,
    ) -> Result<Self, Error> {
        neighborhood.validate()?;
        Shorthand::new(neighborhood).scene()
    }
}

struct Shorthand<'a> {
    neighborhood: &'a ClassNeighborhood,
    /// Properties drawn as members or associations instead of boxes.
    folded:       BTreeSet<&'a str>, // bounded: 37 nodes.
}
impl<'a> Shorthand<'a> {
    fn new(neighborhood: &'a ClassNeighborhood) -> Self {
        let mut shorthand = Self { neighborhood, folded: BTreeSet::new() };
        let properties: BTreeMap<&str, &Node> = neighborhood
            .diagram()
            .nodes()
            .filter(|n| n.kind.is_property())
            .map(|n| (n.id.as_str(), n))
            .collect(); // bounded: 37 nodes.
        for (id, property) in properties {
            if shorthand.foldable(property) {
                shorthand.folded.insert(id);
            }
        }
        shorthand
    }

    /// Whether every fact about `property` is a domain or range declaration
    /// and something can own it: a domain, or, for an object property, a
    /// range reached from the «any» placeholder.
    fn foldable(&self, property: &Node) -> bool {
        let id = property.id.as_str();
        let only_declarations =
            self.neighborhood.diagram().edges.iter().all(|edge| {
                let touches = edge.from.id == id || edge.to.id == id;
                let declares = edge.from.id == id &&
                    (edge.declares_domain() || edge.declares_range());
                !touches || declares
            });
        only_declarations &&
            (!self.domains(id).is_empty() ||
                !self.data(property, &self.ranges(id)))
    }

    /// Whether a property is drawn as an attribute rather than an association.
    fn data(&self, property: &Node, ranges: &[&Node]) -> bool {
        property.kind.is_data() ||
            ranges.is_empty() ||
            ranges.iter().all(|r| r.datatype)
    }

    fn domains(&self, property: &str) -> Vec<&'a Node> {
        self.declared(property, Edge::declares_domain)
    }

    fn ranges(&self, property: &str) -> Vec<&'a Node> {
        self.declared(property, Edge::declares_range)
    }

    fn declared(
        &self,
        property: &str,
        test: fn(&Edge) -> bool,
    ) -> Vec<&'a Node> {
        self.neighborhood
            .diagram()
            .edges
            .iter()
            .filter(|e| e.from.id == property && test(e))
            .map(|e| &e.to)
            .collect() // bounded: eighteen facts.
    }

    fn scene(self) -> Result<Scene, Error> {
        let mut scene = Scene::new(Self::class_box(
            &self.neighborhood.diagram().focus,
        )?)?;
        if self.neighborhood.diagram().limited {
            scene.mark_limited();
        }
        for property in &self.folded {
            self.fold(&mut scene, property)?;
        }
        self.facts(&mut scene)?;
        Ok(scene)
    }

    fn fold(&self, scene: &mut Scene, property: &str) -> Result<(), Error> {
        let node = self
            .neighborhood
            .diagram()
            .nodes()
            .find(|n| n.id == property)
            .ok_or_else(|| Error::UnknownBox(property.into()))?;
        let link = node.link.clone().map(Link::try_new).transpose()?;
        let domains = self.domains(property);
        let ranges = self.ranges(property);
        if self.data(node, &ranges) {
            let types: Vec<String> =
                ranges.iter().map(|r| r.type_label()).collect(); // bounded: eighteen facts.
            let mut member = Member::new(node.label.clone());
            if !types.is_empty() {
                member = member.typed(types.join(" and "));
            }
            if let Some(link) = &link {
                member = member.linked(link.clone());
            }
            for domain in &domains {
                let id = Self::ensure(scene, domain)?;
                if let Some(class_box) = scene.find_mut(&id) {
                    class_box.add_member(member.clone());
                }
            }
            return Ok(());
        }
        let any;
        let sources: Vec<&Node> = if domains.is_empty() {
            any = Self::any_node();
            vec![&any]
        } else {
            domains
        };
        for source in &sources {
            for range in &ranges {
                let kind = if source.id == ANY {
                    RelationKind::Dependency
                } else {
                    RelationKind::Association { navigable: true }
                };
                let mut relation = Relation::new(
                    kind,
                    Self::ensure(scene, source)?,
                    Self::ensure(scene, range)?,
                )
                .with_target_end(End::role(node.label.clone()));
                if let Some(link) = &link {
                    relation = relation.linked(link.clone());
                }
                scene.add_relation(relation)?;
            }
        }
        Ok(())
    }

    fn facts(&self, scene: &mut Scene) -> Result<(), Error> {
        // bounded: eighteen facts.
        let mut parents: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for edge in self.edges(SUBCLASS) {
            parents
                .entry(&edge.from.id)
                .or_default()
                .insert(&edge.to.id);
        }
        let mut disjoint_parents = BTreeSet::new(); // bounded: eighteen facts.
        for edge in &self.neighborhood.diagram().edges {
            if self.folded.contains(edge.from.id.as_str()) {
                continue;
            }
            let source = Self::ensure(scene, &edge.from)?;
            let target = Self::ensure(scene, &edge.to)?;
            let relation = match edge.predicate.as_deref() {
                Some(SUBCLASS) => {
                    Relation::new(RelationKind::Generalization, source, target)
                },
                Some(DISJOINT) => {
                    let shared = parents
                        .get(edge.from.id.as_str())
                        .zip(parents.get(edge.to.id.as_str()))
                        .and_then(|(a, b)| a.intersection(b).next().copied());
                    if let Some(parent) = shared {
                        disjoint_parents.insert(parent);
                        continue;
                    }
                    Relation::new(RelationKind::Constraint, source, target)
                        .with_tag(Tag::Disjoint)
                },
                Some(EQUIVALENT) => {
                    Relation::new(RelationKind::Constraint, source, target)
                        .with_caption("\u{ab}equivalent\u{bb}")
                },
                _ => {
                    Relation::new(
                        RelationKind::Association { navigable: true },
                        source,
                        target,
                    )
                    .with_target_end(End::role(edge.relation.clone()))
                },
            };
            scene.add_relation(relation)?;
        }
        for relation in &mut scene.relations {
            if relation.kind == RelationKind::Generalization &&
                disjoint_parents.contains(relation.target.as_str())
            {
                relation.tags.push(Tag::Disjoint);
            }
        }
        Ok(())
    }

    fn edges(&self, predicate: &'a str) -> impl Iterator<Item = &'a Edge> {
        self.neighborhood
            .diagram()
            .edges
            .iter()
            .filter(move |e| e.predicate.as_deref() == Some(predicate))
    }

    /// The box of `node`, added on first use so that only drawn nodes,
    /// in fact order, become boxes.
    fn ensure(scene: &mut Scene, node: &Node) -> Result<BoxId, Error> {
        let id = BoxId::try_new(node.id.clone())?;
        if scene.find(&id).is_none() {
            scene.add_box(Self::class_box(node)?)?;
        }
        Ok(id)
    }

    fn any_node() -> Node {
        Node {
            id:       ANY.into(),
            label:    "any".into(),
            kind:     NodeKind::Resource,
            link:     None,
            imported: false,
            datatype: false,
            from:     None,
        }
    }

    fn class_box(node: &Node) -> Result<ClassBox, Error> {
        let id = BoxId::try_new(node.id.clone())?;
        let metaclass = Metaclass::of(&node.id);
        let name = metaclass
            .map_or_else(|| node.label.clone(), |m| m.name().to_owned());
        let mut class_box = ClassBox::class(id, name);
        let stereotype = if node.id == ANY {
            Some(Stereotype::Any)
        } else if metaclass.is_some() {
            Some(Stereotype::Metaclass)
        } else if node.datatype {
            Some(Stereotype::Datatype)
        } else {
            match node.kind {
                NodeKind::Class => None,
                NodeKind::Resource => Some(Stereotype::External),
                NodeKind::LiteralValue => Some(Stereotype::Literal),
                NodeKind::OwlRestriction |
                NodeKind::OwlExpression |
                NodeKind::OwlUnion => Some(Stereotype::Expression),
                _ => Some(Stereotype::Property),
            }
        };
        if let Some(stereotype) = stereotype {
            class_box = class_box.with_stereotype(stereotype);
        }
        if let Some(from) = &node.from {
            class_box = class_box.from_vocabulary(from.clone());
        }
        if let Some(link) = &node.link {
            class_box = class_box.linked(Link::try_new(link.clone())?);
        }
        Ok(class_box)
    }
}

/// The RDF classes of classes and of properties, drawn as UML metaclasses.
#[derive(Clone, Copy)]
enum Metaclass {
    Class,
    Property,
}
impl Metaclass {
    fn of(id: &str) -> Option<Self> {
        match id {
            "http://www.w3.org/2000/01/rdf-schema#Class" |
            "http://www.w3.org/2002/07/owl#Class" => Some(Self::Class),
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#Property" => {
                Some(Self::Property)
            },
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Class => "Class",
            Self::Property => "Property",
        }
    }
}
