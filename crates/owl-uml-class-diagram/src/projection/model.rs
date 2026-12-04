//! The renderer-neutral UML reading of one class neighbourhood.
use {
    crate::{Node, schema::SCHEMA_VERSION},
    serde::{Deserialize, Serialize},
};

/// The position of a node in [`UmlProjection::nodes`].
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct NodeIndex(pub usize);

/// What a diagram draws, in drawing order, with UML notation decided.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UmlProjection {
    /// The schema version, [`SCHEMA_VERSION`].
    pub schema:      u32,
    /// Every node of the neighbourhood, in identity order. Boxes and lines
    /// refer to nodes by their position here.
    pub nodes:       Vec<Node>,
    /// The documented class.
    pub focus:       NodeIndex,
    /// Generalizations are drawn: rank the diagram top to bottom.
    pub hierarchy:   bool,
    /// The drawn boxes.
    pub boxes:       Vec<UmlBox>,
    /// The drawn lines.
    pub relations:   Vec<Relation>,
    /// Constraint notes attached to classes.
    pub notes:       Vec<Note>,
    /// One plain-language sentence per drawn element, in drawing order.
    pub description: Vec<String>,
}
/// One drawn box.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum UmlBox {
    /// A UML class with compartments.
    Class(ClassBox),
    /// A non-class resource, such as a property, shown with its kind.
    Element(NodeIndex),
}
/// A UML class box.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassBox {
    /// The class.
    pub node:        NodeIndex,
    /// A discriminating stereotype; a declared OWL class has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stereotype:  Option<Stereotype>,
    /// Attribute and literal rows, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members:     Vec<Member>,
    /// Class constraint rows such as `{no p}`, after the members.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<ClassConstraint>,
}
/// A class stereotype.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stereotype {
    /// `«enumeration»`: an enumeration of individuals or values.
    Enumeration,
    /// `«metaclass»`: a UML metaclass.
    Metaclass,
    /// `«datatype»`: an RDF datatype.
    Datatype,
    /// `«external»`: a resource not declared as a class.
    External,
}
/// One compartment row: an attribute or an enumeration literal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// The attribute name, a path `p.q`, or the literal.
    pub name:         String,
    /// Type names, drawn joined by ` and `.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types:        Vec<String>,
    /// The UML multiplicity, such as `1..*`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiplicity: Option<String>,
    /// Constraint tags such as `qualified` or `redefines`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags:         Vec<String>,
    /// The property the row links to; none for a literal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link:         Option<NodeIndex>,
}
/// A class constraint row, such as `no p` or `no p in C`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassConstraint {
    /// The constraint text, drawn in braces.
    pub text: String,
    /// The constrained property.
    pub link: NodeIndex,
}
/// Where a line should run relative to the class hierarchy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    /// No preference.
    Free,
    /// The target sits above the source.
    Up,
    /// The target sits below the source.
    Down,
    /// The target sits beside the source.
    Side,
}
/// One drawn line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum Relation {
    /// A dotted dependency from the `«any»` placeholder: a property with a
    /// range but no domain.
    AnyDomain {
        /// The property.
        property: NodeIndex,
        /// Its range.
        target:   NodeIndex,
    },
    /// A directed association.
    Association(Association),
    /// An association named in both directions by a property and its
    /// declared inverse.
    Bidirectional(Bidirectional),
    /// A generalization.
    Generalization(Generalization),
    /// A dashed constraint line between two classes.
    Constraint {
        /// One class.
        first:     NodeIndex,
        /// The other class.
        second:    NodeIndex,
        /// What the line states.
        kind:      ConstraintKind,
        /// Line placement.
        placement: Placement,
    },
    /// Any other asserted fact, labelled with its relation.
    Fact {
        /// The subject.
        from:      NodeIndex,
        /// The object.
        to:        NodeIndex,
        /// The relation caption.
        label:     String,
        /// Line placement.
        placement: Placement,
    },
}
/// A directed association.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Association {
    /// The source end.
    pub from:                NodeIndex,
    /// The target end.
    pub to:                  NodeIndex,
    /// The property, also the target role name.
    pub property:            NodeIndex,
    /// The multiplicity at the source end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_multiplicity: Option<String>,
    /// The multiplicity at the target end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_multiplicity: Option<String>,
    /// Constraint tags such as `qualified` or `xor`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags:                Vec<String>,
    /// Line placement.
    pub placement:           Placement,
}
/// An association with role names at both ends.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bidirectional {
    /// One end.
    pub from:                NodeIndex,
    /// The other end.
    pub to:                  NodeIndex,
    /// The property from `from` to `to`, the role name at `to`.
    pub property:            NodeIndex,
    /// Its inverse, the role name at `from`.
    pub inverse:             NodeIndex,
    /// The multiplicity at `to`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_multiplicity: Option<String>,
    /// Constraint tags such as `xor`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags:                Vec<String>,
    /// Line placement.
    pub placement:           Placement,
}
/// A generalization from a class to its parent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generalization {
    /// The subclass.
    pub child:     NodeIndex,
    /// The superclass.
    pub parent:    NodeIndex,
    /// Generalization-set constraints: `disjoint`, `complete`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags:      Vec<String>,
    /// Derived by a reasoner rather than asserted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inferred:  bool,
    /// Line placement.
    pub placement: Placement,
}
/// What a constraint line states.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintKind {
    /// `{disjoint}` without a shared drawn parent.
    Disjoint,
    /// `«equivalent»` classes.
    Equivalent,
}
/// A constraint note attached to a class.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    /// The class.
    pub class: NodeIndex,
    /// The note text.
    pub text:  String,
}
impl Stereotype {
    /// The stereotype name, without guillemets.
    pub fn name(self) -> &'static str {
        match self {
            Self::Enumeration => "enumeration",
            Self::Metaclass => "metaclass",
            Self::Datatype => "datatype",
            Self::External => "external",
        }
    }
}
impl UmlProjection {
    /// The node at `index`.
    pub fn node(&self, index: NodeIndex) -> &Node { &self.nodes[index.0] }

    /// The complete plain-language description.
    pub fn describe(&self) -> String {
        let mut text = format!(
            "UML class diagram of {}.",
            self.node(self.focus).label
        );
        for sentence in &self.description {
            text.push(' ');
            text.push_str(sentence);
        }
        text
    }

    /// Whether this document declares the supported schema version.
    pub fn is_current(&self) -> bool { self.schema == SCHEMA_VERSION }
}
