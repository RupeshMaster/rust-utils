# rsutil-fs

Filesystem helpers for bounded reads, atomic file replacement, and rejecting unsafe relative paths.

## Install

~~~toml
[dependencies]
rsutil-fs = "0.1.0"
~~~

## Usage

~~~rust
use rsutil_fs::{atomic_write, read_file_bounded, validate_archive_entry};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    atomic_write("settings.json", br#"{"enabled":true}"#)?;
    let bytes = read_file_bounded("settings.json", 4 * 1024)?;
    assert!(validate_archive_entry("images/icon.png").is_ok());
    assert!(validate_archive_entry("../outside.txt").is_err());
    println!("{} bytes", bytes.len());
    Ok(())
}
~~~

## Security contract

- Atomic replacement uses a temporary file in the destination directory and a rename/persist operation. The destination directory must already exist.
- Bounded reads stop when the configured maximum is exceeded.
- Archive entry validation rejects absolute paths, parent traversal, Windows-style separators, drive/alternate-stream syntax, and empty path components.
- Path validation is lexical. It does not by itself prevent symlink races or make a later path-based open safe against concurrent filesystem changes. Use directory-handle-relative APIs for adversarial concurrent environments.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
