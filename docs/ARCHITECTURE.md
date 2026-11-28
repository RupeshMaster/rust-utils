# Architecture

## Repository model

rust-utils is a Cargo virtual workspace. It groups independent packages under one repository without forcing downstream users to depend on a single umbrella library.

~~~text
rust-utils/
├── .cargo/
│   └── deny.toml
├── .github/
│   ├── ISSUE_TEMPLATE/
│   ├── workflows/
│   └── PULL_REQUEST_TEMPLATE.md
├── crates/
│   └── <crate-name>/
│       ├── Cargo.toml
│       ├── README.md
│       ├── src/
│       ├── tests/
│       └── examples/
├── docs/
├── scripts/
│   └── ci/
├── Cargo.toml
└── README.md
~~~

The tree above describes the intended layout. Directories for a crate are created when that crate is implemented, not as empty placeholders.

## Package boundaries

Each crate owns its public API and semantic-versioning history, declares its own dependencies and feature flags, can be used without sibling crates, documents its MSRV and supported targets, and has tests that can run independently.

Shared workspace configuration may be inherited where it improves consistency. Avoid coupling packages through private implementation details.

## GitRun relationship

GitRun is a source of real-world engineering experience and candidate use cases, not a dependency of this workspace. Utility extraction must begin with an audit of the original implementation, its callers, platform assumptions, and tests. The resulting crate must have a general-purpose contract and must not import GitRun-specific runtime or product policy.

## Dependency direction

Prefer dependencies on established crates.io packages over sibling-crate coupling. If two crates need the same small abstraction, first determine whether it belongs in one crate or whether duplication is simpler and safer.

## Release independence

A workspace commit can change several crates, but each crates.io package is published independently. A change to one package must not require downstream users to adopt unrelated workspace packages.
