# rsutil-artifact

SHA-256 hashing and verification, strict Ed25519 signature verification, and semantic-version requirement checks. Intended for installers, updaters, and artifact downloaders.

## Install

~~~toml
[dependencies]
rsutil-artifact = "0.1"
~~~

## Public API

- sha256_bytes(&[u8]) -> [u8; 32]; sha256_hex(&[u8]) -> String.
- sha256_reader(&mut reader, maximum_bytes) and sha256_file(path, maximum_bytes) perform bounded streaming/file hashing.
- verify_sha256(bytes, &expected), verify_sha256_hex(bytes, expected_hex), verify_sha256_reader(reader, maximum_bytes, &expected), verify_sha256_file(path, maximum_bytes, &expected).
- parse_sha256_hex accepts exactly 64 hexadecimal characters.
- verify_ed25519(message, &public_key, &signature) expects 32 public-key bytes and 64 signature bytes.
- parse_public_key_hex accepts 64 hex characters; parse_signature_hex accepts 128.
- version_satisfies(actual, requirement) parses SemVer and evaluates VersionReq.
- Error variants: Io, TooLarge { maximum }, HashMismatch, InvalidPublicKey, SignatureRejected, InvalidHex, InvalidVersion, InvalidRequirement.

## Usage

~~~rust
use rsutil_artifact::{sha256_hex, verify_sha256_hex, version_satisfies};

fn main() -> Result<(), rsutil_artifact::Error> {
    let payload = b"release artifact";
    let digest = sha256_hex(payload);
    verify_sha256_hex(payload, &digest)?;
    assert!(version_satisfies("1.4.2", "^1.4")?);
    Ok(())
}
~~~

For files choose a deliberate maximum, e.g. sha256_file("dist/app.tar.zst", 512 * 1024 * 1024). The signature verifier checks exact supplied bytes; it does not fetch or establish trust in the public key. The caller must obtain that key from a trusted channel.

## Errors and recovery

| Error | Meaning | Recovery |
| --- | --- | --- |
| Io(source) | Reader/file I/O failed. | Check path, permissions, storage, and source error. |
| TooLarge { maximum } | Input exceeded the explicit bound. | Raise the limit deliberately or reject the artifact. |
| HashMismatch | Actual digest differs. | Re-fetch/rebuild and verify the expected digest's trusted origin. |
| InvalidPublicKey | Invalid Ed25519 public key bytes. | Supply exactly 32 valid bytes. |
| SignatureRejected | Signature does not verify for this key/message. | Check exact message framing and key identity; never bypass. |
| InvalidHex | Wrong hex length or non-hex characters. | Use 64 chars for digest/key and 128 for signature. |
| InvalidVersion | Actual version is not SemVer. | Supply a valid major.minor.patch version. |
| InvalidRequirement | Requirement syntax is invalid. | Use valid syntax such as ^1.4 or >=1.2, <2. |

SHA-256 detects modification, not publisher identity. Signature authenticity depends on trusting the public key. Streaming operations enforce their limit while reading.
