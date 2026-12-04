//! One sandboxed, time- and output-bounded PlantUML process.
use {
    crate::Error,
    std::{
        ffi::OsString,
        io::{Read, Write},
        path::PathBuf,
        process::{Child, Command, Stdio},
        thread,
        time::Duration,
    },
    wait_timeout::ChildExt,
};

/// The Java command line that runs the PlantUML jar.
#[derive(Clone, Debug)]
pub(crate) struct Invocation {
    pub launcher:   PathBuf,
    pub home:       Option<PathBuf>,
    pub jar:        PathBuf,
    pub fontconfig: Option<PathBuf>,
    pub timeout:    Duration,
}
impl Invocation {
    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(&self.launcher);
        command.arg("-Djava.awt.headless=true").arg("-Xmx256m");
        if let Some(fontconfig) = &self.fontconfig {
            let mut option = OsString::from("-Dsun.awt.fontconfig=");
            option.push(fontconfig);
            command.arg(option);
        }
        command
            .arg("-jar")
            .arg(&self.jar)
            .args(arguments)
            .env_clear()
            .env("PLANTUML_SECURITY_PROFILE", "SANDBOX")
            .env("PLANTUML_LIMIT_SIZE", "8192")
            .env("LANG", "C.UTF-8")
            .env("TZ", "UTC")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for key in ["PATH", "SYSTEMROOT"] {
            if let Some(value) = std::env::var_os(key) {
                command.env(key, value);
            }
        }
        if let Some(home) = &self.home {
            command.env("JAVA_HOME", home);
        }
        command
    }

    /// Run with `arguments`, `input` on standard input; standard output.
    pub fn run(
        &self,
        arguments: &[&str],
        input: &[u8],
        limit: u64,
    ) -> Result<Vec<u8>, Error> {
        let mut child = self
            .command(arguments)
            .spawn()
            .map_err(Error::io("cannot start Java for PlantUML"))?;
        let stdin = child.stdin.take();
        let input = input.to_vec();
        let writer = thread::spawn(move || {
            if let Some(mut stdin) = stdin {
                stdin.write_all(&input)?;
            }
            Ok::<_, std::io::Error>(())
        });
        let stdout = reader(child.stdout.take(), limit);
        let stderr = reader(child.stderr.take(), 64 * 1024);
        let status = self.wait(&mut child)?;
        writer
            .join()
            .map_err(|_| Error::Protocol("input writer panicked".to_owned()))?
            .map_err(Error::io("cannot write PlantUML input"))?;
        let output = joined(stdout)?;
        let diagnostics = joined(stderr)?;
        if output.len() as u64 > limit {
            return Err(Error::TooLarge { what: "PlantUML output", limit });
        }
        if !status.success() {
            return Err(Error::Rejected(format!(
                "exit {status}: {}{}",
                String::from_utf8_lossy(&output)
                    .chars()
                    .take(4096)
                    .collect::<String>(),
                String::from_utf8_lossy(&diagnostics)
                    .chars()
                    .take(4096)
                    .collect::<String>()
            )));
        }
        Ok(output)
    }

    fn wait(
        &self,
        child: &mut Child,
    ) -> Result<std::process::ExitStatus, Error> {
        match child
            .wait_timeout(self.timeout)
            .map_err(Error::io("cannot wait for PlantUML"))?
        {
            Some(status) => Ok(status),
            None => {
                // The process is abandoned; killing an exited child is
                // harmless.
                let _ = child.kill();
                let _ = child.wait();
                Err(Error::Timeout(self.timeout))
            },
        }
    }
}
type Reader = thread::JoinHandle<std::io::Result<Vec<u8>>>;
fn reader(stream: Option<impl Read + Send + 'static>, limit: u64) -> Reader {
    thread::spawn(move || {
        let mut bytes = Vec::new(); // bounded: `limit` plus one overflow byte.
        if let Some(stream) = stream {
            let mut stream = stream.take(limit + 1);
            stream.read_to_end(&mut bytes)?;
            // Drain the rest so the process never blocks on a full pipe.
            std::io::copy(&mut stream.into_inner(), &mut std::io::sink())?;
        }
        Ok(bytes)
    })
}
fn joined(handle: Reader) -> Result<Vec<u8>, Error> {
    handle
        .join()
        .map_err(|_| Error::Protocol("output reader panicked".to_owned()))?
        .map_err(Error::io("cannot read PlantUML output"))
}
