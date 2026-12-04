//! Typed failures of neighbourhood validation.

/// Why a serialized neighbourhood was rejected.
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
    /// A bounded collection exceeds its budget.
    #[error("class neighbourhood exceeds its {what} budget")]
    Budget {
        /// The budget that was exceeded.
        what: &'static str,
    },
    /// Two nodes share an identity but differ.
    #[error("conflicting node identity {0}")]
    ConflictingNode(String),
    /// An edge predicate is not an IRI.
    #[error("invalid predicate IRI: {0}")]
    Predicate(#[from] oxrdf::IriParseError),
}
