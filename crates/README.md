# Crates

This directory contains the independently versioned Rust packages that make up rust-utils. Package IDs use the short `rsutil-` namespace; source directories retain descriptive names.

## Initial crate set

| Package | Source directory | Responsibility |
| --- | --- | --- |
| `rsutil-clip` | `crossclip` | Clipboard text operations across desktop platforms |
| `rsutil-bytes` | `byte-tools` | Bounded binary reads, endian conversions, and byte formatting |
| `rsutil-fs` | `fs-guard` | Atomic file replacement, bounded reads, and safe path validation |
| `rsutil-runner` | `cmd-runner` | Child-process execution with timeouts and bounded output |
| `rsutil-lock` | `process-lock` | Cross-process advisory file locking |
| `rsutil-system` | `system-info` | OS, host, CPU, and memory snapshots |
| `rsutil-shutdown` | `shutdown-kit` | Cooperative shutdown coordination |
| `rsutil-retry` | `retry-kit` | Retry policies, jittered backoff, and deadlines |
| `rsutil-config` | `config-tools` | Environment parsing and configuration validation |
| `rsutil-redact` | `redact-kit` | Registered-secret redaction and secret wrappers |
| `rsutil-artifact` | `artifact-guard` | SHA-256, Ed25519 signature, and SemVer verification |

Every crate is an independent Cargo package with its own manifest, source, README, tests, and version. The initial package version is `0.1.0`. Releases are published one package at a time.

## Adding a crate

1. Confirm that the proposed functionality is useful outside one application.
2. Check whether an established crate already solves the problem well.
3. Read the [crate design guidelines](../docs/CRATE_GUIDELINES.md).
4. Create a focused package under this directory and add it to the root workspace.
5. Add tests, examples, API documentation, and a changelog entry.
6. Update the root README and roadmap.

Do not add placeholder packages or reserve names without an implementation. Each package should be independently useful before it is considered for publication.
