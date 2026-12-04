//! Lazily evaluated query solutions.
use {
    anyhow::Result,
    oxigraph::sparql::{QuerySolution, QuerySolutionIter},
};

/// The solutions of one SELECT query, read one at a time.
pub(crate) struct Rows {
    solutions: QuerySolutionIter<'static>,
}
impl Rows {
    pub(super) fn new(solutions: QuerySolutionIter<'static>) -> Self {
        Self { solutions }
    }

    /// The next solution, or `None` when exhausted.
    pub async fn next(&mut self) -> Result<Option<QuerySolution>> {
        Ok(self.solutions.next().transpose()?)
    }
}
