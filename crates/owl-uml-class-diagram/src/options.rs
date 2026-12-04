//! How a neighbourhood names and links its resources.
use {
    oxrdf::NamedNode,
    std::collections::{BTreeMap, BTreeSet},
};

/// Presentation choices for one neighbourhood.
#[derive(Clone, Debug)]
pub struct Options {
    language:   String,
    prefixes:   BTreeMap<String, String>,
    documented: BTreeSet<NamedNode>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            language:   "en".to_owned(),
            prefixes:   BTreeMap::new(),
            documented: BTreeSet::new(),
        }
    }
}
impl Options {
    /// Prefer labels in this BCP 47 language.
    pub fn with_language(mut self, language: impl Into<String>) -> Self {
        self.language = language.into();
        self
    }

    /// Compact IRIs in `namespace` as `prefix:local`.
    pub fn with_prefix(
        mut self,
        prefix: impl Into<String>,
        namespace: impl Into<String>,
    ) -> Self {
        self.prefixes.insert(namespace.into(), prefix.into());
        self
    }

    /// Link `resource` even when its IRI is not dereferenceable.
    pub fn with_documented(mut self, resource: NamedNode) -> Self {
        self.documented.insert(resource);
        self
    }

    pub(crate) fn language(&self) -> &str { &self.language }

    /// Namespace IRI to prefix.
    pub(crate) fn prefixes(&self) -> &BTreeMap<String, String> {
        &self.prefixes
    }

    pub(crate) fn documented(&self) -> std::collections::HashSet<NamedNode> {
        self.documented.iter().cloned().collect() // bounded: caller's set.
    }
}
