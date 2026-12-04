//! Rendered SVG: provenance stripped and node link placeholders resolved.
use crate::Error;

/// The largest accepted SVG.
pub const MAX_SVG_BYTES: u64 = 4 * 1024 * 1024;
/// The placeholder link prefix written for diagram nodes.
pub const NODE_LINK: &str = "./owl-uml-node/n";

/// An SVG document produced by PlantUML.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Svg(String);
impl Svg {
    /// Validate PlantUML output and remove its `<?plantuml …?>` processing
    /// instruction.
    pub(crate) fn from_plantuml(bytes: &[u8]) -> Result<Self, Error> {
        let source = std::str::from_utf8(bytes)
            .map_err(|e| Error::Protocol(e.to_string()))?;
        if source.starts_with("ERROR") {
            return Err(Error::Rejected(
                source.chars().take(4096).collect(),
            ));
        }
        let mut result = String::with_capacity(source.len());
        let mut offset = 0;
        let mut instructions = 0;
        for token in xmlparser::Tokenizer::from(source) {
            let token = token.map_err(|e| Error::Protocol(e.to_string()))?;
            if let xmlparser::Token::ProcessingInstruction {
                target,
                span,
                ..
            } = token
            {
                instructions += 1;
                if instructions > 1 || target.as_str() != "plantuml" {
                    return Err(Error::Protocol(
                        "unsupported SVG processing instruction".to_owned(),
                    ));
                }
                result.push_str(&source[offset..span.start()]);
                offset = span.end();
            }
        }
        result.push_str(&source[offset..]);
        if !result.contains("<svg") {
            return Err(Error::Protocol("no SVG element".to_owned()));
        }
        Ok(Self(result))
    }

    /// The SVG text.
    pub fn as_str(&self) -> &str { &self.0 }

    /// Replace each `./owl-uml-node/n<index>` link placeholder with the
    /// hyperlink `link(index)` returns, XML-escaped, or remove the link when
    /// it returns `None`. Titles become the same text.
    pub fn resolve_links(
        mut self,
        nodes: usize,
        link: impl Fn(usize) -> Option<String>,
    ) -> Self {
        // Highest index first, so `n1` never matches inside `n10`.
        for index in (0..nodes).rev() {
            let placeholder = format!("{NODE_LINK}{index}");
            let target = link(index).map(|value| xml(&value));
            for name in ["xlink:href", "href", "xlink:title", "title"] {
                let original = format!("{name}=\"{placeholder}\"");
                let replacement = target
                    .as_ref()
                    .map(|value| format!("{name}=\"{value}\""))
                    .unwrap_or_default();
                self.0 = self.0.replace(&original, &replacement);
            }
        }
        self
    }
}
impl From<Svg> for String {
    fn from(svg: Svg) -> Self { svg.0 }
}
fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
