# process-lock

Cross-process advisory file locks using the operating system's file-locking facilities.

## Usage

~~~rust
use std::time::Duration;
use process_lock::FileLock;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lock = FileLock::acquire("state/service.lock", Duration::from_secs(2))?;
    // The lock is held for this scope.
    println!("lock held at {}", lock.path().display());
    drop(lock);
    Ok(())
}
~~~

The parent directory must already exist. Lock files should not be removed or replaced while a lock is held. Locks are advisory: all cooperating processes must use the same locking protocol. The operating system releases the lock when the file handle is closed, including after process termination.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
