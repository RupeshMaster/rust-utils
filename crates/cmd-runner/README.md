# rsutil-runner

Runs child processes without implicit shell parsing, with a wall-clock timeout and independent stdout/stderr retention limits.

## Install

~~~toml
[dependencies]
rsutil-runner = "0.1"
~~~

## Public API

CommandSpec::new(program) builds a request. Consuming builders: arg, args, current_dir, env, env_remove, clear_env(bool), timeout(Duration), max_output_bytes(usize), poll_interval(Duration). Defaults: 30-second timeout, 1 MiB retained per stream, 10 ms polling. Stdin is null; stdout/stderr are piped.

Runner::new().run(spec) returns CommandOutput with status, stdout/stderr bytes, stdout_truncated/stderr_truncated, success(), exit_code(), stdout_lossy(), stderr_lossy(). RunError variants: Spawn, Wait, Terminate, PipeUnavailable, ReaderPanicked, OutputRead, TimedOut { timeout }.

## Usage

~~~rust
use rsutil_runner::{CommandSpec, Runner};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = Runner::new().run(
        CommandSpec::new("git")
            .args(["status", "--short"])
            .timeout(Duration::from_secs(5))
            .max_output_bytes(64 * 1024),
    )?;
    if !output.success() {
        eprintln!("git exited {:?}: {}", output.exit_code(), output.stderr_lossy());
    }
    Ok(())
}
~~~

Pass executable and arguments separately. To use a shell, invoke it explicitly and treat interpolated data as untrusted.

## Errors and recovery

| Error | Meaning | Recovery |
| --- | --- | --- |
| Spawn(io) | Executable did not start. | Check PATH, permissions, working directory, OS policy. |
| Wait(io) | Process status wait failed. | Inspect OS error and process state. |
| Terminate(io) | Timed-out child could not be killed. | Check permissions and platform restrictions. |
| PipeUnavailable | Expected output pipe missing. | Report runner/internal failure. |
| ReaderPanicked | Output reader thread panicked. | Capture diagnostics and investigate panic. |
| OutputRead(io) | Pipe read failed. | Check OS resource and process errors. |
| TimedOut { timeout } | Direct child exceeded timeout and was terminated. | Increase timeout only when justified or optimize operation. |

The cap limits retained bytes, not bytes drained; truncation flags identify incomplete output. Timeout supervises the direct child, not necessarily its entire process tree.
