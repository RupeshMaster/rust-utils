# Development

## Toolchain

The workspace uses Rust 1.95 or newer, edition 2024, and the stable rustfmt and Clippy components. Install stable Rust with rustup.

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

Run the complete local quality gates:

~~~bash
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps --all-features
~~~

The CI helper `scripts/ci/check-rust-workspace.py` first validates the expected package inventory using Cargo metadata, then runs the four commands above. GitHub Actions executes these gates on Ubuntu, Windows, and macOS. Markdown and workflow syntax are checked in separate jobs.

Clipboard operations are not exercised by tests because hosted CI generally has no interactive desktop session. The clipboard crate is compiled on all three operating systems; runtime behavior should be tested in a real desktop session on each supported backend.

## Adding dependencies

Add dependencies to the crate that uses them. Use workspace-level dependency declarations only when multiple crates genuinely share the same dependency and version policy. Review feature flags and transitive dependencies.

## Local checks

Run the checks relevant to the files changed. A documentation-only change does not need a full Rust build; a public API change should run the full crate test and documentation checks.

Do not report checks as passing unless they were executed successfully.
