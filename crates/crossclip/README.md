# rsutil-clip

Text clipboard access through the native clipboard backend on Windows, macOS, and Linux desktop sessions.

## Install

~~~toml
[dependencies]
rsutil-clip = "0.1"
~~~

## Public API

Clipboard::new() connects to the current desktop clipboard. set_text(&mut self, text) replaces text; get_text(&mut self) reads text. current_platform() returns ClipboardPlatform: Windows, MacOs, Linux, or Other. Error wraps the native arboard error and exposes it as std::error::Error::source.

## Usage

~~~rust
use rsutil_clip::Clipboard;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text("copied from Rust")?;
    println!("{}", clipboard.get_text()?);
    Ok(())
}
~~~

## Errors and recovery

| Error | Meaning | Recovery |
| --- | --- | --- |
| clipboard operation failed: ... | Native initialization/read/write failed. | Run in an interactive desktop session; check X11/Wayland/macOS/Windows clipboard service and permissions; retry after session startup. |

A known compile-time platform does not guarantee a running clipboard service. Headless CI must provide a virtual/native clipboard (Linux integration uses Xvfb and xclip). This crate is not remote clipboard synchronization.
