# Architecture

## Repository model

rust-utils is a Cargo virtual workspace. It groups independent packages under one repository without forcing downstream users to depend on an umbrella library.

~~~text
rust-utils/
├── .cargo/
├── .github/workflows/
├── crates/
│   ├── artifact-guard/  # rsutil-artifact
│   ├── byte-tools/      # rsutil-bytes
│   ├── cmd-runner/      # rsutil-runner
│   ├── config-tools/    # rsutil-config
│   ├── crossclip/       # rsutil-clip
│   ├── fs-guard/        # rsutil-fs
│   ├── process-lock/    # rsutil-lock
│   ├── redact-kit/      # rsutil-redact
│   ├── retry-kit/       # rsutil-retry
│   ├── shutdown-kit/    # rsutil-shutdown
│   └── system-info/     # rsutil-system
├── docs/
├── scripts/ci/
├── scripts/release/
├── Cargo.toml
└── README.md
~~~

Each package owns its API, dependencies, tests, and semantic-versioning history. It can be consumed without sibling crates. Package IDs use the rsutil namespace; source directories remain descriptive.

## Package boundaries

- **Data and desktop:** byte parsing, filesystem operations, and clipboard access.
- **System integration:** process execution, inter-process locks, system information, and shutdown coordination.
- **Reliability and configuration:** retries, deadlines, and configuration validation.
- **Security and artifacts:** secret redaction, checksums, and signature verification.

A package should not become an umbrella for unrelated helpers. Shared functionality belongs together only when it has a cohesive contract.

## GitRun relationship

GitRun is a source of real-world engineering experience and candidate use cases, not a dependency of this workspace. Extracted functionality must be audited for callers, platform assumptions, and tests, then given a general-purpose contract without GitRun-specific runtime or product policy.

## Dependencies

Prefer established crates.io dependencies over sibling-crate coupling. The initial packages intentionally do not depend on one another. Keep platform-specific dependencies target-scoped where practical and document native runtime requirements.

## Release independence

A workspace commit can change several crates, but each crates.io package is published independently. A change to one package must not require downstream users to adopt unrelated packages. Each release tag identifies one package and one exact Cargo.toml version. See [release policy](RELEASE_POLICY.md).
