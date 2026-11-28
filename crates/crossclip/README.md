# rsutil-clip

Cross-platform text clipboard access behind a small, synchronous API.

## Install

~~~toml
[dependencies]
rsutil-clip = "0.1.0"
~~~

## Usage

~~~rust
use rsutil_clip::Clipboard;

fn main() -> Result<(), rsutil_clip::Error> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text("Hello, Rust!")?;
    let text = clipboard.get_text()?;
    println!("{text}");
    Ok(())
}
~~~

## Platform notes

The crate supports Windows, macOS, and Linux. Clipboard operations require a user session and a functioning native clipboard service. Headless servers and service accounts may not have one.

On Linux, X11 is supported directly. When the Wayland data-control protocol is available, arboard prefers it; otherwise it falls back to X11/XWayland. Wayland compositors that do not provide the required protocol may reject clipboard access.

The X11 integration test uses Xvfb plus the independent xclip client to verify both copy and paste across process boundaries. Xvfb is a virtual display server, not a second computer.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
