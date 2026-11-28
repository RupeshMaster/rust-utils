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
                Err(error) if is_lock_contention(&error) => {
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

fn is_lock_contention(error: &io::Error) -> bool {
    if error.kind() == io::ErrorKind::WouldBlock {
        return true;
    }

    #[cfg(windows)]
    {
        // LockFileEx reports a conflicting lock as ERROR_LOCK_VIOLATION
        // (33), which Rust currently exposes as ErrorKind::Uncategorized.
        matches!(error.raw_os_error(), Some(32) | Some(33))
    }

    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, FileLock};
    use std::fs;
    use std::process::Command;
    use std::thread;
    use std::time::{Duration, Instant};

    const HELPER_PATH_ENV: &str = "RUST_UTILS_PROCESS_LOCK_HELPER_PATH";
    const HELPER_READY_ENV: &str = "RUST_UTILS_PROCESS_LOCK_HELPER_READY";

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
    fn reports_a_contended_lock_after_timeout_across_processes() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("worker.lock");
        let ready = directory.path().join("worker.ready");

        // Test-only: relaunch the test harness to verify genuine OS-level
        // lock contention between separate processes. Production code never
        // consults the current executable path.
        let test_executable = std::env::current_exe().expect("test executable"); // nosemgrep: rust.lang.security.current-exe.current-exe
        let mut child = Command::new(test_executable)
            .args(["--exact", "tests::child_process_lock_helper", "--nocapture"])
            .env(HELPER_PATH_ENV, &path)
            .env(HELPER_READY_ENV, &ready)
            .spawn()
            .expect("spawn lock holder");

        let ready_deadline = Instant::now() + Duration::from_secs(5);
        while !ready.exists() && Instant::now() < ready_deadline {
            if let Some(status) = child.try_wait().expect("check helper process") {
                panic!("lock helper exited before acquiring the lock: {status}");
            }
            thread::sleep(Duration::from_millis(5));
        }

        assert!(
            ready.exists(),
            "lock helper did not acquire the lock in time"
        );

        let result = FileLock::acquire(&path, Duration::from_millis(80));
        assert!(
            matches!(result, Err(Error::TimedOut { .. })),
            "expected a timeout while another process holds the lock, got {result:?}"
        );

        let status = child.wait().expect("wait for lock helper");
        assert!(status.success(), "lock helper failed: {status}");
    }

    #[test]
    fn child_process_lock_helper() {
        let Some(path) = std::env::var_os(HELPER_PATH_ENV) else {
            return;
        };
        let ready = std::env::var_os(HELPER_READY_ENV).expect("helper ready path");

        let lock = FileLock::acquire(path, Duration::from_secs(2)).expect("helper acquires lock");
        fs::write(ready, b"ready").expect("write ready marker");
        thread::sleep(Duration::from_millis(500));
        drop(lock);
    }
}
