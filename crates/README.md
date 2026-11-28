# Crates

This directory contains the independently versioned Rust packages that make up rust-utils.

Each immediate child directory must be a complete Cargo package with its own Cargo.toml, source tree, tests, and crate-level README where appropriate.

## Adding a crate

1. Confirm that the proposed functionality is useful outside one application.
2. Check whether an established crate already solves the problem well.
3. Read the [crate design guidelines](../docs/CRATE_GUIDELINES.md).
4. Create a focused package under this directory and add it to the root workspace.
5. Add tests, examples, API documentation, and a changelog entry.
6. Update the root README workspace table.

Do not add placeholder packages or reserve names without an implementation. Each package should be independently useful before it is considered for publication.
