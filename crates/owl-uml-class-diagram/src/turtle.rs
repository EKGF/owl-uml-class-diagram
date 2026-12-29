//! Turtle and N-Triples text read with `rdf-turtle-codec`.
use {
    crate::Error,
    iri_rfc3987::Iri,
    oxrdf::{BlankNode, Literal, NamedNode, NamedOrBlankNode, Term, Triple},
    rdf_structural_model as model,
    rdf_turtle_codec::{
        RdfVersion,
        ReadError,
        ReadLimits,
        Syntax,
        TurtleReader,
    },
    std::{collections::HashMap, num::NonZeroUsize},
};

/// The scope of the blank nodes the codec reads; they are renamed below.
const SCOPE: &str = "urn:owl-uml-class-diagram:document";

/// One document held in memory.
pub(crate) struct TurtleDocument<'a> {
    text: &'a str,
}
impl<'a> TurtleDocument<'a> {
    pub fn new(text: &'a str) -> Self { Self { text } }

    /// The triples of the document, in document order.
    pub async fn triples(&self) -> Result<Vec<Triple>, Error> {
        let scope = Iri::parse_owned(SCOPE.to_owned())
            .map_err(|_| Error::Neighborhood(anyhow::anyhow!("{SCOPE}")))?;
        // The document is in memory already: no token outgrows it.
        let limits = ReadLimits {
            token_bytes: NonZeroUsize::MIN.saturating_add(self.text.len()),
            prefixes:    usize::MAX,
        };
        let mut reader = TurtleReader::new(
            self.text.as_bytes(),
            Syntax::Turtle,
            RdfVersion::V11,
            scope,
            limits,
        );
        let mut terms = Terms::default();
        // bounded: the document the caller holds.
        let mut triples = Vec::new();
        while let Some(item) = reader.next_item().await? {
            if let model::DatasetItem::Quad(quad) = item {
                triples.push(terms.triple(quad.triple())?);
            }
        }
        Ok(triples)
    }
}

/// Converts codec terms to the store's terms.
#[derive(Default)]
struct Terms {
    /// Fresh identifiers for anonymous nodes, so that documents read
    /// separately never share one.
    anonymous: HashMap<String, BlankNode>,
}
impl Terms {
    fn triple(&mut self, triple: &model::Triple) -> Result<Triple, ReadError> {
        let subject = match triple.subject() {
            model::Subject::Iri(iri) => Self::iri(iri.as_str()).into(),
            model::Subject::BlankNode(node) => {
                NamedOrBlankNode::from(self.blank(node.label()))
            },
            model::Subject::Extension(never) => match *never {},
        };
        let object = match triple.object() {
            model::Term::Iri(iri) => Self::iri(iri.as_str()).into(),
            model::Term::BlankNode(node) => {
                Term::from(self.blank(node.label()))
            },
            model::Term::Literal(literal) => Self::literal(literal).into(),
            // RDF 1.1 has no triple terms; the reader refuses them.
            model::Term::Triple(_) => return Err(ReadError::Stopped),
            model::Term::Extension(never) => match *never {},
        };
        Ok(Triple::new(
            subject,
            Self::iri(triple.predicate().as_str()),
            object,
        ))
    }

    /// The codec validated the IRI.
    fn iri(iri: &str) -> NamedNode { NamedNode::new_unchecked(iri) }

    /// The codec numbers `[]` and collection nodes from zero in every document.
    fn blank(&mut self, label: &str) -> BlankNode {
        if model::BlankNodeLabel::origin(label).is_anonymous() {
            self.anonymous.entry(label.to_owned()).or_default().clone()
        } else {
            BlankNode::new_unchecked(label)
        }
    }

    /// Language tags compare without case; keep them in lower case.
    fn literal(literal: &model::Literal) -> Literal {
        let metadata = literal.metadata();
        let value = literal.lexical();
        match metadata.facets() {
            model::LiteralFacets::Language(tag) |
            model::LiteralFacets::Directional { language: tag, .. } => {
                Literal::new_language_tagged_literal_unchecked(
                    value,
                    tag.as_str().to_ascii_lowercase(),
                )
            },
            model::LiteralFacets::None => {
                Literal::new_typed_literal(
                    value,
                    Self::iri(metadata.datatype().as_str()),
                )
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn triples(text: &str) -> Vec<Triple> {
        TurtleDocument::new(text).triples().await.expect("Turtle")
    }

    #[tokio::test]
    async fn lowers_language_tags_and_keeps_labels() {
        let read = triples("_:x <urn:p> \"a\"@EN-gb .").await;
        assert_eq!(read[0].subject.to_string(), "_:x");
        assert_eq!(read[0].object.to_string(), "\"a\"@en-gb");
    }

    #[tokio::test]
    async fn anonymous_nodes_of_two_documents_differ() {
        let text = "[] <urn:p> [], [] .";
        let (first, second) = (triples(text).await, triples(text).await);
        assert_eq!(first[0].subject, first[1].subject);
        assert_ne!(first[0].object, first[1].object);
        assert_ne!(first[0].subject, second[0].subject);
    }

    /// The codec labels its own nodes `_-0`, `_-1` and so on.
    #[tokio::test]
    async fn a_label_like_those_of_the_codec_is_still_the_documents_own() {
        let text = "_:_-0 <urn:p> [] .";
        let (first, second) = (triples(text).await, triples(text).await);
        assert_eq!(first[0].subject, second[0].subject);
        assert_ne!(first[0].object, second[0].object);
        assert_ne!(
            first[0].subject.to_string(),
            first[0].object.to_string()
        );
    }

    /// Some editors write one at the start of a file.
    #[tokio::test]
    async fn a_byte_order_mark_is_no_part_of_the_text() {
        let text = "<urn:s> <urn:p> <urn:o> .";
        let marked = format!("\u{FEFF}{text}");
        assert_eq!(triples(&marked).await, triples(text).await);
    }

    #[tokio::test]
    async fn a_name_may_follow_a_blank_node_label_directly() {
        let prefix = "@prefix : <urn:> .";
        assert_eq!(
            triples(&format!("{prefix} _:s:p :o .")).await,
            triples(&format!("{prefix} _:s :p :o .")).await
        );
    }

    #[tokio::test]
    async fn rejects_relative_iris_without_a_base() {
        assert!(
            TurtleDocument::new("<a> <urn:p> 1 .")
                .triples()
                .await
                .is_err()
        );
    }
}
