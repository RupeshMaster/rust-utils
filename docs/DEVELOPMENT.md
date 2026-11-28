# Development

## Requirements

Rust 1.95 or newer, Cargo, rustfmt, Clippy, and Python 3 for repository helper/release scripts.

## Workspace checks

~~~bash
cargo fmt --all -- --check
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-targets --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
cargo package --workspace
~~~

For a single crate, substitute its package name, e.g. cargo test -p rsutil-bytes --all-targets --all-features.

## CI

CI covers Python helper tests, dependency/license auditing, formatting, workspace checks, Clippy, cross-platform tests, MSRV, packageability, rustdoc, clipboard integration, Markdown lint, and GitHub Actions syntax/security lint. The summary job reports individual gate results. Do not claim checks passed unless executed.

## Native clipboard integration

Clipboard integration needs a live desktop clipboard backend. Linux uses Xvfb and xclip; macOS uses pbcopy/pbpaste; Windows uses clip.exe and PowerShell Get-Clipboard.

Linux example:

~~~bash
sudo apt-get install xvfb xclip
RUST_UTILS_CLIPBOARD_INTEGRATION=1 xvfb-run -a cargo test -p rsutil-clip --test clipboard_roundtrip -- --nocapture
~~~

On macOS/Windows, set RUST_UTILS_CLIPBOARD_INTEGRATION=1 in an interactive desktop session and run the same target.

## Releases

Read [Release policy](RELEASE_POLICY.md). Manual publication starts from main: choose full for all packages, or selected and check at least one package. A pushed `rsutil-<crate>-v<version>` tag publishes one package. Green CI does not publish automatically.
