//! A read-only selection of the loaded graphs.
use {
    super::{Dataset, GraphRole, Rows},
    anyhow::Result,
    oxrdf::NamedNode,
};

/// Reads triples of some roles only.
#[derive(Clone)]
pub(crate) struct RevisionView {
    dataset: Dataset,
    roles:   &'static [GraphRole],
}
impl RevisionView {
    /// A view of the `roles` graphs of `dataset`.
    pub fn new(dataset: Dataset, roles: &'static [GraphRole]) -> Self {
        Self { dataset, roles }
    }

    /// The dataset this view reads.
    pub fn dataset(&self) -> &Dataset { &self.dataset }

    /// Stream distinct values of a predicate.
    pub async fn objects_by(
        &self,
        subject: &NamedNode,
        predicate: &NamedNode,
    ) -> Result<Rows> {
        let pattern = self.pattern(&format!("{subject} {predicate} ?value"), 0);
        self.dataset
            .select(format!(
                "SELECT DISTINCT ?value WHERE {{ {pattern} }}"
            ))
            .await
    }

    /// A triple pattern restricted to this view's graphs. Use distinct
    /// discriminators for joins.
    pub fn pattern(&self, pattern: &str, index: u16) -> String {
        let graphs = self
            .roles
            .iter()
            .map(|role| role.graph().to_string())
            .collect::<Vec<_>>()
            .join(", "); // bounded: three graph roles.
        format!(
            "GRAPH ?_physical{index} {{ {pattern} }} FILTER(?_physical{index} \
             IN ({graphs}))"
        )
    }
}
