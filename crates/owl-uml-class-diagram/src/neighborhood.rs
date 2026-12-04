//! The bounded, versioned class neighbourhood document.
use {
    crate::{Edge, Error, Node},
    serde::{Deserialize, Serialize},
    std::collections::BTreeMap,
};

/// The JSON schema version this crate writes and reads.
pub const SCHEMA_VERSION: u32 = 1;
/// At most this many relationship facts are drawn.
pub const FACT_LIMIT: usize = 18;
const MAX_BYTES: usize = 256 * 1024;

/// The typed neighbourhood of one focus class.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassNeighborhood {
    /// The schema version, always [`SCHEMA_VERSION`].
    pub schema:  u32,
    /// The focus class.
    pub focus:   Node,
    /// The drawn relationships.
    pub edges:   Vec<Edge>,
    /// Whether facts beyond the limit were omitted.
    #[serde(default)]
    pub limited: bool,
}
impl ClassNeighborhood {
    /// An empty neighbourhood of `focus`.
    pub fn new(focus: Node) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            focus,
            edges: Vec::new(),
            limited: false,
        }
    }

    /// Parse and validate a serialized neighbourhood.
    pub fn parse(source: &str) -> Result<Self, Error> {
        if source.len() > MAX_BYTES {
            return Err(Error::TooLarge { limit: MAX_BYTES });
        }
        let parsed: Self = serde_json::from_str(source)?;
        parsed.validate()?;
        Ok(parsed)
    }

    /// Check the schema version, budgets and node identities.
    pub fn validate(&self) -> Result<(), Error> {
        if self.schema != SCHEMA_VERSION {
            return Err(Error::SchemaVersion {
                found:    self.schema,
                expected: SCHEMA_VERSION,
            });
        }
        if self.edges.len() > FACT_LIMIT {
            return Err(Error::Budget { what: "relationship" });
        }
        let mut seen = BTreeMap::new(); // bounded: 1 + 2 * FACT_LIMIT nodes.
        for node in self.nodes() {
            if node.label.len() > 512 || node.id.len() > 2048 {
                return Err(Error::Budget { what: "node text" });
            }
            if let Some(previous) = seen.insert(&node.id, node) &&
                previous != node
            {
                return Err(Error::ConflictingNode(node.id.clone()));
            }
        }
        for predicate in self.edges.iter().filter_map(|e| e.predicate.as_ref())
        {
            oxrdf::NamedNode::new(predicate.clone())?;
        }
        Ok(())
    }

    /// Every node, focus first, in edge order.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        std::iter::once(&self.focus)
            .chain(self.edges.iter().flat_map(|e| [&e.from, &e.to]))
    }

    /// Serialize as schema JSON.
    pub fn to_json(&self) -> Result<String, Error> {
        Ok(serde_json::to_string_pretty(self)?)
    }
}
