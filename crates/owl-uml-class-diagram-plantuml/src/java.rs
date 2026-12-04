//! The Java runtime PlantUML runs on.
use {
    crate::Error,
    std::{
        env,
        ffi::OsString,
        path::{Path, PathBuf},
    },
};

/// The environment variable naming a Java home that takes precedence over
/// `JAVA_HOME`.
pub const JAVA_HOME_OVERRIDE: &str = "OWL_UML_JAVA_HOME";

/// A Java runtime with a `java` launcher.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JavaRuntime {
    launcher: PathBuf,
    home:     Option<PathBuf>,
}
impl JavaRuntime {
    /// The runtime in the Java home `home`.
    pub fn from_home(home: PathBuf) -> Result<Self, Error> {
        let launcher = home.join("bin").join(executable("java"));
        if launcher.is_file() {
            Ok(Self { launcher, home: Some(home) })
        } else {
            Err(Error::JavaLauncher(launcher))
        }
    }

    /// The preinstalled runtime: [`JAVA_HOME_OVERRIDE`], then `JAVA_HOME`,
    /// then `java` on `PATH`.
    pub fn detect() -> Result<Self, Error> {
        Self::detect_in(|name| env::var_os(name))
    }

    /// [`Self::detect`] over an explicit environment.
    pub fn detect_in(
        variable: impl Fn(&str) -> Option<OsString>,
    ) -> Result<Self, Error> {
        for name in [JAVA_HOME_OVERRIDE, "JAVA_HOME"] {
            if let Some(home) = variable(name).filter(|v| !v.is_empty()) {
                return Self::from_home(PathBuf::from(home));
            }
        }
        let path = variable("PATH").ok_or(Error::JavaMissing)?;
        env::split_paths(&path)
            .map(|directory| directory.join(executable("java")))
            .find(|candidate| candidate.is_file())
            .map(|launcher| Self { launcher, home: None })
            .ok_or(Error::JavaMissing)
    }

    /// The `java` launcher.
    pub fn launcher(&self) -> &Path { &self.launcher }

    /// The Java home, when known.
    pub fn home(&self) -> Option<&Path> { self.home.as_deref() }
}
/// `name` with the platform's executable suffix.
pub(crate) fn executable(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    }
}
