use v06_artifact::{parse_sha256_hex, verify_sha256_hex, version_satisfies};

#[test]
fn accepts_uppercase_hex_and_rejects_malformed_digests() {
    assert_eq!(parse_sha256_hex(&"A".repeat(64)).unwrap(), [0xaa; 32]);
    assert!(parse_sha256_hex("abc").is_err());
    assert!(parse_sha256_hex(&"g".repeat(64)).is_err());
}

#[test]
fn verifies_hex_digest_and_rejects_mismatch() {
    let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    verify_sha256_hex(b"abc", digest).expect("known SHA-256 digest");
    assert!(verify_sha256_hex(b"abd", digest).is_err());
}

#[test]
fn rejects_invalid_semver_requirements() {
    assert!(version_satisfies("1.2.3", "not-a-requirement").is_err());
}
