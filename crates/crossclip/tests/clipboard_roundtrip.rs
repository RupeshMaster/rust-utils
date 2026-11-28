#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use std::io::Write;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use v06_clip::Clipboard;

#[test]
fn copies_and_pastes_with_an_independent_native_client() {
    if std::env::var("RUST_UTILS_CLIPBOARD_INTEGRATION").as_deref() != Ok("1") {
        eprintln!("Skipping native clipboard integration test outside its dedicated CI job.");
        return;
    }

    let mut clipboard = Clipboard::new().expect("connect to the native clipboard");
    let rust_text = format!("copied-by-rust-{}", std::process::id());

    clipboard
        .set_text(rust_text.clone())
        .expect("write clipboard from Rust");

    let external_read = read_external_clipboard();
    assert!(
        external_read.status.success(),
        "native clipboard reader failed: {}",
        String::from_utf8_lossy(&external_read.stderr)
    );
    assert_eq!(
        String::from_utf8(external_read.stdout).expect("clipboard text is UTF-8"),
        rust_text
    );

    let external_text = format!("copied-by-native-client-{}", std::process::id());
    let mut external_writer = start_external_clipboard_writer(&external_text);

    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if let Ok(value) = clipboard.get_text() {
            if value == external_text {
                let status = external_writer
                    .wait()
                    .expect("wait for native clipboard writer");
                assert!(
                    status.success(),
                    "native clipboard writer exited with {status}"
                );
                assert_eq!(value, external_text);
                return;
            }
        }

        if Instant::now() >= deadline {
            let _ = external_writer.kill();
            let _ = external_writer.wait();
            panic!("Rust could not paste text written by the independent native clipboard client");
        }
        thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(target_os = "linux")]
fn read_external_clipboard() -> Output {
    Command::new("xclip")
        .args(["-selection", "clipboard", "-o"])
        .output()
        .expect("run independent xclip reader")
}

#[cfg(target_os = "macos")]
fn read_external_clipboard() -> Output {
    Command::new("pbpaste")
        .output()
        .expect("run independent pbpaste reader")
}

#[cfg(target_os = "windows")]
fn read_external_clipboard() -> Output {
    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Console]::Out.Write((Get-Clipboard -Raw))",
        ])
        .output()
        .expect("run independent PowerShell clipboard reader")
}

#[cfg(target_os = "linux")]
fn start_external_clipboard_writer(value: &str) -> Child {
    let mut child = Command::new("xclip")
        .args(["-quiet", "-loops", "1", "-selection", "clipboard", "-i"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("start independent xclip writer");

    child
        .stdin
        .take()
        .expect("xclip stdin is piped")
        .write_all(value.as_bytes())
        .expect("send text to xclip");

    child
}

#[cfg(target_os = "macos")]
fn start_external_clipboard_writer(value: &str) -> Child {
    let mut child = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .spawn()
        .expect("start independent pbcopy writer");

    child
        .stdin
        .take()
        .expect("pbcopy stdin is piped")
        .write_all(value.as_bytes())
        .expect("send text to pbcopy");

    child
}

#[cfg(target_os = "windows")]
fn start_external_clipboard_writer(value: &str) -> Child {
    let mut child = Command::new("clip.exe")
        .stdin(Stdio::piped())
        .spawn()
        .expect("start independent clip.exe writer");

    child
        .stdin
        .take()
        .expect("clip.exe stdin is piped")
        .write_all(value.as_bytes())
        .expect("send text to clip.exe");

    child
}
