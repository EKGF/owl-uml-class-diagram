//! Typed failures of scene construction and rendering.

/// Why a diagram could not be drawn.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The neighbourhood document is invalid.
    #[error(transparent)]
    Neighborhood(#[from] owl_uml_class_diagram::Error),
    /// A box identity is empty or too long.
    #[error("invalid box identity {0:?}")]
    Identity(String),
    /// A hyperlink is not an HTTP(S), fragment or relative reference.
    #[error("unsupported hyperlink {0:?}")]
    Link(String),
    /// Two boxes share an identity.
    #[error("duplicate box {0}")]
    DuplicateBox(String),
    /// A relation names a box that is not in the scene.
    #[error("relation endpoint {0} is not a box in the scene")]
    UnknownBox(String),
    /// A relation joins a box to itself.
    #[error("relation from {0} to itself")]
    SelfRelation(String),
    /// A multiplicity is not UML notation such as `1..*`.
    #[error("invalid multiplicity {0:?}")]
    Multiplicity(String),
    /// A bounded collection exceeds its budget.
    #[error("diagram exceeds its {what} budget")]
    Budget {
        /// The budget that was exceeded.
        what: &'static str,
    },
    /// The SVG document would exceed its size limit.
    #[error("SVG exceeds {limit} bytes")]
    TooLarge {
        /// The byte limit.
        limit: usize,
    },
}
