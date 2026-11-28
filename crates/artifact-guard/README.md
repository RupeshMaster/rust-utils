# artifact-guard

Verify artifact integrity and authenticity using SHA-256 and Ed25519, and validate semantic-version requirements.

## Usage

~~~rust
use artifact_guard::{sha256_bytes, verify_sha256, version_satisfies};

let payload = b"release artifact";
let digest = sha256_bytes(payload);
verify_sha256(payload, &digest)?;
assert!(version_satisfies("1.4.2", "^1.4")?);
# Ok::<(), artifact_guard::Error>(())
~~~

For authenticity, verify an Ed25519 signature using a public key obtained through a trusted channel. A checksum alone detects modification only when the expected digest itself is trusted. This crate does not download assets, retrieve keys, or decide which key is trusted.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
