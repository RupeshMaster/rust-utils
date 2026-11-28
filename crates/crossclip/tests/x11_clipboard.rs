#![cfg(target_os = "linux")]

use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rsutil_clip::Clipboard;

#[test]
fn copies_and_pastes_with_an_independent_x11_client() {
    if std::env::var("RUST_UTILS_CLIPBOARD_INTEGRATION").as_deref() != Ok("1") {
        eprintln!("Skipping X11 clipboard integration test outside the Xvfb CI job.");
        return;
    }

    let mut clipboard = Clipboard::new().expect("connect to the X11 clipboard");
    let rust_text = format!("copied-by-rust-{}", std::process::id());

    clipboard
        .set_text(rust_text.clone())
        .expect("write clipboard from Rust");

    let external_read = Command::new("xclip")
        .args(["-selection", "clipboard", "-o"])
        .output()
        .expect("run independent xclip reader");

    assert!(
        external_read.status.success(),
        "xclip could not read the Rust clipboard: {}",
        String::from_utf8_lossy(&external_read.stderr)
    );
    assert_eq!(
        String::from_utf8(external_read.stdout).expect("clipboard text is UTF-8"),
        rust_text
    );

    let external_text = format!("copied-by-xclip-{}", std::process::id());
    let mut external_writer = Command::new("xclip")
        .args(["-quiet", "-loops", "1", "-selection", "clipboard", "-i"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("start independent xclip writer");

    external_writer
        .stdin
        .take()
        .expect("xclip stdin is piped")
        .write_all(external_text.as_bytes())
        .expect("send text to xclip");

    let deadline = Instant::now() + Duration::from_secs(8);
    let mut received_external_text = false;

    loop {
        if clipboard.get_text().ok().as_deref() == Some(external_text.as_str()) {
            received_external_text = true;
            break;
        }

        if Instant::now() >= deadline {
            break;
        }

        thread::sleep(Duration::from_millis(20));
    }

    if !received_external_text {
        let _ = external_writer.kill();
    }
    let status = external_writer
        .wait()
        .expect("wait for independent xclip writer");
    assert!(status.success(), "xclip writer exited with {status}");
    assert!(
        received_external_text,
        "Rust could not paste text written by the independent xclip client"
    );
}
