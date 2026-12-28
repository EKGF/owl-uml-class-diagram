//! Bounded, checksum-verified downloads into a cache directory.
use {
    crate::Error,
    sha2::{Digest, Sha256},
    std::{
        fs,
        io::{Read, Write},
        path::Path,
    },
};

/// A SHA-256 digest in lowercase hex.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sha256Digest(String);
impl Sha256Digest {
    /// A digest from 64 hex digits.
    pub fn try_new(hex: &str) -> Result<Self, Error> {
        let hex = hex.trim().to_ascii_lowercase();
        if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            Ok(Self(hex))
        } else {
            Err(Error::Protocol(format!(
                "not a SHA-256 digest: {hex}"
            )))
        }
    }

    /// The hex digits.
    pub fn as_str(&self) -> &str { &self.0 }

    /// The digest of the file at `path`, bounded by `limit` bytes.
    pub(crate) fn of_file(path: &Path, limit: u64) -> Result<Self, Error> {
        let file = fs::File::open(path).map_err(Error::io(format!(
            "cannot read {}",
            path.display()
        )))?;
        let mut hasher = Sha256::new();
        let mut reader = file.take(limit + 1);
        let mut buffer = [0_u8; 64 * 1024];
        let mut total = 0_u64;
        loop {
            let count = reader.read(&mut buffer).map_err(Error::io(
                format!("cannot read {}", path.display()),
            ))?;
            if count == 0 {
                break;
            }
            total += count as u64;
            if total > limit {
                return Err(Error::TooLarge { what: "artifact", limit });
            }
            hasher.update(&buffer[..count]);
        }
        Ok(Self(hex::encode(hasher.finalize())))
    }

    /// Fail unless the file at `path` has this digest.
    pub(crate) fn verify(
        &self,
        path: &Path,
        what: &str,
        limit: u64,
    ) -> Result<(), Error> {
        let actual = Self::of_file(path, limit)?;
        if actual == *self {
            Ok(())
        } else {
            Err(Error::Checksum {
                what:     what.to_owned(),
                expected: self.0.clone(),
                actual:   actual.0,
            })
        }
    }
}

/// Download `url` to `target` unless it is already there, verifying
/// `digest`; a partial download never replaces `target`.
pub(crate) fn fetch(
    url: &str,
    target: &Path,
    digest: &Sha256Digest,
    limit: u64,
) -> Result<(), Error> {
    if target.is_file() {
        return digest.verify(target, url, limit);
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(Error::io(format!(
            "cannot create {}",
            parent.display()
        )))?;
    }
    let pending = target.with_extension("download");
    let result = write(url, &pending, limit)
        .and_then(|()| digest.verify(&pending, url, limit))
        .and_then(|()| {
            fs::rename(&pending, target).map_err(Error::io(format!(
                "cannot move {} into place",
                pending.display()
            )))
        });
    if result.is_err() {
        // The partial file is not reusable; its removal may already have
        // happened, which is harmless.
        let _ = fs::remove_file(&pending);
    }
    result
}
fn write(url: &str, pending: &Path, limit: u64) -> Result<(), Error> {
    let response = ureq::get(url).call().map_err(|error| {
        Error::Download {
            url:     url.to_owned(),
            message: error.to_string(),
        }
    })?;
    let mut reader = response.into_body().into_reader().take(limit + 1);
    let mut output = fs::File::create(pending).map_err(Error::io(format!(
        "cannot create {}",
        pending.display()
    )))?;
    let mut buffer = [0_u8; 64 * 1024];
    let mut total = 0_u64;
    loop {
        let count = reader.read(&mut buffer).map_err(|error| {
            Error::Download {
                url:     url.to_owned(),
                message: error.to_string(),
            }
        })?;
        if count == 0 {
            break;
        }
        total += count as u64;
        if total > limit {
            return Err(Error::TooLarge { what: "download", limit });
        }
        output
            .write_all(&buffer[..count])
            .map_err(Error::io(format!(
                "cannot write {}",
                pending.display()
            )))?;
    }
    output.sync_all().map_err(Error::io(format!(
        "cannot sync {}",
        pending.display()
    )))
}
