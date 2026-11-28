# rust-utils

**Small, dependable Rust crates for problems worth solving twice.**

[![CI](https://github.com/Vider06/rust-utils/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Vider06/rust-utils/actions/workflows/ci.yml)
[![Security](https://github.com/Vider06/rust-utils/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/Vider06/rust-utils/actions/workflows/codeql.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Rust edition: 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

rust-utils is a collection of focused, reusable Rust libraries. Each crate solves one clearly defined problem, exposes a small API, and can be used without depending on the rest of the workspace.

The workspace now contains eleven initial implementations. All packages are pre-1.0 and should receive independent API review before a first crates.io publication. Nothing is published automatically.

## Crates

| Crate | Purpose |
| --- | --- |
| [crossclip](crates/crossclip/README.md) | Cross-platform text clipboard access |
| [byte-tools](crates/byte-tools/README.md) | Bounded binary reading and byte formatting |
| [fs-guard](crates/fs-guard/README.md) | Atomic writes, bounded reads, and path validation |
| [cmd-runner](crates/cmd-runner/README.md) | Controlled child-process execution |
| [process-lock](crates/process-lock/README.md) | Cross-process advisory file locks |
| [system-info](crates/system-info/README.md) | Portable system and memory information |
| [shutdown-kit](crates/shutdown-kit/README.md) | Cooperative graceful-shutdown signalling |
| [retry-kit](crates/retry-kit/README.md) | Retry policies, backoff, jitter, and deadlines |
| [config-tools](crates/config-tools/README.md) | Environment and configuration validation |
| [redact-kit](crates/redact-kit/README.md) | Redaction of registered secrets and secret wrappers |
| [artifact-guard](crates/artifact-guard/README.md) | SHA-256, Ed25519 verification, and version requirements |

## Design principles

- **Focused:** one crate, one responsibility, one clear problem.
- **Composable:** each package can be used independently.
- **Predictable:** explicit errors, bounded operations, and documented platform behavior.
- **Safe by default:** validate external input and avoid surprising side effects.
- **Tested:** cover normal behavior, edge cases, and failure paths.
- **Documented:** public APIs explain their contracts, limitations, and examples.

## Requirements

- Rust 1.95 or newer.
- Cargo.
- Platform-specific clipboard access requires a running desktop session and an available native clipboard backend.

## Getting started

Clone the repository and inspect the workspace:

~~~bash
git clone https://github.com/Vider06/rust-utils.git
cd rust-utils
cargo metadata --no-deps --format-version 1
cargo test --workspace --all-targets
~~~

Add only the package you need to your own project. For example:

~~~toml
[dependencies]
byte-tools = "0.1"
~~~

The crate-specific README files contain their API examples and limitations. The packages are not considered stable releases yet.

## Development

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a change.

~~~bash
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps --all-features
~~~

See [the development guide](docs/DEVELOPMENT.md) for the full workflow and CI behavior.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Crate design guidelines](docs/CRATE_GUIDELINES.md)
- [Development and validation](docs/DEVELOPMENT.md)
- [Release policy](docs/RELEASE_POLICY.md)
- [Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)

## Security

Do not report vulnerabilities in public issues. Read [SECURITY.md](SECURITY.md).

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
