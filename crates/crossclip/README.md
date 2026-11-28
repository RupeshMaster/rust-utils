# crossclip

Cross-platform text clipboard access behind a small, synchronous API.

## Features

- Read and write text through the operating system clipboard.
- Uses arboard as the native backend.
- Enables Wayland data-control support on Linux while retaining X11 support.
- Does not expose image clipboard functionality in the initial API.

## Usage

~~~rust
use crossclip::Clipboard;

fn main() -> Result<(), crossclip::Error> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text("Hello, Rust!")?;
    let text = clipboard.get_text()?;
    println!("{text}");
    Ok(())
}
~~~

## Platform notes

The crate compiles on Windows, macOS, and Linux. Clipboard operations require a user session and a functioning native clipboard service. Headless servers and service accounts may not have one. Runtime integration tests are intentionally not run in CI because hosted runners do not guarantee an interactive desktop session.

Linux support includes X11 and the Wayland data-control protocol; Wayland compositors that do not provide the required protocol may reject clipboard access.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
