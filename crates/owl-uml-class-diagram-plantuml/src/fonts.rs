//! Java font mapping for hosts without fontconfig.
//!
//! Temurin bundles FreeType but asks the system fontconfig library for its
//! fonts. A rootless Linux host without fontconfig, or without any installed
//! font, fails with "Fontconfig head is null". Java then needs an explicit
//! `fontconfig.properties` mapping its logical fonts to font files. This
//! crate bundles the metric-compatible Liberation fonts (SIL OFL 1.1) for
//! that mapping, so no download and no system change are needed.
use {
    crate::Error,
    std::{
        fs,
        path::{Path, PathBuf},
        process::{Command, Stdio},
    },
};

/// Physical family of each Java logical font.
const LOGICAL: [(&str, &str); 5] = [
    ("serif", "Serif"),
    ("sansserif", "Sans"),
    ("monospaced", "Mono"),
    ("dialog", "Sans"),
    ("dialoginput", "Mono"),
];
/// Java style, file style and name style.
const STYLES: [(&str, &str, &str); 4] = [
    ("plain", "Regular", ""),
    ("bold", "Bold", " Bold"),
    ("italic", "Italic", " Italic"),
    ("bolditalic", "BoldItalic", " Bold Italic"),
];
macro_rules! face {
    ($file:literal) => {
        (
            $file,
            include_bytes!(concat!("../fonts/", $file)).as_slice(),
        )
    };
}
const FACES: [(&str, &[u8]); 12] = [
    face!("LiberationMono-Regular.ttf"),
    face!("LiberationMono-Bold.ttf"),
    face!("LiberationMono-Italic.ttf"),
    face!("LiberationMono-BoldItalic.ttf"),
    face!("LiberationSans-Regular.ttf"),
    face!("LiberationSans-Bold.ttf"),
    face!("LiberationSans-Italic.ttf"),
    face!("LiberationSans-BoldItalic.ttf"),
    face!("LiberationSerif-Regular.ttf"),
    face!("LiberationSerif-Bold.ttf"),
    face!("LiberationSerif-Italic.ttf"),
    face!("LiberationSerif-BoldItalic.ttf"),
];

/// A `fontconfig.properties` file Java reads with `-Dsun.awt.fontconfig`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontMapping {
    path: PathBuf,
}
impl FontMapping {
    /// Whether Java on this host cannot obtain fonts from fontconfig.
    pub fn needed() -> bool {
        if !cfg!(target_os = "linux") {
            return false;
        }
        match Command::new("fc-list")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
        {
            Ok(output) => {
                !output.status.success() ||
                    output.stdout.iter().all(u8::is_ascii_whitespace)
            },
            Err(_) => true,
        }
    }

    /// Write the bundled faces under `directory` and their Java mapping.
    pub fn install(directory: &Path) -> Result<Self, Error> {
        let text = directory.to_string_lossy();
        if text.contains(['\\', '\r', '\n']) && !cfg!(windows) {
            return Err(Error::UnsafePath(directory.to_owned()));
        }
        fs::create_dir_all(directory).map_err(Error::io(format!(
            "cannot create {}",
            directory.display()
        )))?;
        for (file, bytes) in FACES {
            let target = directory.join(file);
            if fs::read(&target).ok().as_deref() != Some(bytes) {
                fs::write(&target, bytes).map_err(Error::io(format!(
                    "cannot write {}",
                    target.display()
                )))?;
            }
        }
        let path = directory.join("fontconfig.properties");
        fs::write(&path, Self::properties(directory)).map_err(Error::io(
            format!("cannot write {}", path.display()),
        ))?;
        Ok(Self { path })
    }

    /// The mapping file.
    pub fn path(&self) -> &Path { &self.path }

    fn properties(directory: &Path) -> String {
        let mut lines = vec![
            "version=1".to_owned(),
            "sequence.allfonts=latin-1".to_owned(),
        ];
        for (logical, family) in LOGICAL {
            for (style, _, name) in STYLES {
                lines.push(format!(
                    "{logical}.{style}.latin-1=Liberation {family}{name}"
                ));
            }
        }
        for family in ["Mono", "Sans", "Serif"] {
            for (_, file, name) in STYLES {
                let key =
                    format!("Liberation {family}{name}").replace(' ', "_");
                let path = directory
                    .join(format!("Liberation{family}-{file}.ttf"))
                    .to_string_lossy()
                    .replace('\\', "/");
                lines.push(format!("filename.{key}={path}"));
            }
        }
        lines.join("\n") + "\n"
    }
}
