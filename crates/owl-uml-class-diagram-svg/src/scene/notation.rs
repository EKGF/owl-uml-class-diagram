//! Parsing the projection's textual multiplicities and tags.
use {
    super::Tag,
    crate::Error,
    owl_uml_class_diagram::{Cardinality, Multiplicity},
};

/// A UML multiplicity written as `n`, `*`, `n..m` or `n..*`.
pub(super) fn multiplicity(text: &str) -> Result<Multiplicity, Error> {
    let invalid = || Error::Multiplicity(text.to_owned());
    let bound = |s: &str| s.parse::<u64>().map_err(|_| invalid());
    let (lower, upper) = match text.split_once("..") {
        Some((lower, "*")) => (bound(lower)?, None),
        Some((lower, upper)) => (bound(lower)?, Some(bound(upper)?)),
        None if text == "*" => (0, None),
        None => {
            let count = bound(text)?;
            (count, Some(count))
        },
    };
    Cardinality::try_new(lower, upper)
        .and_then(Cardinality::multiplicity)
        .ok_or_else(invalid)
}

/// A constraint tag by its text between the braces.
pub(super) fn tag(text: &str) -> Tag {
    match text {
        "qualified" => Tag::Qualified,
        "redefines" => Tag::Redefines,
        "defining" => Tag::Defining,
        "all values" => Tag::AllValues,
        "xor" => Tag::Xor,
        "disjoint" => Tag::Disjoint,
        "complete" => Tag::Complete,
        "inferred" => Tag::Inferred,
        other => Tag::Text(other.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::multiplicity;

    #[test]
    fn projection_multiplicities_round_trip() {
        for text in ["1", "*", "0..1", "1..*", "2..5"] {
            assert_eq!(multiplicity(text).unwrap().to_string(), text);
        }
        for bad in ["", "x", "3..1", "0", "1..x"] {
            assert!(multiplicity(bad).is_err(), "{bad}");
        }
    }
}
