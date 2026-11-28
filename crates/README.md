# Crates

This directory contains the independently versioned Rust packages that make up rust-utils.

## Initial crate set

| Crate | Responsibility |
| --- | --- |
| `crossclip` | Clipboard text operations across desktop platforms |
| `byte-tools` | Bounded binary reads and byte-size formatting |
| `fs-guard` | Atomic file replacement, bounded reads, and safe path validation |
| `cmd-runner` | Child-process execution with timeouts and bounded output |
| `process-lock` | Cross-process advisory file locking |
| `system-info` | OS, host, CPU, and memory snapshots |
| `shutdown-kit` | Cooperative shutdown coordination |
| `retry-kit` | Retry policies, jittered backoff, and deadlines |
| `config-tools` | Environment parsing and configuration validation |
| `redact-kit` | Registered-secret redaction and secret wrappers |
| `artifact-guard` | SHA-256, Ed25519 signature, and SemVer verification |

Every crate is an independent Cargo package with its own manifest, source, README, tests, and version. The initial package version is `0.1.0`; no crate is published or considered stable by this commit.

## Adding a crate

1. Confirm that the proposed functionality is useful outside one application.
2. Check whether an established crate already solves the problem well.
3. Read the [crate design guidelines](../docs/CRATE_GUIDELINES.md).
4. Create a focused package under this directory and add it to the root workspace.
5. Add tests, examples, API documentation, and a changelog entry.
6. Update the root README and roadmap.

Do not add placeholder packages or reserve names without an implementation. Each package should be independently useful before it is considered for publication.
