//! Typed failures of provisioning and rendering.
use std::{io, path::PathBuf, time::Duration};

/// Why PlantUML could not be provisioned or could not render.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No Java runtime was configured or found.
    #[error(
        "Java is not available: set OWL_UML_JAVA_HOME or JAVA_HOME, put java \
         on PATH, or provision a Temurin runtime"
    )]
    JavaMissing,
    /// A configured Java home has no `bin/java`.
    #[error("no Java launcher at {0}")]
    JavaLauncher(PathBuf),
    /// A file system or process operation failed.
    #[error("{context}: {source}")]
    Io {
        /// What was being done.
        context: String,
        /// The cause.
        source:  io::Error,
    },
    /// A download failed.
    #[error("download of {url} failed: {message}")]
    Download {
        /// The URL.
        url:     String,
        /// The cause.
        message: String,
    },
    /// Downloaded or cached bytes do not have the pinned digest.
    #[error("{what} checksum mismatch: expected {expected}, got {actual}")]
    Checksum {
        /// The artifact.
        what:     String,
        /// The pinned SHA-256.
        expected: String,
        /// The computed SHA-256.
        actual:   String,
    },
    /// Input or output exceeds its byte budget.
    #[error("{what} exceeds {limit} bytes")]
    TooLarge {
        /// What was too large.
        what:  &'static str,
        /// The budget.
        limit: u64,
    },
    /// A path cannot be passed safely to Java.
    #[error("unsafe path {0}")]
    UnsafePath(PathBuf),
    /// The source is not exactly one PlantUML diagram.
    #[error("invalid PlantUML source: {0}")]
    Source(&'static str),
    /// PlantUML did not finish within its time budget.
    #[error("PlantUML exceeded its {0:?} budget")]
    Timeout(Duration),
    /// PlantUML rejected the diagram or failed.
    #[error("PlantUML failed: {0}")]
    Rejected(String),
    /// PlantUML output did not follow the expected protocol.
    #[error("unexpected PlantUML output: {0}")]
    Protocol(String),
    /// A runtime archive could not be read or has an unexpected layout.
    #[error("invalid runtime archive: {0}")]
    Archive(String),
    /// No runtime is published for this platform.
    #[error("no Temurin runtime for {os}/{architecture}")]
    Platform {
        /// The operating system.
        os:           &'static str,
        /// The processor architecture.
        architecture: &'static str,
    },
}
impl Error {
    pub(crate) fn io(
        context: impl Into<String>,
    ) -> impl FnOnce(io::Error) -> Self {
        let context = context.into();
        move |source| Self::Io { context, source }
    }
}
