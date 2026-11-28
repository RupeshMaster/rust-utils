# rust-utils

**Small, dependable Rust crates for problems worth solving twice.**

[![CI](https://github.com/Vider06/rust-utils/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Vider06/rust-utils/actions/workflows/ci.yml)
[![Security](https://github.com/Vider06/rust-utils/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/Vider06/rust-utils/actions/workflows/codeql.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Rust edition: 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

rust-utils is a collection of focused, reusable Rust libraries. Each crate solves one clearly defined problem, exposes a small API, and works independently of the rest of the workspace.

The repository is a Cargo workspace: crates share conventions and maintenance infrastructure, but each package has its own version, documentation, dependencies, and release lifecycle.

> The workspace is being established. No crate is considered stable or ready for publication until its implementation, tests, documentation, and release notes are present.

## Design principles

- **Focused:** one crate, one responsibility, one clear problem.
- **Composable:** use a crate on its own; do not require the whole workspace.
- **Predictable:** explicit errors, bounded operations, and documented platform behavior.
- **Safe by default:** validate external input and avoid surprising side effects.
- **Tested:** cover normal behavior, edge cases, and failure paths.
- **Documented:** public APIs explain their contracts, limitations, and examples.

## Workspace

| Path | Purpose | Status |
| --- | --- | --- |
| [crates/](crates/README.md) | Independent library packages | Workspace scaffold |
| [docs/](docs/README.md) | Architecture, crate standards, and project policy | Available |

New crates will be listed here with their purpose, supported platforms, MSRV, and crates.io version once they exist.

## Getting started

Requirements: stable Rust, Cargo, and Git. The repository currently contains the workspace and project infrastructure. There are no publishable library packages yet.

~~~bash
git clone https://github.com/Vider06/rust-utils.git
cd rust-utils
cargo metadata --no-deps --format-version 1
~~~

When crates are added, their individual READMEs will contain crate-specific installation and usage examples.

## Development

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a change.

~~~bash
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps --all-features
~~~

See [the development guide](docs/DEVELOPMENT.md) for the full workflow.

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
