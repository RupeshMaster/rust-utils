//! Filesystem helpers with explicit bounds and path validation.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use tempfile::NamedTempFile;

/// Errors returned by filesystem guard operations.
#[derive(Debug)]
pub enum Error {
    /// An underlying filesystem operation failed.
    Io(io::Error),
    /// A file exceeded the configured maximum size.
    TooLarge {
        /// Configured byte limit.
        maximum: u64,
    },
    /// A path is not a safe relative path.
    UnsafePath,
    /// The destination does not name a file.
    InvalidDestination,
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "filesystem operation failed: {error}"),
            Self::TooLarge { maximum } => {
                write!(
                    formatter,
                    "input exceeds the configured limit of {maximum} bytes"
                )
            }
            Self::UnsafePath => formatter.write_str("path is not a safe relative path"),
            Self::InvalidDestination => formatter.write_str("destination must name a file"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Write bytes to a temporary file beside the destination, then atomically persist it.
///
/// The destination's parent directory must already exist. The temporary file is
/// flushed and synchronized before it is persisted. Atomic visibility depends on
/// the guarantees of the underlying filesystem and rename implementation. The
/// replacement uses the temporary file's metadata; an existing destination's
/// permissions and other metadata are not preserved.
pub fn atomic_write(destination: impl AsRef<Path>, contents: &[u8]) -> Result<(), Error> {
    let destination = destination.as_ref();
    if destination.file_name().is_none() {
        return Err(Error::InvalidDestination);
    }

    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let mut temporary = NamedTempFile::new_in(parent)?;
    temporary.write_all(contents)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(destination)
        .map_err(|error| Error::Io(error.error))?;

    Ok(())
}

/// Read a file only when its contents fit within the configured maximum byte count.
pub fn read_file_bounded(path: impl AsRef<Path>, maximum_bytes: u64) -> Result<Vec<u8>, Error> {
    let file = File::open(path)?;
    let mut limited = file.take(maximum_bytes.saturating_add(1));
    let mut bytes = Vec::new();
    limited.read_to_end(&mut bytes)?;

    if bytes.len() as u64 > maximum_bytes {
        return Err(Error::TooLarge {
            maximum: maximum_bytes,
        });
    }

    Ok(bytes)
}

/// Validate a path that must remain relative and contain no traversal components.
///
/// This is a lexical validation helper, not a defense against symlink or TOCTOU
/// attacks performed between validation and a later filesystem operation.
pub fn validate_relative_path(path: impl AsRef<Path>) -> Result<PathBuf, Error> {
    let path = path.as_ref();
    let text = path.as_os_str().to_string_lossy();

    if text.is_empty()
        || text.contains('\0')
        || text.contains('\\')
        || text.contains(':')
        || path.is_absolute()
    {
        return Err(Error::UnsafePath);
    }

    for component in path.components() {
        match component {
            Component::Normal(_) => {}
            _ => return Err(Error::UnsafePath),
        }
    }

    Ok(path.to_path_buf())
}

/// Validate an untrusted archive entry name and return it as a relative path.
///
/// Backslashes, drive prefixes, alternate data stream separators, absolute
/// paths, and traversal components are rejected on every host operating system.
pub fn validate_archive_entry(name: &str) -> Result<PathBuf, Error> {
    if name.is_empty()
        || name.contains('\0')
        || name.contains('\\')
        || name.contains(':')
        || name.starts_with('/')
    {
        return Err(Error::UnsafePath);
    }

    let parts: Vec<&str> = name.split('/').collect();
    if parts
        .iter()
        .any(|part| part.is_empty() || *part == "." || *part == "..")
    {
        return Err(Error::UnsafePath);
    }

    validate_relative_path(name)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{
        Error, atomic_write, read_file_bounded, validate_archive_entry, validate_relative_path,
    };

    #[test]
    fn atomic_write_replaces_destination_contents() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("settings.json");

        atomic_write(&path, b"first").expect("first write");
        atomic_write(&path, b"second").expect("replacement");

        assert_eq!(fs::read(path).expect("read file"), b"second");
    }

    #[test]
    fn bounded_read_rejects_oversized_content() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("payload.bin");
        fs::write(&path, b"12345").expect("write fixture");

        assert!(matches!(
            read_file_bounded(path, 4),
            Err(Error::TooLarge { maximum: 4 })
        ));
    }

    #[test]
    fn validates_relative_and_archive_paths() {
        assert!(validate_relative_path("data/config.json").is_ok());
        assert!(validate_relative_path("../secret").is_err());
        assert!(validate_relative_path("C:/outside.txt").is_err());
        assert!(validate_relative_path("nested\\outside.txt").is_err());
        assert!(validate_archive_entry("images/icon.png").is_ok());
        assert!(validate_archive_entry("../outside.txt").is_err());
        assert!(validate_archive_entry("C:/outside.txt").is_err());
        assert!(validate_archive_entry("nested\\outside.txt").is_err());
    }
}
