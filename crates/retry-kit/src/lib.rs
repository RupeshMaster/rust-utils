//! Synchronous retry policies, exponential backoff, jitter, and monotonic deadlines.

use std::error::Error as StdError;
use std::fmt;
use std::thread;
use std::time::{Duration, Instant};

use getrandom::fill as fill_random;

/// Retry configuration.
#[derive(Debug, Clone, Copy)]
pub struct RetryPolicy {
    maximum_attempts: usize,
    initial_delay: Duration,
    maximum_delay: Duration,
    multiplier: u32,
    jitter_fraction: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            maximum_attempts: 3,
            initial_delay: Duration::from_millis(100),
            maximum_delay: Duration::from_secs(2),
            multiplier: 2,
            jitter_fraction: 0.0,
        }
    }
}

impl RetryPolicy {
    /// Create a policy with the specified maximum attempts, including the first call.
    pub fn new(maximum_attempts: usize) -> Self {
        Self {
            maximum_attempts: maximum_attempts.max(1),
            ..Self::default()
        }
    }

    /// Set the maximum attempts, including the first call.
    pub fn max_attempts(mut self, maximum_attempts: usize) -> Self {
        self.maximum_attempts = maximum_attempts.max(1);
        self
    }

    /// Configure exponential backoff.
    pub fn backoff(
        mut self,
        initial_delay: Duration,
        maximum_delay: Duration,
        multiplier: u32,
    ) -> Self {
        self.initial_delay = initial_delay;
        self.maximum_delay = maximum_delay.max(initial_delay);
        self.multiplier = multiplier.max(1);
        self
    }

    /// Configure symmetric random jitter in the range from 0.0 to 1.0.
    ///
    /// For example, 0.2 varies each delay by up to 20 percent in either direction.
    pub fn jitter(mut self, fraction: f64) -> Self {
        self.jitter_fraction = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    /// Calculate the delay before a retry numbered from one.
    pub fn delay_for_retry(&self, retry_number: usize) -> Duration {
        let exponent = u32::try_from(retry_number.saturating_sub(1)).unwrap_or(u32::MAX);
        let factor = self.multiplier.saturating_pow(exponent);
        let base = self
            .initial_delay
            .saturating_mul(factor)
            .min(self.maximum_delay);

        if self.jitter_fraction == 0.0 || base.is_zero() {
            return base;
        }

        let Some(sample) = cryptographic_unit_interval() else {
            // Retry jitter is a reliability feature, not a security boundary.
            // If OS entropy is unavailable, fall back to deterministic backoff.
            return base;
        };

        let spread = self.jitter_fraction;
        let scale = (1.0 - spread) + (sample * spread * 2.0);
        let seconds = (base.as_secs_f64() * scale).min(self.maximum_delay.as_secs_f64());

        Duration::from_secs_f64(seconds)
    }

    /// Return the maximum number of attempts.
    pub const fn maximum_attempts(&self) -> usize {
        self.maximum_attempts
    }
}

/// Sample a uniform value in [0, 1) using the operating system CSPRNG.
fn cryptographic_unit_interval() -> Option<f64> {
    let mut bytes = [0_u8; 8];
    fill_random(&mut bytes).ok()?;

    // Use 53 random bits, the precision of an f64 significand.
    let mantissa = u64::from_ne_bytes(bytes) >> 11;
    Some(mantissa as f64 / (1_u64 << 53) as f64)
}

/// The final retry failure, including the number of attempts made.
#[derive(Debug)]
pub struct RetryError<E> {
    /// Number of operation attempts that were performed.
    pub attempts: usize,
    /// Error returned by the final operation attempt.
    pub source: E,
}

impl<E: fmt::Display> fmt::Display for RetryError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "operation failed after {} attempt(s): {}",
            self.attempts, self.source
        )
    }
}

impl<E: StdError + 'static> StdError for RetryError<E> {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.source)
    }
}

/// Run an operation until it succeeds, a failure is not retryable, or attempts are exhausted.
pub fn retry_if<T, E, F, P>(
    policy: RetryPolicy,
    mut should_retry: P,
    mut operation: F,
) -> Result<T, RetryError<E>>
where
    F: FnMut() -> Result<T, E>,
    P: FnMut(&E) -> bool,
{
    let mut attempt = 0;

    loop {
        attempt += 1;

        match operation() {
            Ok(value) => return Ok(value),
            Err(source) => {
                if attempt >= policy.maximum_attempts || !should_retry(&source) {
                    return Err(RetryError {
                        attempts: attempt,
                        source,
                    });
                }

                thread::sleep(policy.delay_for_retry(attempt));
            }
        }
    }
}

/// Retry every error until success or the configured maximum attempt count.
pub fn retry<T, E, F>(policy: RetryPolicy, operation: F) -> Result<T, RetryError<E>>
where
    F: FnMut() -> Result<T, E>,
{
    retry_if(policy, |_| true, operation)
}

/// A monotonic deadline represented without wall-clock time.
#[derive(Debug, Clone, Copy)]
pub struct Deadline {
    started_at: Instant,
    timeout: Duration,
}

impl Deadline {
    /// Create a deadline that expires after timeout.
    pub fn after(timeout: Duration) -> Self {
        Self {
            started_at: Instant::now(),
            timeout,
        }
    }

    /// Return whether the deadline has expired.
    pub fn is_elapsed(&self) -> bool {
        self.started_at.elapsed() >= self.timeout
    }

    /// Return the remaining duration, or zero when expired.
    pub fn remaining(&self) -> Duration {
        self.timeout.saturating_sub(self.started_at.elapsed())
    }
}

#[cfg(test)]
mod tests {
    use super::{Deadline, RetryPolicy, retry_if};
    use std::cell::Cell;
    use std::time::Duration;

    #[test]
    fn retries_until_operation_succeeds() {
        let calls = Cell::new(0);
        let policy = RetryPolicy::new(3).backoff(Duration::ZERO, Duration::ZERO, 2);

        let result = retry_if(
            policy,
            |_| true,
            || {
                let current = calls.get() + 1;
                calls.set(current);

                if current < 3 {
                    Err("temporary")
                } else {
                    Ok(42)
                }
            },
        );

        assert_eq!(result.expect("retry succeeds"), 42);
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn does_not_retry_permanent_errors() {
        let calls = Cell::new(0);
        let result = retry_if(
            RetryPolicy::new(5),
            |_| false,
            || {
                calls.set(calls.get() + 1);
                Err::<(), _>("permanent")
            },
        );

        assert_eq!(result.expect_err("failure").attempts, 1);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn deadline_counts_down_monotonically() {
        let deadline = Deadline::after(Duration::from_millis(1));
        std::thread::sleep(Duration::from_millis(5));

        assert!(deadline.is_elapsed());
        assert!(deadline.remaining().is_zero());
    }
}
