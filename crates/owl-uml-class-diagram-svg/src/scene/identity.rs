//! Identities of drawn boxes and the hyperlinks they carry.
use {crate::Error, std::fmt};

/// The identity of one box in a scene: an IRI or a synthetic name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoxId(String);
impl BoxId {
    /// A box identity; empty or oversized identities are rejected.
    pub fn try_new(id: impl Into<String>) -> Result<Self, Error> {
        let id = id.into();
        if id.is_empty() || id.len() > 2048 {
            return Err(Error::Identity(id));
        }
        Ok(Self(id))
    }

    /// The identity text.
    pub fn as_str(&self) -> &str { &self.0 }
}
impl fmt::Display for BoxId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A hyperlink target: an HTTP(S) URL, a fragment or a relative reference.
/// Any other scheme, such as `javascript:`, is rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link(String);
impl Link {
    /// A validated hyperlink.
    pub fn try_new(target: impl Into<String>) -> Result<Self, Error> {
        let target = target.into();
        if target.is_empty() ||
            target.len() > 2048 ||
            target.chars().any(|c| c.is_control() || c.is_whitespace()) ||
            !Self::allowed_scheme(&target)
        {
            return Err(Error::Link(target));
        }
        Ok(Self(target))
    }

    /// The link target.
    pub fn as_str(&self) -> &str { &self.0 }

    fn allowed_scheme(target: &str) -> bool {
        let scheme_end = target.find(':');
        let path_start = target.find(['/', '?', '#']);
        match (scheme_end, path_start) {
            (Some(colon), Some(path)) if colon > path => true,
            (Some(colon), _) => {
                let scheme = target[..colon].to_ascii_lowercase();
                scheme == "http" || scheme == "https"
            },
            (None, _) => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Link;

    #[test]
    fn only_web_fragment_and_relative_links_are_accepted() {
        for good in ["https://example.org/a#b", "#Person", "../x/y", "HTTP://a"]
        {
            assert!(Link::try_new(good).is_ok(), "{good}");
        }
        for bad in ["javascript:alert(1)", "data:text/html,x", "", "a b"] {
            assert!(Link::try_new(bad).is_err(), "{bad}");
        }
    }
}
