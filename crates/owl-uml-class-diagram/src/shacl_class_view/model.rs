//! The SHACL shapes that constrain one class.
use oxrdf::{NamedNode, Term};
pub(crate) const SH: &str = "http://www.w3.org/ns/shacl#";

pub(crate) struct Property {
    pub(crate) id:    NamedNode,
    pub(crate) paths: Vec<Term>, /* bounded: at most sixty-four facts per
                                  * property shape. */
    pub(crate) facts: Vec<(NamedNode, Term)>,
}
pub(crate) struct Shape {
    pub(crate) id:         NamedNode,
    pub(crate) properties: Vec<Property>, /* bounded: thirty-two property
                                           * shapes. */
}
