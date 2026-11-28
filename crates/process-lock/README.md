# rsutil-lock

Exclusive advisory file locks shared by processes on the same host, with a bounded acquisition timeout.

## Install

~~~toml
[dependencies]
rsutil-lock = "0.1"
~~~

## Public API

FileLock::acquire(path, timeout) opens/creates the lock file and waits for an exclusive OS lock. path() returns the path. unlock(self) releases explicitly; dropping the value closes the handle and releases the OS lock. Error variants: Io(io::Error), TimedOut { path }. Parent directory must exist. Zero timeout makes one immediate acquisition attempt.

## Usage

~~~rust
use rsutil_lock::FileLock;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lock = FileLock::acquire("/var/lib/my-app/update.lock", Duration::from_secs(5))?;
    println!("holding {}", lock.path().display());
    lock.unlock()?;
    Ok(())
}
~~~

## Errors and recovery

| Error | Meaning | Recovery |
| --- | --- | --- |
| Io(source) | Open or OS lock operation failed. | Check parent directory, permissions, filesystem support, and OS error. |
| TimedOut { path } | Another process held the lock until timeout. | Inspect holder, wait/retry, or increase timeout if appropriate. |

This is advisory, not mandatory access control. Cooperating processes must use the same stable path and protocol. Do not assume identical guarantees on all network filesystems or across hosts. Do not delete/recreate a lock file while processes may use it.
