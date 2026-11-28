# rsutil-runner

Run child processes without invoking a shell implicitly, with a wall-clock timeout, configurable environment, and bounded stdout/stderr capture.

## Install

~~~toml
[dependencies]
rsutil-runner = "0.1.0"
~~~

## Usage

~~~rust
use std::time::Duration;
use rsutil_runner::{CommandSpec, Runner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = Runner::new().run(
        CommandSpec::new("git")
            .args(["status", "--short"])
            .timeout(Duration::from_secs(10))
            .max_output_bytes(256 * 1024),
    )?;

    println!("{}", output.stdout_lossy());
    if !output.success() {
        eprintln!("git exited with {:?}", output.exit_code());
    }
    Ok(())
}
~~~

## Behavior and limitations

Arguments are passed directly to the operating-system process API; no shell expansion is performed. Output readers continue draining child pipes after the capture limit is reached, but retained output is truncated independently for stdout and stderr. On timeout, the direct child is killed. This crate does not promise to terminate grandchildren or an entire process tree; commands that daemonize or leave descendants holding inherited pipes need application-specific process-group handling.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
