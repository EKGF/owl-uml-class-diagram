//! The HTTP client of every download.
use {crate::Error, std::time::Duration, ureq::Agent};

/// Reads from the web, and gives up on a server that does not answer.
pub(crate) struct Client(Agent);
impl Client {
    /// How long to wait for a connection. Without a limit, a server or a
    /// proxy that does not answer blocks the first rendering for as long as
    /// the operating system waits.
    const CONNECT: Duration = Duration::from_secs(30);

    pub(crate) fn new() -> Self {
        Self(
            Agent::config_builder()
                .timeout_connect(Some(Self::CONNECT))
                .build()
                .into(),
        )
    }

    /// The answer to a GET of `url`.
    pub(crate) fn get(&self, url: &str) -> Result<ureq::Body, Error> {
        match self.0.get(url).call() {
            Ok(response) => Ok(response.into_body()),
            Err(error) => Err(Self::refused(url, error)),
        }
    }

    /// The download of `url` failed.
    pub(crate) fn refused(url: &str, error: impl std::fmt::Display) -> Error {
        Error::Download {
            url:     url.to_owned(),
            message: error.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_connection_has_a_time_limit() {
        let limits = Client::new().0.config().timeouts();
        assert_eq!(limits.connect, Some(Duration::from_secs(30)));
    }

    #[test]
    fn a_large_download_may_take_long() {
        let limits = Client::new().0.config().timeouts();
        assert_eq!(limits.global, None);
        assert_eq!(limits.recv_body, None);
    }
}
