//! Cross-platform text clipboard access.
//!
//! This crate intentionally exposes text operations only. The underlying
//! platform clipboard must be available in the current user session.

use std::error::Error as StdError;
use std::fmt;

use arboard::Clipboard as NativeClipboard;

/// A clipboard client for text content.
pub struct Clipboard {
    native: NativeClipboard,
}

/// Errors returned by the native clipboard backend.
#[derive(Debug)]
pub struct Error {
    source: arboard::Error,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "clipboard operation failed: {}", self.source)
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.source)
    }
}

impl From<arboard::Error> for Error {
    fn from(source: arboard::Error) -> Self {
        Self { source }
    }
}

impl Clipboard {
    /// Connect to the clipboard service for the current desktop session.
    ///
    /// This can fail when running headlessly or when the native clipboard
    /// service is unavailable.
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            native: NativeClipboard::new()?,
        })
    }

    /// Replace the current text clipboard contents.
    pub fn set_text(&mut self, text: impl Into<String>) -> Result<(), Error> {
        self.native.set_text(text.into())?;
        Ok(())
    }

    /// Read the current text clipboard contents.
    pub fn get_text(&mut self) -> Result<String, Error> {
        Ok(self.native.get_text()?)
    }
}

/// The target operating-system family detected at compile time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardPlatform {
    /// Windows.
    Windows,
    /// macOS.
    MacOs,
    /// Linux, including X11 and Wayland sessions.
    Linux,
    /// A target for which this crate has not documented runtime support.
    Other,
}

/// Return the operating-system family for the current compilation target.
pub const fn current_platform() -> ClipboardPlatform {
    #[cfg(target_os = "windows")]
    {
        ClipboardPlatform::Windows
    }
    #[cfg(target_os = "macos")]
    {
        ClipboardPlatform::MacOs
    }
    #[cfg(target_os = "linux")]
    {
        ClipboardPlatform::Linux
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        ClipboardPlatform::Other
    }
}

#[cfg(test)]
mod tests {
    use super::{ClipboardPlatform, current_platform};

    #[test]
    fn platform_detection_returns_a_known_variant() {
        assert_ne!(current_platform(), ClipboardPlatform::Other);
    }
}
