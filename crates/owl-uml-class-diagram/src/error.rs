//! Typed failures of reading and validating neighbourhoods.

/// Why a neighbourhood could not be built or read.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The JSON text is larger than the schema permits.
    #[error("class neighbourhood exceeds {limit} bytes")]
    TooLarge {
        /// The byte limit.
        limit: usize,
    },
    /// The JSON text does not match the schema.
    #[error("invalid class neighbourhood JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// The document declares a schema version this crate does not read.
    #[error("unsupported schema version {found}, expected {expected}")]
    SchemaVersion {
        /// The version found.
        found:    u32,
        /// The version supported.
        expected: u32,
    },
    /// A fact limit outside the supported range.
    #[error("fact limit {requested} is not between 1 and {max}")]
    FactLimit {
        /// The requested limit.
        requested: usize,
        /// The largest supported limit.
        max:       usize,
    },
    /// The input RDF text could not be parsed.
    #[error("invalid RDF input: {0}")]
    Syntax(#[from] rdf_turtle_codec::ReadError),
    /// The triples violate a neighbourhood invariant or budget.
    #[error(transparent)]
    Neighborhood(#[from] anyhow::Error),
}
