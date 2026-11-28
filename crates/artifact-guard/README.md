# rsutil-artifact

Verify artifact integrity and authenticity without loading large files into memory. Includes SHA-256 hashing, bounded streaming verification, Ed25519 signature verification, and SemVer requirement checks.

## Install

~~~toml
[dependencies]
rsutil-artifact = "0.1.0"
~~~

## Usage

~~~rust
use rsutil_artifact::{sha256_hex, verify_sha256_hex, version_satisfies};

let payload = b"release artifact";
let checksum = sha256_hex(payload);
verify_sha256_hex(payload, &checksum)?;
assert!(version_satisfies("1.4.2", "^1.4")?);
# Ok::<(), rsutil_artifact::Error>(())
~~~

For large files, use the streaming helpers sha256_reader, sha256_file, verify_sha256_reader, or verify_sha256_file and supply a maximum byte count.

For authenticity, verify an Ed25519 signature using a public key obtained through a trusted channel. A checksum alone detects modification only when the expected digest itself is trusted. This crate does not download assets, retrieve keys, or decide which key is trusted.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
