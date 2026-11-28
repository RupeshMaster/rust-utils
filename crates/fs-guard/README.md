# rsutil-fs

Bounded file reads, temporary-file-based atomic replacement, and lexical validation of relative paths and archive entry names.

## Install

~~~toml
[dependencies]
rsutil-fs = "0.1"
~~~

## Public API

atomic_write(destination, contents) writes/syncs a temporary file beside the destination and persists it. Parent directory must exist; existing destination metadata is not preserved. read_file_bounded(path, maximum_bytes) rejects data larger than the explicit limit. validate_relative_path(path) accepts only non-empty relative paths with normal components. validate_archive_entry(name) rejects absolute paths, traversal/dot/empty components, backslashes, NUL, and colon separators.

Error variants: Io(io::Error), TooLarge { maximum }, UnsafePath, InvalidDestination.

## Usage

~~~rust
use rsutil_fs::{atomic_write, read_file_bounded, validate_archive_entry};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let entry = validate_archive_entry("assets/icon.png")?;
    atomic_write("state/config.json", br#"{"enabled":true}"#)?;
    let bytes = read_file_bounded("state/config.json", 64 * 1024)?;
    println!("{}: {} bytes", entry.display(), bytes.len());
    Ok(())
}
~~~

## Errors and recovery

| Error | Meaning | Recovery |
| --- | --- | --- |
| Io(source) | Filesystem operation failed. | Check parent existence, permissions, free space, open handles, and source error. |
| TooLarge { maximum } | File exceeds read limit. | Choose a justified limit or reject input. |
| UnsafePath | Absolute/traversal path or rejected separator/component. | Reject or normalize the entry; never concatenate untrusted names directly. |
| InvalidDestination | Destination does not name a file. | Supply a filename and an existing parent directory. |

Path validation is lexical only; it does not prevent symlink/TOCTOU races. Atomic visibility depends on filesystem rename semantics and is not a universal crash-durability guarantee.
