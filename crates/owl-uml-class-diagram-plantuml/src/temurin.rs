//! Provisioning an Eclipse Temurin Java runtime.
use {
    crate::{
        Error,
        JavaRuntime,
        download::{Sha256Digest, fetch},
    },
    serde::Deserialize,
    std::{
        fs,
        path::{Path, PathBuf},
    },
};

const MAX_BYTES: u64 = 256 * 1024 * 1024;
const FEATURE: u32 = 21;

/// Where a Temurin runtime archive comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JreSource {
    /// The latest Temurin 21 JRE listed by an Adoptium API, normally
    /// `https://api.adoptium.net`.
    Adoptium {
        /// The API base URL.
        api: String,
    },
    /// An explicit archive (a mirror or an internal copy) and its digest.
    Archive {
        /// The `.tar.gz` or `.zip` URL.
        url:    String,
        /// Its SHA-256.
        sha256: Sha256Digest,
    },
}
impl Default for JreSource {
    fn default() -> Self {
        Self::Adoptium { api: "https://api.adoptium.net".to_owned() }
    }
}
#[derive(Deserialize)]
struct Asset {
    binary: Binary,
}
#[derive(Deserialize)]
struct Binary {
    package: Package,
}
#[derive(Deserialize)]
struct Package {
    link:     String,
    checksum: String,
}
impl JreSource {
    fn archive(&self) -> Result<(String, Sha256Digest), Error> {
        match self {
            Self::Archive { url, sha256 } => Ok((url.clone(), sha256.clone())),
            Self::Adoptium { api } => {
                let (os, architecture) = platform()?;
                let url = format!(
                    "{}/v3/assets/latest/{FEATURE}/hotspot?\
                     architecture={architecture}&image_type=jre&os={os}&\
                     vendor=eclipse",
                    api.trim_end_matches('/')
                );
                let text = ureq::get(&url)
                    .call()
                    .map_err(|e| download(&url, e))?
                    .into_body()
                    .read_to_string()
                    .map_err(|e| download(&url, e))?;
                let assets: Vec<Asset> = serde_json::from_str(&text)
                    .map_err(|e| download(&url, e))?;
                let package = assets
                    .into_iter()
                    .next()
                    .ok_or(Error::Platform { os, architecture })?
                    .binary
                    .package;
                Ok((
                    package.link,
                    Sha256Digest::try_new(&package.checksum)?,
                ))
            },
        }
    }
}
impl JavaRuntime {
    /// A Temurin runtime unpacked in `cache`, downloading it if needed.
    pub fn provision(cache: &Path, source: &JreSource) -> Result<Self, Error> {
        let (url, digest) = source.archive()?;
        let root = cache.join("temurin").join(digest.as_str());
        let unpacked = root.join("runtime");
        if !unpacked.is_dir() {
            let archive = root.join(
                if url.ends_with(".zip") {
                    "runtime.zip"
                } else {
                    "runtime.tar.gz"
                },
            );
            fetch(&url, &archive, &digest, MAX_BYTES)?;
            unpack(&archive, &root.join("runtime.partial"), &unpacked)?;
        }
        Self::from_home(java_home(&unpacked)?)
    }
}
fn download(url: &str, error: impl std::fmt::Display) -> Error {
    Error::Download {
        url:     url.to_owned(),
        message: error.to_string(),
    }
}
fn platform() -> Result<(&'static str, &'static str), Error> {
    let os = match std::env::consts::OS {
        "linux" => "linux",
        "macos" => "mac",
        "windows" => "windows",
        _ => "unsupported",
    };
    let architecture = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "aarch64",
        _ => "unsupported",
    };
    if os == "unsupported" || architecture == "unsupported" {
        return Err(Error::Platform { os, architecture });
    }
    Ok((os, architecture))
}
fn unpack(archive: &Path, partial: &Path, target: &Path) -> Result<(), Error> {
    if partial.exists() {
        fs::remove_dir_all(partial).map_err(Error::io(format!(
            "cannot clear {}",
            partial.display()
        )))?;
    }
    fs::create_dir_all(partial).map_err(Error::io(format!(
        "cannot create {}",
        partial.display()
    )))?;
    let file = fs::File::open(archive).map_err(Error::io(format!(
        "cannot read {}",
        archive.display()
    )))?;
    if archive.extension().is_some_and(|e| e == "zip") {
        zip::ZipArchive::new(file)
            .and_then(|mut zip| zip.extract(partial))
            .map_err(|e| Error::Archive(e.to_string()))?;
    } else {
        tar::Archive::new(flate2::read::GzDecoder::new(file))
            .unpack(partial)
            .map_err(|e| Error::Archive(e.to_string()))?;
    }
    fs::rename(partial, target).map_err(Error::io(format!(
        "cannot move {}",
        partial.display()
    )))
}
/// The Java home inside an unpacked archive: its single top-level
/// directory, or that directory's `Contents/Home` on macOS.
fn java_home(unpacked: &Path) -> Result<PathBuf, Error> {
    let entries: Vec<PathBuf> = fs::read_dir(unpacked)
        .map_err(Error::io(format!(
            "cannot list {}",
            unpacked.display()
        )))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.is_dir())
        .collect(); // bounded: the archive's top-level entries.
    let [top] = entries.as_slice() else {
        return Err(Error::Archive(
            "expected one top-level directory".to_owned(),
        ));
    };
    let mac = top.join("Contents").join("Home");
    Ok(if mac.is_dir() { mac } else { top.clone() })
}
#[cfg(test)]
mod tests {
    use {
        super::{java_home, unpack},
        crate::Error,
        std::{
            fs,
            io::Write,
            path::{Path, PathBuf},
        },
        zip::write::SimpleFileOptions,
    };

    /// A scratch folder that goes away with the test.
    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("owl-uml-{name}-{}", std::process::id()));
            fs::create_dir_all(&path).expect("scratch folder");
            Self(path)
        }

        /// Pack `files` in a zip and unpack that as a runtime.
        fn unpack_zip(&self, files: &[(&str, &str)]) -> Result<(), Error> {
            let archive = self.0.join("runtime.zip");
            let mut zip = zip::ZipWriter::new(
                fs::File::create(&archive).expect("archive"),
            );
            for (name, text) in files {
                zip.start_file(*name, SimpleFileOptions::default())
                    .expect("entry");
                zip.write_all(text.as_bytes()).expect("content");
            }
            zip.finish().expect("archive");
            unpack(
                &archive,
                &self.0.join("runtime.partial"),
                &self.runtime(),
            )
        }

        fn runtime(&self) -> PathBuf { self.0.join("runtime") }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            // Test scratch space; a leftover directory is harmless.
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_zip_becomes_a_java_home() -> Result<(), Error> {
        let scratch = Scratch::new("zip");
        let release = "JAVA_VERSION=21\n".repeat(200);
        scratch.unpack_zip(&[
            ("jre/release", &release),
            ("jre/bin/java.exe", "java"),
        ])?;
        let home = java_home(&scratch.runtime())?;
        assert_eq!(home, scratch.runtime().join("jre"));
        let read = |path: &Path| fs::read_to_string(path).expect("file");
        assert_eq!(read(&home.join("release")), release);
        assert_eq!(read(&home.join("bin").join("java.exe")), "java");
        Ok(())
    }

    #[test]
    fn a_zip_cannot_write_outside_its_folder() {
        let scratch = Scratch::new("zip-outside");
        let result = scratch
            .unpack_zip(&[("jre/release", "21"), ("../outside", "text")]);
        assert!(
            matches!(result, Err(Error::Archive(_))),
            "{result:?}"
        );
        assert!(!scratch.0.join("outside").exists());
        assert!(!scratch.runtime().exists());
    }
}
