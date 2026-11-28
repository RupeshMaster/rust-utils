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
python scripts/ci/check-rust-workspace.py
~~~

The CI helper validates the exact package inventory, tests each crate independently, and runs `cargo package` for every package. CI also compiles and regression-tests the Python release helpers, checks the declared Rust 1.95 MSRV, and audits dependency advisories, licenses, bans, and sources with cargo-deny. The Rust quality matrix executes on Linux, Windows, and macOS.

## Native clipboard integration

The dedicated clipboard matrix uses an independent operating-system client in both directions:

- Linux: Xvfb + `xclip` (X11).
- macOS: `pbcopy` and `pbpaste`.
- Windows: `clip.exe` and PowerShell `Get-Clipboard`.

The test requires a native clipboard session and fails if the client cannot exchange the exact text. On Linux, Xvfb supplies a virtual X11 display. These are separate processes sharing the same OS clipboard service; this does not emulate two physical computers or distributed clipboard synchronization.

To run the Linux integration test locally:

~~~bash
sudo apt-get install xvfb xclip
RUST_UTILS_CLIPBOARD_INTEGRATION=1 xvfb-run -a cargo test -p rsutil-clip --test clipboard_roundtrip -- --nocapture
~~~

On macOS or Windows, set `RUST_UTILS_CLIPBOARD_INTEGRATION=1` and run the same Cargo test target from an interactive desktop session.

The process-lock tests also launch a separate helper process to contend for the same lock file. This verifies operating-system inter-process locking on the runner, not distributed locking across independent computers or arbitrary network filesystems.

## Adding dependencies

Add dependencies to the crate that uses them. Use workspace-level dependency declarations only when multiple crates genuinely share the same dependency and version policy. Review feature flags and transitive dependencies.

## Local checks

Run the checks relevant to the files changed. A documentation-only change does not need a full Rust build; a public API change should run the full crate test and documentation checks.

Do not report checks as passing unless they were executed successfully.
