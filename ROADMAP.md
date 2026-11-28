# Roadmap

This roadmap describes project direction, not a promise that every idea will be implemented.

## Foundation

- [x] Establish Cargo workspace and project policies.
- [x] Add CI, security scanning, and repository templates.
- [x] Implement eleven reusable utility crates.
- [x] Complete package metadata and the rsutil- namespace.
- [x] Add per-package tests, package verification, and clipboard integration.
- [x] Document every crate's public API, usage, errors, and limitations.
- [ ] Review public APIs and dependency choices before stable releases.
- [ ] Verify crates.io package-name ownership during first publication.
- [ ] Complete first release-readiness review.

## Crate catalogue

- [x] rsutil-artifact — SHA-256, Ed25519, and SemVer verification.
- [x] rsutil-bytes — bounded binary reads and formatting.
- [x] rsutil-runner — controlled child-process execution.
- [x] rsutil-config — environment parsing and validation.
- [x] rsutil-clip — cross-platform text clipboard.
- [x] rsutil-fs — atomic writes, bounded reads, path validation.
- [x] rsutil-lock — cross-process advisory locks.
- [x] rsutil-redact — registered-secret redaction.
- [x] rsutil-retry — retry policies, backoff, jitter, deadlines.
- [x] rsutil-shutdown — cooperative shutdown.
- [x] rsutil-system — system information snapshots.

## Publishing

- [x] Add one-crate-per-tag publication.
- [x] Support manual full-workspace and selected-crate dispatch.
- [ ] Verify crates.io ownership for all package names.
- [ ] Configure Trusted Publishing for each published crate.
- [ ] Remove the bootstrap API token after OIDC is configured.

## Future candidates

- [ ] net-tools — IP, socket, URL, and port helpers.
- [ ] local-transfer — secure file transfer and SSH integration.
- [ ] diagnostic-kit — reusable diagnostic context and suggestions.

## Ongoing quality

- Keep dependencies minimal and reviewed.
- Keep platform support explicit and tested.
- Prefer backward-compatible changes within a stable major version.
