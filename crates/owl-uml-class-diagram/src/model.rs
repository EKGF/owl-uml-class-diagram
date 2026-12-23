//! The bounded semantic input of one class diagram.
use {
    super::{
        NodeKind,
        constraints,
        context::Context,
        expression::ClassAxiom,
        options::FactLimit,
    },
    anyhow::{Result, ensure},
    iri_rfc3987::Iri,
    rdf_line_codec::{LineSyntax, RdfVersion},
    rdf_structural_model::{Literal, Term},
    serde::{Deserialize, Serialize},
};

const DOMAIN: &str = "http://www.w3.org/2000/01/rdf-schema#domain";
const RANGE: &str = "http://www.w3.org/2000/01/rdf-schema#range";
/// At most this many anonymous class axioms of the focus class.
pub(super) const AXIOMS: usize = 8;

/// One resource drawn in the diagram.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// The IRI, a stable expression identity, or a typed literal.
    pub id:       String,
    /// The presentation label.
    pub label:    String,
    /// The role of this resource.
    pub kind:     NodeKind,
    /// A hyperlink for the box, if any.
    pub link:     Option<String>,
    /// Declared by another ontology than the diagram's focus term.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub imported: bool,
    /// An RDF datatype rather than a class of individuals.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub datatype: bool,
    /// The vocabulary named under a box whose label another box shares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from:     Option<String>,
}
/// One fact drawn as a relationship.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    /// A consequence absent from the selected collected assertions.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inferred:  bool,
    /// The source endpoint.
    pub from:      Node,
    /// The relation caption.
    pub relation:  String,
    /// The RDF predicate IRI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predicate: Option<String>,
    /// The target endpoint.
    pub to:        Node,
}
/// The bounded neighbourhood of one focus class.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diagram {
    /// The focus class.
    pub focus:   Node,
    /// Drawn facts, in complete relationship groups.
    pub edges:   Vec<Edge>,
    /// SHACL shapes targeting drawn classes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes:  Vec<constraints::Shape>,
    /// Axioms relating the focus class to anonymous class expressions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub axioms:  Vec<ClassAxiom>,
    /// Whether facts beyond the budget were omitted.
    #[serde(default)]
    pub limited: bool,
    /// Notation context of neighbouring classes.
    #[serde(default, skip_serializing_if = "Context::is_empty")]
    pub context: Context,
}
/// The identifier of a literal value endpoint: its N-Triples form.
struct LiteralId<'a>(&'a str);
impl LiteralId<'_> {
    /// The literal the identifier names, if it names one.
    fn literal(&self) -> Option<Literal> {
        let scope = Iri::parse_owned("urn:owl-uml-class-diagram:id".to_owned());
        let record = format!("<urn:s> <urn:p> {} .", self.0);
        let triple = LineSyntax::new(scope.ok()?, RdfVersion::V11, 0)
            .parse_ntriple(record.as_bytes())
            .ok()??;
        match triple.object() {
            Term::Literal(literal) => Some(literal.clone()),
            _ => None,
        }
    }
}
impl Node {
    /// A literal value endpoint, identified by its typed RDF form.
    pub(crate) fn literal(value: &oxrdf::Literal) -> Node {
        Node {
            id:       value.to_string(),
            label:    value.value().into(),
            kind:     NodeKind::LiteralValue,
            link:     None,
            imported: false,
            datatype: false,
            from:     None,
        }
    }
}
impl Node {
    /// A non-negative OWL count, parsed from the original typed RDF value
    /// and never from its presentation label.
    pub(crate) fn count(&self) -> Option<u64> {
        if self.kind != NodeKind::LiteralValue {
            return None;
        }
        let literal = LiteralId(&self.id).literal()?;
        if !matches!(
            literal.metadata().datatype().as_str(),
            "http://www.w3.org/2001/XMLSchema#nonNegativeInteger" |
                "http://www.w3.org/2001/XMLSchema#integer"
        ) {
            return None;
        }
        literal.lexical().parse().ok()
    }

    /// The UML metaclass this resource names, if any.
    pub(super) fn metaclass(&self) -> Option<super::metaclass::Metaclass> {
        super::metaclass::Metaclass::of(&self.id)
    }

    /// The name of a datatype or class used as a member type.
    pub fn type_label(&self) -> String {
        if let Some(metaclass) = self.metaclass() {
            return metaclass.name().to_owned();
        }
        self.id
            .strip_prefix("http://www.w3.org/2001/XMLSchema#")
            .map(|name| format!("xsd:{name}"))
            .unwrap_or_else(|| self.label.clone())
    }
}
impl Edge {
    /// Whether this edge states `rdfs:domain`.
    pub fn declares_domain(&self) -> bool {
        self.predicate.as_deref() == Some(DOMAIN)
    }

    /// Whether this edge states `rdfs:range`.
    pub fn declares_range(&self) -> bool {
        self.predicate.as_deref() == Some(RANGE)
    }

    pub(crate) fn declares_union(&self) -> bool {
        self.predicate.as_deref() == Some(super::union_domain::UNION)
    }
}
impl Diagram {
    pub(crate) fn parse(source: &str) -> Result<Self> {
        ensure!(
            source.len() <= 256 * 1024,
            "class diagram exceeds 256 KiB"
        );
        let diagram: Self = serde_json::from_str(source)?;
        ensure!(
            diagram.edges.len() <= FactLimit::MAX,
            "class diagram exceeds its relationship budget"
        );
        ensure!(
            diagram.shapes.len() <= 32 &&
                diagram.shapes.iter().map(|s| s.fields.len()).sum::<usize>() <=
                    128,
            "class diagram shape budget exceeded"
        );
        diagram.context.validate()?;
        ensure!(
            diagram.axioms.len() <= AXIOMS &&
                diagram.axioms.iter().all(|a| a.nodes().len() <= 64),
            "class diagram axiom budget exceeded"
        );
        let mut identities = std::collections::BTreeMap::new(); // bounded: at most thirty-seven nodes.
        for node in diagram.nodes() {
            if let Some(previous) = identities.insert(&node.id, node) {
                ensure!(
                    previous == node,
                    "conflicting class diagram node identity"
                );
            }
            ensure!(
                node.label.len() <= 512 && node.id.len() <= 2048,
                "class diagram node exceeds text budget"
            );
        }
        for edge in &diagram.edges {
            if let Some(predicate) = &edge.predicate {
                ensure!(
                    predicate.len() <= 2048,
                    "diagram predicate exceeds IRI budget"
                );
                oxrdf::NamedNode::new(predicate.clone())?;
            }
            ensure!(
                edge.relation.len() <= 256,
                "class diagram relation exceeds text budget"
            );
        }
        Ok(diagram)
    }

    /// Every node, focus first, then edge, shape, axiom and context order.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        std::iter::once(&self.focus)
            .chain(self.edges.iter().flat_map(|e| [&e.from, &e.to]))
            .chain(self.shapes.iter().flat_map(|s| s.nodes()))
            .chain(self.axioms.iter().flat_map(ClassAxiom::nodes))
            .chain(self.context.nodes())
    }

    pub(crate) fn nodes_mut(&mut self) -> impl Iterator<Item = &mut Node> {
        std::iter::once(&mut self.focus)
            .chain(self.edges.iter_mut().flat_map(|e| [&mut e.from, &mut e.to]))
            .chain(self.shapes.iter_mut().flat_map(|s| s.nodes_mut()))
            .chain(self.axioms.iter_mut().flat_map(ClassAxiom::nodes_mut))
            .chain(self.context.nodes_mut())
    }

    /// Number each anonymous expression box in order of first appearance.
    pub(crate) fn number_expressions(&mut self) {
        let mut ordinals = std::collections::BTreeMap::new(); // bounded: thirty-seven nodes.
        for node in self.nodes() {
            if node.kind.is_expression() {
                let next = ordinals.len() + 1;
                ordinals.entry(node.id.clone()).or_insert(next);
            }
        }
        for node in self.nodes_mut() {
            if let Some(ordinal) = ordinals.get(&node.id) {
                node.label = format!("Anonymous OWL expression {ordinal}");
            }
        }
    }
}
