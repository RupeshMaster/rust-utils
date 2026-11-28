# Changelog

All notable changes to this repository and its crates are documented here.

The project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Each crate has an independent package version and release lifecycle.

## [Unreleased]

### Added

- Initial implementations of eleven independent utility crates: artifact-guard, byte-tools, cmd-runner, config-tools, crossclip, fs-guard, process-lock, redact-kit, retry-kit, shutdown-kit, and system-info.
- Unit tests, crate-specific usage documentation, and rustdoc for the initial crate set.
- Cross-platform CI that runs Rust quality gates on Ubuntu, Windows, and macOS.
- CI inventory validation to prevent accidental empty or missing workspace packages.

### Changed

- Replaced the empty workspace scaffold with an explicit eleven-member Cargo workspace.
- Updated the architecture, development guide, crate catalogue, and roadmap.
