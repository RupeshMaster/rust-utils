# Development

## Toolchain

Install stable Rust with rustup. The repository's rust-toolchain.toml selects the stable channel and the rustfmt and Clippy components.

~~~bash
rustup show
cargo --version
rustc --version
~~~

## Clone and inspect

~~~bash
git clone https://github.com/Vider06/rust-utils.git
cd rust-utils
cargo metadata --no-deps --format-version 1
~~~

## Validation

When at least one crate is present, run:

~~~bash
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps --all-features
~~~

The CI helper scripts/ci/check-rust-workspace.py performs these checks and intentionally handles the initial empty workspace.

For Markdown and workflow changes, CI also runs Markdown linting and actionlint.

## Adding dependencies

Add dependencies to the crate that uses them. Use workspace-level dependency declarations only when multiple crates genuinely share the same dependency and version policy. Review feature flags and transitive dependencies.

## Local checks

Run the checks relevant to the files changed. A documentation-only change does not need a full Rust build; a public API change should run the full crate test and documentation checks.

Do not report checks as passing unless they were executed successfully.
