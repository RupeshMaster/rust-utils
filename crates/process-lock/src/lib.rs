//! Cross-process advisory file locking with bounded acquisition waits.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use fs2::FileExt;

/// Errors returned while acquiring or releasing a file lock.
#[derive(Debug)]
pub enum Error {
    /// An operating-system file operation failed.
    Io(io::Error),
    /// The lock was not acquired before the timeout.
    TimedOut {
        /// Path used for the lock file.
        path: PathBuf,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "file lock operation failed: {error}"),
            Self::TimedOut { path } => {
                write!(formatter, "timed out acquiring lock {}", path.display())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::TimedOut { .. } => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// An exclusive advisory file lock.
///
/// The operating system releases it when the underlying file handle is closed,
/// including when the owning process exits. Keep the lock file in place while
/// any process may be using it.
#[derive(Debug)]
pub struct FileLock {
    file: File,
    path: PathBuf,
}

impl FileLock {
    /// Open or create a lock file and acquire its exclusive lock within timeout.
    ///
    /// The parent directory must already exist. A zero timeout performs one
    /// acquisition attempt without waiting.
    pub fn acquire(path: impl AsRef<Path>, timeout: Duration) -> Result<Self, Error> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&path)?;

        let started = Instant::now();
        loop {
            match FileExt::try_lock_exclusive(&file) {
                Ok(()) => return Ok(Self { file, path }),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if started.elapsed() >= timeout {
                        return Err(Error::TimedOut { path });
                    }

                    let remaining = timeout.saturating_sub(started.elapsed());
                    thread::sleep(Duration::from_millis(10).min(remaining));
                }
                Err(error) => return Err(Error::Io(error)),
            }
        }
    }

    /// Return the lock file path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Explicitly release the lock before dropping this value.
    pub fn unlock(self) -> Result<(), Error> {
        FileExt::unlock(&self.file)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, FileLock};
    use std::time::Duration;

    #[test]
    fn creates_lock_file_and_holds_handle() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("worker.lock");

        let lock = FileLock::acquire(&path, Duration::from_secs(1)).expect("acquire lock");

        assert!(path.exists());
        assert_eq!(lock.path(), path);
        lock.unlock().expect("unlock");
    }

    #[test]
    fn reports_a_contended_lock_after_timeout() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("worker.lock");
        let first = FileLock::acquire(&path, Duration::from_secs(1)).expect("first lock");

        let result = FileLock::acquire(&path, Duration::from_millis(20));
        assert!(matches!(result, Err(Error::TimedOut { .. })));

        drop(first);
        assert!(FileLock::acquire(&path, Duration::from_secs(1)).is_ok());
    }
}
