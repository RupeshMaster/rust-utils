# Roadmap

This roadmap describes the direction of rust-utils. It is not a promise that every future idea will be implemented.

## Foundation

- [x] Establish the Cargo workspace and project policies.
- [x] Add baseline CI, security scanning, and repository templates.
- [x] Implement the first eleven reusable utility crates.
- [x] Add cross-platform Rust CI for Linux, Windows, and macOS.
- [ ] Review the public API and dependency choices of each initial crate.
- [ ] Verify all package names and metadata for crates.io publication.
- [ ] Run the first complete release-readiness review.

## Initial crate catalogue

- [x] crossclip — cross-platform text clipboard access.
- [x] byte-tools — bounded binary reads and byte formatting.
- [x] fs-guard — atomic writes, bounded reads, and safe path validation.
- [x] cmd-runner — controlled child-process execution.
- [x] process-lock — cross-process advisory file locks.
- [x] system-info — portable system and memory snapshots.
- [x] shutdown-kit — cooperative graceful-shutdown signalling.
- [x] retry-kit — retry policies, backoff, jitter, and deadlines.
- [x] config-tools — environment parsing and configuration validation.
- [x] redact-kit — registered-secret redaction.
- [x] artifact-guard — checksums, Ed25519 signatures, and SemVer requirements.

## Publishing

- [ ] Establish package-local release notes where useful.
- [ ] Configure trusted publishing only when a crate is ready.
- [ ] Publish the first crate after review and explicit maintainer approval.

## Future candidates

- [ ] net-tools — IP, socket, URL, and port helpers.
- [ ] local-transfer — secure file transfer and SSH integration.
- [ ] diagnostic-kit — reusable diagnostic context and suggestions.

## Ongoing quality

- Keep dependencies minimal and reviewed.
- Keep platform support explicit and tested.
- Prefer backward-compatible changes within a stable major version.
- Remove or revise roadmap items when evidence changes.
