# Roadmap

This roadmap describes the direction of rust-utils. It is not a promise that every future idea will be implemented.

## Foundation

- [x] Establish the Cargo workspace and project policies.
- [x] Add baseline CI, security scanning, and repository templates.
- [x] Implement the first eleven reusable utility crates.
- [x] Assign the short v06 package namespace and complete package metadata.
- [x] Add per-package CI tests, package verification, and X11 clipboard integration.
- [ ] Review the public API and dependency choices of each initial crate.
- [ ] Verify all v06 package names are accepted by crates.io during first publication.
- [ ] Run the first complete release-readiness review.

## Initial crate catalogue

- [x] rsutil-clip — cross-platform text clipboard access.
- [x] rsutil-bytes — bounded binary reads, endian conversion, and byte formatting.
- [x] rsutil-fs — atomic writes, bounded reads, and safe path validation.
- [x] rsutil-runner — controlled child-process execution.
- [x] rsutil-lock — cross-process advisory file locks.
- [x] rsutil-system — portable system and memory snapshots.
- [x] rsutil-shutdown — cooperative graceful-shutdown signalling.
- [x] rsutil-retry — retry policies, backoff, jitter, and deadlines.
- [x] rsutil-config — environment parsing and configuration validation.
- [x] rsutil-redact — registered-secret redaction.
- [x] rsutil-artifact — checksums, Ed25519 signatures, and SemVer requirements.

## Publishing

- [x] Add a release workflow for one crate per version tag.
- [ ] Create the crates.io owner account and verify its email.
- [ ] Bootstrap initial package ownership with a scoped API token.
- [ ] Configure Trusted Publishing for each published crate.
- [ ] Remove the bootstrap token after OIDC publishing is configured.

## Future candidates

- [ ] net-tools — IP, socket, URL, and port helpers.
- [ ] local-transfer — secure file transfer and SSH integration.
- [ ] diagnostic-kit — reusable diagnostic context and suggestions.

## Ongoing quality

- Keep dependencies minimal and reviewed.
- Keep platform support explicit and tested.
- Prefer backward-compatible changes within a stable major version.
- Remove or revise roadmap items when evidence changes.
