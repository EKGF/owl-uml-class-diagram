//! UML constraints and property modifiers written in braces.
use std::fmt;

/// One constraint or modifier, drawn as `{text}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tag {
    /// A count or filler restricted to the named class.
    Qualified,
    /// The member narrows an inherited property of the same name.
    Redefines,
    /// The restriction is stated by an equivalence and defines the class.
    Defining,
    /// Every value lies in the filler.
    AllValues,
    /// Exactly one of several alternatives holds.
    Xor,
    /// The related classes share no individuals.
    Disjoint,
    /// The subclasses together cover their parent.
    Complete,
    /// Derived by reasoning rather than asserted.
    Inferred,
    /// The property has exactly this value.
    HasValue(String),
    /// No value of the property may exist, optionally only within a filler.
    No {
        /// The prohibited property.
        property: String,
        /// The filler that alone is excluded.
        filler:   Option<String>,
    },
    /// The class excludes the individuals of another class.
    Not(String),
    /// Any other constraint, written verbatim between the braces.
    Text(String),
}
impl Tag {
    /// The text between the braces.
    pub fn text(&self) -> String {
        match self {
            Self::Qualified => "qualified".into(),
            Self::Redefines => "redefines".into(),
            Self::Defining => "defining".into(),
            Self::AllValues => "all values".into(),
            Self::Xor => "xor".into(),
            Self::Disjoint => "disjoint".into(),
            Self::Complete => "complete".into(),
            Self::Inferred => "inferred".into(),
            Self::HasValue(value) => format!("= {value}"),
            Self::No { property, filler: None } => format!("no {property}"),
            Self::No { property, filler: Some(filler) } => {
                format!("no {property} in {filler}")
            },
            Self::Not(class) => format!("not {class}"),
            Self::Text(text) => text.clone(),
        }
    }

    /// Several tags as one brace group, `{a, b}`; empty for none.
    pub fn group(tags: &[Tag]) -> String {
        if tags.is_empty() {
            return String::new();
        }
        let texts: Vec<String> = tags.iter().map(Tag::text).collect(); // bounded: tags per element are capped.
        format!("{{{}}}", texts.join(", "))
    }
}
impl fmt::Display for Tag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{{{}}}", self.text())
    }
}
