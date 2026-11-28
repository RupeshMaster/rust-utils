//! Artifact hashing, Ed25519 signature verification, and SemVer requirement checks.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use ed25519_dalek::VerifyingKey;
use semver::{Version, VersionReq};
use sha2::{Digest, Sha256};

/// Errors returned by artifact verification.
#[derive(Debug)]
pub enum Error {
    /// Reading artifact data failed.
    Io(io::Error),
    /// Input exceeded the configured maximum length.
    TooLarge {
        /// Maximum permitted input size.
        maximum: u64,
    },
    /// A SHA-256 digest did not match the expected value.
    HashMismatch,
    /// The public key bytes did not encode a valid Ed25519 key.
    InvalidPublicKey,
    /// The supplied Ed25519 signature was rejected.
    SignatureRejected,
    /// A hexadecimal value did not have the expected format.
    InvalidHex,
    /// A semantic version could not be parsed.
    InvalidVersion,
    /// A semantic version requirement could not be parsed.
    InvalidRequirement,
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "artifact read failed: {error}"),
            Self::TooLarge { maximum } => {
                write!(
                    formatter,
                    "artifact exceeds maximum size of {maximum} bytes"
                )
            }
            Self::HashMismatch => formatter.write_str("SHA-256 digest mismatch"),
            Self::InvalidPublicKey => formatter.write_str("invalid Ed25519 public key"),
            Self::SignatureRejected => formatter.write_str("Ed25519 signature verification failed"),
            Self::InvalidHex => formatter.write_str("invalid hexadecimal encoding"),
            Self::InvalidVersion => formatter.write_str("invalid semantic version"),
            Self::InvalidRequirement => formatter.write_str("invalid semantic version requirement"),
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

/// Calculate the SHA-256 digest of an in-memory byte slice.
pub fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Return the lowercase hexadecimal SHA-256 digest of an in-memory byte slice.
pub fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(64);

    for byte in sha256_bytes(bytes) {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }

    output
}

/// Calculate the SHA-256 digest of a reader, stopping if maximum_bytes is exceeded.
pub fn sha256_reader<R: Read>(reader: &mut R, maximum_bytes: u64) -> Result<[u8; 32], Error> {
    let mut hasher = Sha256::new();
    let mut total = 0_u64;
    let mut buffer = [0_u8; 16 * 1024];

    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }

        total = total.saturating_add(count as u64);
        if total > maximum_bytes {
            return Err(Error::TooLarge {
                maximum: maximum_bytes,
            });
        }

        hasher.update(&buffer[..count]);
    }

    Ok(hasher.finalize().into())
}

/// Calculate the SHA-256 digest of a file with an explicit maximum size.
pub fn sha256_file(path: impl AsRef<Path>, maximum_bytes: u64) -> Result<[u8; 32], Error> {
    sha256_reader(&mut File::open(path)?, maximum_bytes)
}

/// Verify that bytes match the expected SHA-256 digest.
pub fn verify_sha256(bytes: &[u8], expected: &[u8; 32]) -> Result<(), Error> {
    if &sha256_bytes(bytes) == expected {
        Ok(())
    } else {
        Err(Error::HashMismatch)
    }
}

/// Parse a SHA-256 digest from exactly 64 hexadecimal characters.
pub fn parse_sha256_hex(value: &str) -> Result<[u8; 32], Error> {
    decode_hex(value)
}

/// Verify a payload against a lowercase or uppercase hexadecimal SHA-256 digest.
pub fn verify_sha256_hex(bytes: &[u8], expected_hex: &str) -> Result<(), Error> {
    let expected = parse_sha256_hex(expected_hex)?;
    verify_sha256(bytes, &expected)
}

/// Verify a reader against an expected digest without buffering the whole input.
pub fn verify_sha256_reader<R: Read>(
    reader: &mut R,
    maximum_bytes: u64,
    expected: &[u8; 32],
) -> Result<(), Error> {
    if &sha256_reader(reader, maximum_bytes)? == expected {
        Ok(())
    } else {
        Err(Error::HashMismatch)
    }
}

/// Verify a file against an expected digest with an explicit maximum size.
pub fn verify_sha256_file(
    path: impl AsRef<Path>,
    maximum_bytes: u64,
    expected: &[u8; 32],
) -> Result<(), Error> {
    if &sha256_file(path, maximum_bytes)? == expected {
        Ok(())
    } else {
        Err(Error::HashMismatch)
    }
}

/// Verify an Ed25519 signature over the exact supplied message bytes.
///
/// The caller is responsible for obtaining the public key from a trusted source
/// and for defining exactly which bytes are signed.
pub fn verify_ed25519(
    message: &[u8],
    public_key: &[u8; 32],
    signature: &[u8; 64],
) -> Result<(), Error> {
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| Error::InvalidPublicKey)?;
    let signature = ed25519_dalek::Signature::from_bytes(signature);

    key.verify_strict(message, &signature)
        .map_err(|_| Error::SignatureRejected)
}

/// Decode a 32-byte public key from a 64-character hexadecimal string.
pub fn parse_public_key_hex(value: &str) -> Result<[u8; 32], Error> {
    decode_hex(value)
}

/// Decode a 64-byte signature from a 128-character hexadecimal string.
pub fn parse_signature_hex(value: &str) -> Result<[u8; 64], Error> {
    decode_hex(value)
}

/// Return whether actual satisfies the supplied SemVer requirement.
pub fn version_satisfies(actual: &str, requirement: &str) -> Result<bool, Error> {
    let version = Version::parse(actual).map_err(|_| Error::InvalidVersion)?;
    let requirement = VersionReq::parse(requirement).map_err(|_| Error::InvalidRequirement)?;

    Ok(requirement.matches(&version))
}

fn decode_hex<const N: usize>(value: &str) -> Result<[u8; N], Error> {
    let bytes = value.as_bytes();
    if bytes.len() != N * 2 || !bytes.is_ascii() {
        return Err(Error::InvalidHex);
    }

    let mut output = [0_u8; N];
    for (index, output_byte) in output.iter_mut().enumerate() {
        let high = hex_nibble(bytes[index * 2]).ok_or(Error::InvalidHex)?;
        let low = hex_nibble(bytes[index * 2 + 1]).ok_or(Error::InvalidHex)?;
        *output_byte = (high << 4) | low;
    }

    Ok(output)
}

fn hex_nibble(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, sha256_bytes, sha256_hex, sha256_reader,
        verify_ed25519, verify_sha256, verify_sha256_file, verify_sha256_hex, verify_sha256_reader,
        version_satisfies,
    };
    use std::io::Cursor;

    #[test]
    fn computes_and_verifies_standard_sha256_digests() {
        let expected = [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
            0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
            0xf2, 0x00, 0x15, 0xad,
        ];

        assert_eq!(sha256_bytes(b"abc"), expected);
        let expected_hex: String = expected.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(sha256_hex(b"abc"), expected_hex);
        verify_sha256(b"abc", &expected).expect("matching digest");
        verify_sha256_hex(b"abc", &sha256_hex(b"abc")).expect("matching hex digest");
        assert!(matches!(
            verify_sha256(b"abd", &expected),
            Err(Error::HashMismatch)
        ));
        assert!(matches!(
            verify_sha256_hex(b"abc", "not-a-digest"),
            Err(Error::InvalidHex)
        ));
    }

    #[test]
    fn bounded_streaming_hash_and_verification_reject_oversized_input() {
        let mut input = Cursor::new(b"12345");
        assert!(matches!(
            sha256_reader(&mut input, 4),
            Err(Error::TooLarge { maximum: 4 })
        ));

        let mut valid = Cursor::new(b"abc");
        verify_sha256_reader(&mut valid, 3, &sha256_bytes(b"abc"))
            .expect("matching streaming digest");

        let mut too_large = Cursor::new(b"12345");
        assert!(matches!(
            verify_sha256_reader(&mut too_large, 4, &sha256_bytes(b"1234")),
            Err(Error::TooLarge { maximum: 4 })
        ));
    }

    #[test]
    fn verifies_files_with_a_size_limit() {
        let file = tempfile::NamedTempFile::new().expect("temporary file");
        std::fs::write(file.path(), b"artifact").expect("write fixture");

        verify_sha256_file(file.path(), 8, &sha256_bytes(b"artifact"))
            .expect("matching file digest");
        assert!(matches!(
            verify_sha256_file(file.path(), 4, &sha256_bytes(b"artifact")),
            Err(Error::TooLarge { maximum: 4 })
        ));
    }

    #[test]
    fn verifies_an_ed25519_known_answer_vector() {
        // Public RFC 8032 test vector bytes; these are not secret key material.
        let public_key = [
            0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64,
            0x07, 0x3a, 0x0e, 0xe1, 0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68,
            0xf7, 0x07, 0x51, 0x1a,
        ];
        let signature = [
            0xe5, 0x56, 0x43, 0x00, 0xc3, 0x60, 0xac, 0x72, 0x90, 0x86, 0xe2, 0xcc, 0x80, 0x6e,
            0x82, 0x8a, 0x84, 0x87, 0x7f, 0x1e, 0xb8, 0xe5, 0xd9, 0x74, 0xd8, 0x73, 0xe0, 0x65,
            0x22, 0x49, 0x01, 0x55, 0x5f, 0xb8, 0x82, 0x15, 0x90, 0xa3, 0x3b, 0xac, 0xc6, 0x1e,
            0x39, 0x70, 0x1c, 0xf9, 0xb4, 0x6b, 0xd2, 0x5b, 0xf5, 0xf0, 0x59, 0x5b, 0xbe, 0x24,
            0x65, 0x51, 0x41, 0x43, 0x8e, 0x7a, 0x10, 0x0b,
        ];

        verify_ed25519(b"", &public_key, &signature).expect("valid RFC 8032 signature");
        assert!(verify_ed25519(b"changed", &public_key, &signature).is_err());
    }

    #[test]
    fn parses_semver_requirements() {
        assert!(version_satisfies("1.4.2", "^1.4").expect("valid version and requirement"));
        assert!(!version_satisfies("2.0.0", "^1.4").expect("valid version and requirement"));
        assert!(matches!(
            version_satisfies("not-a-version", "^1.4"),
            Err(Error::InvalidVersion)
        ));
    }
}
