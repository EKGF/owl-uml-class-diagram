//! How a neighbourhood names and links its resources.
use {
    crate::Error,
    oxrdf::NamedNode,
    std::collections::{BTreeMap, BTreeSet},
};

/// The most relationship facts a neighbourhood draws, in complete groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FactLimit(usize);
impl FactLimit {
    /// GraphArch's default: eighteen facts.
    pub const DEFAULT: Self = Self(18);
    /// The largest limit: the facts read before grouping.
    pub const MAX: usize = 96;

    /// A limit of `facts`, between one and [`Self::MAX`].
    pub fn try_new(facts: usize) -> Result<Self, Error> {
        if (1..=Self::MAX).contains(&facts) {
            Ok(Self(facts))
        } else {
            Err(Error::FactLimit { requested: facts, max: Self::MAX })
        }
    }

    /// The number of facts.
    pub fn get(self) -> usize { self.0 }
}
impl Default for FactLimit {
    fn default() -> Self { Self::DEFAULT }
}

/// Presentation choices for one neighbourhood.
#[derive(Clone, Debug)]
pub struct Options {
    language:   String,
    prefixes:   BTreeMap<String, String>,
    documented: BTreeSet<NamedNode>,
    fact_limit: FactLimit,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            language:   "en".to_owned(),
            prefixes:   BTreeMap::new(),
            documented: BTreeSet::new(),
            fact_limit: FactLimit::DEFAULT,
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

    /// Draw at most `limit` relationship facts.
    pub fn with_fact_limit(mut self, limit: FactLimit) -> Self {
        self.fact_limit = limit;
        self
    }

    pub(crate) fn fact_limit(&self) -> FactLimit { self.fact_limit }

    pub(crate) fn language(&self) -> &str { &self.language }

    /// Namespace IRI to prefix.
    pub(crate) fn prefixes(&self) -> &BTreeMap<String, String> {
        &self.prefixes
    }

    pub(crate) fn documented(&self) -> std::collections::HashSet<NamedNode> {
        self.documented.iter().cloned().collect() // bounded: caller's set.
    }
}
