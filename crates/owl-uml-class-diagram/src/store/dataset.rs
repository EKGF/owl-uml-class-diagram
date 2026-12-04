//! The in-memory store that input triples are loaded into.
use {
    super::{GraphRole, Rows, SKOLEM},
    anyhow::{Result, bail},
    oxigraph::{
        sparql::{QueryResults, SparqlEvaluator},
        store::Store,
    },
    oxrdf::{NamedNode, NamedOrBlankNode, Quad, Term, Triple},
};

/// Triples loaded by role into named graphs.
#[derive(Clone)]
pub(crate) struct Dataset {
    store: Store,
}
impl Dataset {
    /// An empty in-memory dataset.
    pub fn new() -> Result<Self> { Ok(Self { store: Store::new()? }) }

    /// Load `triple` into the graph of `role`, skolemizing blank nodes.
    pub fn insert(&self, triple: Triple, role: GraphRole) -> Result<()> {
        let subject = match triple.subject {
            NamedOrBlankNode::BlankNode(node) => skolem(node.as_str()),
            NamedOrBlankNode::NamedNode(node) => node,
        };
        let object = match triple.object {
            Term::BlankNode(node) => Term::NamedNode(skolem(node.as_str())),
            other => other,
        };
        self.store.insert(&Quad::new(
            subject,
            triple.predicate,
            object,
            role.graph(),
        ))?;
        Ok(())
    }

    /// Evaluate a SELECT query over all loaded graphs.
    pub async fn select(&self, query: String) -> Result<Rows> {
        match SparqlEvaluator::new()
            .parse_query(&query)?
            .on_store(&self.store)
            .execute()?
        {
            QueryResults::Solutions(solutions) => Ok(Rows::new(solutions)),
            _ => bail!("query is not a SELECT"),
        }
    }
}
fn skolem(label: &str) -> NamedNode {
    NamedNode::new_unchecked(format!("{SKOLEM}{label}"))
}
