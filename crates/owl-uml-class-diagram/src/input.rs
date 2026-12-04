//! The triples a neighbourhood is read from, by role.
use {
    crate::{
        Error,
        store::{Dataset, GraphRole, RDF_TYPE},
    },
    oxrdf::{NamedNode, NamedNodeRef, NamedOrBlankNodeRef, TermRef, Triple},
    oxttl::TurtleParser,
};

const OWL_CLASS: NamedNodeRef<'static> =
    NamedNodeRef::new_unchecked("http://www.w3.org/2002/07/owl#Class");

/// Input triples: assertions, optional reasoner inferences and optional
/// context (types and labels of neighbours from other vocabularies).
#[derive(Clone, Debug, Default)]
pub struct Triples {
    asserted: Vec<Triple>,
    inferred: Vec<Triple>,
    context:  Vec<Triple>,
}
impl Triples {
    /// Asserted triples of the focus ontology.
    pub fn asserted(asserted: impl IntoIterator<Item = Triple>) -> Self {
        Self {
            asserted: asserted.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Parse asserted triples from Turtle or N-Triples text.
    pub fn from_turtle(text: &str) -> Result<Self, Error> {
        Ok(Self::asserted(parse(text)?))
    }

    /// Add triples a reasoner derived; drawn as inferred unless asserted.
    pub fn with_inferred(
        mut self,
        inferred: impl IntoIterator<Item = Triple>,
    ) -> Self {
        self.inferred.extend(inferred);
        self
    }

    /// Add context triples, read only to describe neighbours.
    pub fn with_context(
        mut self,
        context: impl IntoIterator<Item = Triple>,
    ) -> Self {
        self.context.extend(context);
        self
    }

    /// Whether `class` is asserted to be an `owl:Class`.
    pub fn declares_class(&self, class: &NamedNode) -> bool {
        self.asserted.iter().any(|triple| {
            triple.subject.as_ref() == NamedOrBlankNodeRef::from(class) &&
                triple.predicate.as_str() == RDF_TYPE &&
                triple.object.as_ref() == TermRef::NamedNode(OWL_CLASS)
        })
    }

    pub(crate) fn load(self, dataset: &Dataset) -> Result<(), Error> {
        for (triples, role) in [
            (self.asserted, GraphRole::Asserted),
            (self.inferred, GraphRole::Inferred),
            (self.context, GraphRole::Context),
        ] {
            for triple in triples {
                dataset.insert(triple, role)?;
            }
        }
        Ok(())
    }
}
/// Parse Turtle or N-Triples text into triples.
pub(crate) fn parse(text: &str) -> Result<Vec<Triple>, Error> {
    TurtleParser::new()
        .for_slice(text.as_bytes())
        .map(|triple| triple.map_err(Error::from))
        .collect()
}
