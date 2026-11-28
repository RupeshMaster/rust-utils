# Architecture

## Repository model

rust-utils is a Cargo virtual workspace. It groups independent packages under one repository without forcing downstream users to depend on a single umbrella library.

~~~text
rust-utils/
├── .cargo/
├── .github/
│   └── workflows/
├── crates/
│   ├── artifact-guard/  # package rsutil-artifact
│   ├── byte-tools/      # package rsutil-bytes
│   ├── cmd-runner/      # package rsutil-runner
│   ├── config-tools/    # package rsutil-config
│   ├── crossclip/       # package rsutil-clip
│   ├── fs-guard/        # package rsutil-fs
│   ├── process-lock/    # package rsutil-lock
│   ├── redact-kit/     # package rsutil-redact
│   ├── retry-kit/      # package rsutil-retry
│   ├── shutdown-kit/   # package rsutil-shutdown
│   └── system-info/    # package rsutil-system
├── docs/
├── scripts/
│   ├── ci/
│   └── release/
├── Cargo.toml
└── README.md
~~~

Each package owns its public API and semantic-versioning history, declares its own dependencies and feature flags, can be used without sibling crates, documents its MSRV and supported targets, and has tests that can run independently. Package IDs use the short rsutil namespace; source directories remain descriptive.

## Package boundaries

The initial catalogue is grouped by responsibility:

- **Core and data:** byte parsing, filesystem operations, and clipboard access.
- **System:** process execution, inter-process locks, system information, and shutdown coordination.
- **Reliability and configuration:** retries, deadlines, and configuration validation.
- **Security and artifacts:** secret redaction, checksums, and signature verification.

A package should not become an umbrella for unrelated helpers. Shared functionality belongs together only when it has a cohesive contract and users are likely to need the operations together.

## GitRun relationship

GitRun is a source of real-world engineering experience and candidate use cases, not a dependency of this workspace. Utility extraction must begin with an audit of the original implementation, its callers, platform assumptions, and tests. The resulting crate must have a general-purpose contract and must not import GitRun-specific runtime or product policy.

## Dependency direction

Prefer dependencies on established crates.io packages over sibling-crate coupling. The initial packages intentionally do not depend on one another. Keep platform-specific dependencies optional or target-scoped where practical, and document native runtime requirements.

## Release independence

A workspace commit can change several crates, but each crates.io package is published independently. A change to one package must not require downstream users to adopt unrelated workspace packages. Each release tag identifies one package and one exact Cargo.toml version.
