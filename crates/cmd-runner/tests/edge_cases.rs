#![cfg(unix)]

use rsutil_runner::{CommandSpec, RunError, Runner};
use std::time::{Duration, Instant};

#[test]
fn timeout_is_honored_when_a_descendant_keeps_the_output_pipes_open() {
    // The shell forks `sleep`, which inherits the pipes and outlives the
    // killed shell.
    let started = Instant::now();
    let result = Runner::new().run(
        CommandSpec::new("sh")
            .args(["-c", "sleep 3; echo late"])
            .timeout(Duration::from_millis(100)),
    );

    assert!(
        matches!(result, Err(RunError::TimedOut { .. })),
        "{result:?}"
    );
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "run blocked for {:?} after the timeout",
        started.elapsed()
    );
}

#[test]
fn a_child_that_exited_keeps_its_status_and_output_when_its_pipes_stay_open() {
    // The child exits at once, but its background job keeps both pipes open.
    let started = Instant::now();
    let output = Runner::new()
        .run(
            CommandSpec::new("sh")
                .args(["-c", "sleep 3 & echo started; exit 7"])
                .timeout(Duration::from_millis(300)),
        )
        .expect("the child exited before the timeout");

    assert!(
        started.elapsed() < Duration::from_secs(2),
        "run blocked for {:?} after the timeout",
        started.elapsed()
    );
    assert_eq!(output.exit_code(), Some(7));
    assert_eq!(output.stdout, b"started\n");
    assert!(output.stdout_truncated && output.stderr_truncated);
}

#[test]
fn output_of_a_descendant_that_finishes_within_the_timeout_is_complete() {
    let output = Runner::new()
        .run(
            CommandSpec::new("sh")
                .args(["-c", "(sleep 1; echo late) & echo early"])
                .timeout(Duration::from_secs(20)),
        )
        .expect("process runs");

    assert_eq!(output.stdout, b"early\nlate\n");
    assert!(!output.stdout_truncated && !output.stderr_truncated);
}

#[test]
fn output_written_before_exit_is_captured_in_full() {
    let output = Runner::new()
        .run(
            CommandSpec::new("sh")
                .args(["-c", "printf out; printf err >&2; exit 3"])
                .timeout(Duration::from_secs(5)),
        )
        .expect("process runs");

    assert_eq!(output.exit_code(), Some(3));
    assert_eq!(output.stdout, b"out");
    assert_eq!(output.stderr, b"err");
    assert!(!output.stdout_truncated && !output.stderr_truncated);
}

#[test]
fn output_larger_than_a_pipe_buffer_is_drained_before_returning() {
    let output = Runner::new()
        .run(
            CommandSpec::new("sh")
                .args(["-c", "head -c 300000 /dev/zero"])
                .timeout(Duration::from_secs(10)),
        )
        .expect("process runs");

    assert!(output.success());
    assert_eq!(output.stdout.len(), 300_000);
    assert!(!output.stdout_truncated);
}
