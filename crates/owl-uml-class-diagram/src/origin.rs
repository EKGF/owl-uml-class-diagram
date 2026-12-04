//! One bounded origin query for all selected diagram facts; assertions win.
use {
    crate::store::{GraphRole, RevisionView},
    anyhow::{Result, ensure},
    oxrdf::Term,
    std::collections::HashSet,
};

pub(super) async fn inferred(
    view: &RevisionView,
    facts: &[(usize, Term, Term, Term)],
) -> Result<HashSet<[Term; 3]>> {
    ensure!(
        facts.len() <= 96,
        "diagram origin exceeds fact budget"
    );
    if facts.is_empty() {
        return Ok(HashSet::new());
    }
    let values = facts
        .iter()
        .map(|(_, s, p, o)| format!("({s} {p} {o})"))
        .collect::<Vec<_>>()
        .join(" "); // bounded: ninety-six selected facts.
    let mut rows = view
        .dataset()
        .select(format!(
            "SELECT DISTINCT ?s ?p ?o WHERE {{ VALUES (?s ?p ?o) {{ {values} \
             }} GRAPH {} {{ ?s ?p ?o }} FILTER NOT EXISTS {{ GRAPH {} {{ ?s \
             ?p ?o }} }} }} LIMIT 97",
            GraphRole::Inferred.graph(),
            GraphRole::Asserted.graph(),
        ))
        .await?;
    let mut result = HashSet::new(); // bounded: selected fact identities only.
    while let Some(row) = rows.next().await? {
        ensure!(
            result.len() < 96,
            "diagram origin exceeds fact budget"
        );
        result.insert([row["s"].clone(), row["p"].clone(), row["o"].clone()]);
    }
    Ok(result)
}
