//! The pinned PlantUML jar.
use {
    crate::{
        Error,
        download::{Sha256Digest, fetch},
    },
    std::path::{Path, PathBuf},
};

/// The pinned PlantUML release (the MIT-licensed build).
pub const PLANTUML_VERSION: &str = "1.2026.9";
const SHA256: &str =
    "835b2f2eb1d756da3f03bffdbd0baf252b4b858547a741ac8e972958a09c7f91";
const MAX_BYTES: u64 = 32 * 1024 * 1024;

/// Where the pinned jar is downloaded from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum JarSource {
    /// The official GitHub release.
    #[default]
    Release,
    /// A mirror serving the same file; the pinned checksum still applies.
    Mirror(String),
}
impl JarSource {
    fn url(&self) -> String {
        match self {
            Self::Release => {
                format!(
                "https://github.com/plantuml/plantuml/releases/download/\
                 v{PLANTUML_VERSION}/plantuml-mit-{PLANTUML_VERSION}.jar"
            )
            },
            Self::Mirror(url) => url.clone(),
        }
    }
}
/// A verified PlantUML jar on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlantUmlJar {
    path: PathBuf,
}
impl PlantUmlJar {
    /// The pinned jar in `cache`, downloading it from `source` if needed.
    pub fn provision(cache: &Path, source: &JarSource) -> Result<Self, Error> {
        let path = cache
            .join("plantuml")
            .join(PLANTUML_VERSION)
            .join("plantuml.jar");
        fetch(&source.url(), &path, &Self::digest()?, MAX_BYTES)?;
        Ok(Self { path })
    }

    /// An existing jar, verified against the pinned checksum.
    pub fn pinned(path: PathBuf) -> Result<Self, Error> {
        Self::digest()?.verify(&path, "PlantUML jar", MAX_BYTES)?;
        Ok(Self { path })
    }

    /// An existing jar of any version, used as is.
    pub fn unverified(path: PathBuf) -> Self { Self { path } }

    /// The jar file.
    pub fn path(&self) -> &Path { &self.path }

    fn digest() -> Result<Sha256Digest, Error> { Sha256Digest::try_new(SHA256) }
}
