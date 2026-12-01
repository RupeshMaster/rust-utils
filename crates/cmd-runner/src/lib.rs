//! Controlled execution of external processes with timeouts and bounded output.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// A process execution request.
#[derive(Debug, Clone)]
pub struct CommandSpec {
    program: OsString,
    args: Vec<OsString>,
    current_dir: Option<PathBuf>,
    environment: Vec<(OsString, OsString)>,
    removed_environment: Vec<OsString>,
    clear_environment: bool,
    timeout: Duration,
    maximum_output_bytes: usize,
    poll_interval: Duration,
}

impl CommandSpec {
    /// Create a request for the given executable.
    pub fn new(program: impl AsRef<OsStr>) -> Self {
        Self {
            program: program.as_ref().to_os_string(),
            args: Vec::new(),
            current_dir: None,
            environment: Vec::new(),
            removed_environment: Vec::new(),
            clear_environment: false,
            timeout: Duration::from_secs(30),
            maximum_output_bytes: 1024 * 1024,
            poll_interval: Duration::from_millis(10),
        }
    }

    /// Append one argument without shell parsing.
    pub fn arg(mut self, argument: impl AsRef<OsStr>) -> Self {
        self.args.push(argument.as_ref().to_os_string());
        self
    }

    /// Append arguments without shell parsing.
    pub fn args<I, S>(mut self, arguments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args.extend(
            arguments
                .into_iter()
                .map(|argument| argument.as_ref().to_os_string()),
        );
        self
    }

    /// Set the process working directory.
    pub fn current_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.current_dir = Some(path.into());
        self
    }

    /// Set an environment variable for the child process.
    pub fn env(mut self, key: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> Self {
        self.environment
            .push((key.as_ref().to_os_string(), value.as_ref().to_os_string()));
        self
    }

    /// Remove an inherited environment variable from the child process.
    pub fn env_remove(mut self, key: impl AsRef<OsStr>) -> Self {
        self.removed_environment.push(key.as_ref().to_os_string());
        self
    }

    /// Do not inherit the parent process environment.
    pub fn clear_env(mut self, clear: bool) -> Self {
        self.clear_environment = clear;
        self
    }

    /// Set the wall-clock timeout. Zero requests an immediate timeout.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Set the maximum number of retained bytes for each output stream.
    ///
    /// The pipes are still drained after reaching the limit to avoid blocking
    /// the child process.
    pub fn max_output_bytes(mut self, maximum: usize) -> Self {
        self.maximum_output_bytes = maximum;
        self
    }

    /// Set the interval used while polling the child process.
    pub fn poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval.max(Duration::from_millis(1));
        self
    }
}

/// Captured result of a completed child process.
#[derive(Debug)]
pub struct CommandOutput {
    /// Operating-system process exit status.
    pub status: ExitStatus,
    /// Retained stdout bytes.
    pub stdout: Vec<u8>,
    /// Retained stderr bytes.
    pub stderr: Vec<u8>,
    /// True when stdout exceeded the configured retention limit.
    pub stdout_truncated: bool,
    /// True when stderr exceeded the configured retention limit.
    pub stderr_truncated: bool,
}

impl CommandOutput {
    /// Return whether the child exited successfully.
    pub fn success(&self) -> bool {
        self.status.success()
    }

    /// Return the numeric exit code, if the platform provides one.
    pub fn exit_code(&self) -> Option<i32> {
        self.status.code()
    }

    /// Decode stdout lossily as UTF-8.
    pub fn stdout_lossy(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.stdout)
    }

    /// Decode stderr lossily as UTF-8.
    pub fn stderr_lossy(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.stderr)
    }
}

/// Errors returned while spawning or supervising a child process.
#[derive(Debug)]
pub enum RunError {
    /// The executable could not be started.
    Spawn(io::Error),
    /// Waiting for the process failed.
    Wait(io::Error),
    /// The process could not be terminated after timeout.
    Terminate(io::Error),
    /// The configured output pipe was unexpectedly unavailable.
    PipeUnavailable,
    /// An output reader thread panicked.
    ReaderPanicked,
    /// Reading output failed.
    OutputRead(io::Error),
    /// The direct child exceeded the configured timeout.
    TimedOut {
        /// Configured timeout.
        timeout: Duration,
    },
}

impl fmt::Display for RunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn(error) => write!(formatter, "could not spawn process: {error}"),
            Self::Wait(error) => write!(formatter, "could not wait for process: {error}"),
            Self::Terminate(error) => {
                write!(formatter, "could not terminate timed-out process: {error}")
            }
            Self::PipeUnavailable => formatter.write_str("child output pipe was unavailable"),
            Self::ReaderPanicked => formatter.write_str("child output reader thread panicked"),
            Self::OutputRead(error) => write!(formatter, "could not read child output: {error}"),
            Self::TimedOut { timeout } => {
                write!(formatter, "process exceeded timeout of {timeout:?}")
            }
        }
    }
}

impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Spawn(error)
            | Self::Wait(error)
            | Self::Terminate(error)
            | Self::OutputRead(error) => Some(error),
            _ => None,
        }
    }
}

/// Stateless child-process runner.
#[derive(Debug, Default, Clone, Copy)]
pub struct Runner;

impl Runner {
    /// Create a runner.
    pub const fn new() -> Self {
        Self
    }

    /// Spawn and supervise a process according to the request.
    pub fn run(&self, spec: CommandSpec) -> Result<CommandOutput, RunError> {
        let mut child = spawn_process(&spec)?;
        let (stdout_reader, stderr_reader) =
            start_output_readers(&mut child, spec.maximum_output_bytes)?;

        let status = match wait_for_exit(&mut child, spec.timeout, spec.poll_interval) {
            Ok(status) => status,
            Err(error) => {
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(error);
            }
        };

        collect_output(status, stdout_reader, stderr_reader)
    }
}

fn spawn_process(spec: &CommandSpec) -> Result<Child, RunError> {
    let mut command = Command::new(&spec.program);
    command
        .args(&spec.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(directory) = &spec.current_dir {
        command.current_dir(directory);
    }
    if spec.clear_environment {
        command.env_clear();
    }
    command.envs(spec.environment.iter().cloned());
    for key in &spec.removed_environment {
        command.env_remove(key);
    }

    command.spawn().map_err(RunError::Spawn)
}

type OutputReader = JoinHandle<io::Result<(Vec<u8>, bool)>>;

fn start_output_readers(
    child: &mut Child,
    maximum: usize,
) -> Result<(OutputReader, OutputReader), RunError> {
    let Some(stdout) = child.stdout.take() else {
        terminate_child(child);
        return Err(RunError::PipeUnavailable);
    };
    let Some(stderr) = child.stderr.take() else {
        terminate_child(child);
        return Err(RunError::PipeUnavailable);
    };

    let stdout_reader = thread::spawn(move || read_capped(stdout, maximum));
    let stderr_reader = thread::spawn(move || read_capped(stderr, maximum));
    Ok((stdout_reader, stderr_reader))
}

fn wait_for_exit(
    child: &mut Child,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<ExitStatus, RunError> {
    let started = Instant::now();

    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                let elapsed = started.elapsed();
                if elapsed >= timeout {
                    let kill_result = child.kill();
                    let wait_result = child.wait();
                    if let Err(error) = kill_result {
                        if let Err(wait_error) = wait_result {
                            return Err(RunError::Wait(wait_error));
                        }
                        return Err(RunError::Terminate(error));
                    }
                    wait_result.map_err(RunError::Wait)?;
                    return Err(RunError::TimedOut { timeout });
                }

                let remaining = timeout.saturating_sub(elapsed);
                thread::sleep(poll_interval.min(remaining));
            }
            Err(error) => {
                terminate_child(child);
                return Err(RunError::Wait(error));
            }
        }
    }
}

fn terminate_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn collect_output(
    status: ExitStatus,
    stdout_reader: OutputReader,
    stderr_reader: OutputReader,
) -> Result<CommandOutput, RunError> {
    let (stdout, stdout_truncated) = stdout_reader
        .join()
        .map_err(|_| RunError::ReaderPanicked)?
        .map_err(RunError::OutputRead)?;
    let (stderr, stderr_truncated) = stderr_reader
        .join()
        .map_err(|_| RunError::ReaderPanicked)?
        .map_err(RunError::OutputRead)?;

    Ok(CommandOutput {
        status,
        stdout,
        stderr,
        stdout_truncated,
        stderr_truncated,
    })
}

fn read_capped<R: Read>(mut reader: R, maximum: usize) -> io::Result<(Vec<u8>, bool)> {
    let mut output = Vec::new();
    let mut truncated = false;
    let mut buffer = [0_u8; 8192];

    loop {
        let count = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };

        let retained = count.min(maximum.saturating_sub(output.len()));
        output.extend_from_slice(&buffer[..retained]);
        if retained < count {
            truncated = true;
        }
    }

    Ok((output, truncated))
}

#[cfg(test)]
mod tests {
    use super::{CommandSpec, Runner, read_capped};
    use std::io::{self, Read};
    use std::time::Duration;

    /// Yields its data one byte at a time and reports an interruption before
    /// every byte, as a blocking read does when a signal arrives.
    struct InterruptedReader<'a> {
        data: &'a [u8],
        interrupt_next: bool,
    }

    impl Read for InterruptedReader<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if std::mem::replace(&mut self.interrupt_next, false) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.interrupt_next = true;

            let Some((first, rest)) = self.data.split_first() else {
                return Ok(0);
            };
            buffer[0] = *first;
            self.data = rest;
            Ok(1)
        }
    }

    #[test]
    fn output_capture_retries_interrupted_reads() {
        let reader = InterruptedReader {
            data: b"12345",
            interrupt_next: true,
        };

        let (output, truncated) = read_capped(reader, 3).expect("interruptions are retried");

        assert_eq!(output, b"123");
        assert!(truncated);
    }

    #[test]
    fn captures_a_successful_child_process() {
        #[cfg(windows)]
        let spec = CommandSpec::new("cmd").args(["/C", "echo", "hello"]);

        #[cfg(not(windows))]
        let spec = CommandSpec::new("sh").args(["-c", "printf hello"]);

        let output = Runner::new()
            .run(spec.timeout(Duration::from_secs(5)))
            .expect("process runs");

        assert!(output.success());
        assert!(output.stdout_lossy().contains("hello"));
    }

    #[cfg(unix)]
    #[test]
    fn truncates_retained_output_without_failing_the_process() {
        let output = Runner::new()
            .run(
                CommandSpec::new("sh")
                    .args(["-c", "printf 123456789"])
                    .max_output_bytes(4),
            )
            .expect("process runs");

        assert_eq!(output.stdout, b"1234");
        assert!(output.stdout_truncated);
    }

    #[cfg(unix)]
    #[test]
    fn kills_a_child_that_exceeds_its_timeout() {
        let result = Runner::new().run(
            CommandSpec::new("sh")
                .args(["-c", "sleep 1"])
                .timeout(Duration::from_millis(20)),
        );

        assert!(matches!(result, Err(super::RunError::TimedOut { .. })));
    }
}
