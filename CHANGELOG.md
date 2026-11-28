# Changelog

All notable changes to this repository and its crates are documented here.

The project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Each crate has an independent package version and release lifecycle.

## [Unreleased]

### Added

- Dedicated Python helper regression tests, Rust MSRV validation, and Cargo dependency/license auditing in CI.
- Initial implementations of eleven independent utility packages: rsutil-artifact, rsutil-bytes, rsutil-runner, rsutil-config, rsutil-clip, rsutil-fs, rsutil-lock, rsutil-redact, rsutil-retry, rsutil-shutdown, and rsutil-system.
- Package-by-package tests and package dry-run checks in cross-platform CI.
- X11 clipboard integration coverage using Xvfb and an independent xclip process.
- A tag-driven release workflow with bootstrap API-token and crates.io Trusted Publishing authentication.

### Changed

- Consolidated registry preflight and tag-driven crate publication into one sequential, one-crate-per-tag release workflow.
- Added a CI aggregate job summary that reports every quality gate.
- Explicitly allowed the Boost Software License 1.0 used by the Windows clipboard dependency.
- Assigned short, consistent rsutil package names and completed crates.io metadata.
- Extended rsutil-bytes with signed integer and floating-point reads, peek, and skip.
- Extended rsutil-artifact with hexadecimal digests and bounded streaming verification.
- Updated release documentation for one-crate-at-a-time publication.
