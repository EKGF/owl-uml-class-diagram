//! Render PlantUML source to SVG.
use {
    crate::{
        Error,
        FontMapping,
        JarSource,
        JavaRuntime,
        JreSource,
        PlantUmlJar,
        PlantUmlSource,
        Svg,
        process::Invocation,
        svg::MAX_SVG_BYTES,
    },
    std::{path::Path, time::Duration},
};

/// The default rendering time budget.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// A PlantUML installation: a Java runtime, a jar and, on hosts without
/// fontconfig, a bundled font mapping.
#[derive(Clone, Debug)]
pub struct PlantUmlRenderer {
    invocation: Invocation,
}
impl PlantUmlRenderer {
    /// A renderer running `jar` on `java`.
    pub fn new(java: &JavaRuntime, jar: &PlantUmlJar) -> Self {
        Self {
            invocation: Invocation {
                launcher:   java.launcher().to_owned(),
                home:       java.home().map(Path::to_owned),
                jar:        jar.path().to_owned(),
                fontconfig: None,
                timeout:    DEFAULT_TIMEOUT,
            },
        }
    }

    /// The detected Java runtime, or a provisioned Temurin runtime, with the
    /// pinned jar, all cached in `cache`, plus the font mapping a host
    /// without fontconfig needs.
    pub fn provision(
        cache: &Path,
        jre: &JreSource,
        jar: &JarSource,
    ) -> Result<Self, Error> {
        let java = match JavaRuntime::detect() {
            Ok(java) => java,
            Err(Error::JavaMissing) => JavaRuntime::provision(cache, jre)?,
            Err(error) => return Err(error),
        };
        let renderer = Self::new(&java, &PlantUmlJar::provision(cache, jar)?);
        Ok(if FontMapping::needed() {
            renderer.with_fonts(&FontMapping::install(&cache.join("fonts"))?)
        } else {
            renderer
        })
    }

    /// Map Java's logical fonts with `fonts`.
    pub fn with_fonts(mut self, fonts: &FontMapping) -> Self {
        self.invocation.fontconfig = Some(fonts.path().to_owned());
        self
    }

    /// Fail a render that takes longer than `timeout`.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.invocation.timeout = timeout;
        self
    }

    /// The PlantUML version, read through the preprocessor so that no layout
    /// engine is needed.
    pub fn version(&self) -> Result<String, Error> {
        let bytes = self.invocation.run(
            &["-preproc", "-pipe"],
            b"@startuml\n%version()\n@enduml\n",
            64 * 1024,
        )?;
        let text = String::from_utf8_lossy(&bytes);
        let lines: Vec<&str> = text.lines().collect(); // bounded: 64 KiB.
        match lines.as_slice() {
            ["@startuml", version, "@enduml"]
                if !version.is_empty() &&
                    version.bytes().all(|b| {
                        b.is_ascii_alphanumeric() ||
                            matches!(b, b'.' | b'-' | b'_')
                    }) =>
            {
                Ok((*version).to_owned())
            },
            _ => Err(Error::Protocol(text.chars().take(512).collect())),
        }
    }

    /// Render one diagram to SVG.
    pub fn render_svg(&self, source: &PlantUmlSource) -> Result<Svg, Error> {
        let mut input = source.as_str().as_bytes().to_vec();
        if !input.ends_with(b"\n") {
            input.push(b'\n');
        }
        let bytes = self.invocation.run(
            &["-pipe", "-tsvg", "-charset", "UTF-8", "-nometadata"],
            &input,
            MAX_SVG_BYTES,
        )?;
        Svg::from_plantuml(&bytes)
    }
}
