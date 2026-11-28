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
cargo test --workspace --all-targets --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps --all-features
~~~

The CI helper scripts/ci/check-rust-workspace.py validates the exact package inventory, tests every package separately, and runs cargo package --dry-run for every package. GitHub Actions executes these gates on Ubuntu, Windows, and macOS.

The clipboard job installs Xvfb and xclip, starts a headless X11 display, and verifies both directions of text exchange: Rust to the independent xclip process and xclip to Rust. This is a real X11 selection exchange between separate processes, not a virtual machine or a claim of cross-host clipboard support.

The process-lock tests start a separate helper process to contend for the same lock file. This verifies operating-system inter-process locking on the runner. It does not claim distributed locking across independent computers or arbitrary network filesystems.

## Adding dependencies

Add dependencies to the crate that uses them. Use workspace-level dependency declarations only when multiple crates genuinely share the same dependency and version policy. Review feature flags and transitive dependencies.

## Local checks

Run the checks relevant to the files changed. A documentation-only change does not need a full Rust build; a public API change should run the full crate test and documentation checks.

Do not report checks as passing unless they were executed successfully.
