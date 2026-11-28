# rsutil-retry

Synchronous retry policies with bounded attempts, exponential backoff, optional jitter, retry predicates, and monotonic deadlines.

## Install

~~~toml
[dependencies]
rsutil-retry = "0.1.0"
~~~

## Usage

~~~rust
use rsutil_retry::{retry_if, RetryPolicy};

let policy = RetryPolicy::default()
    .max_attempts(5)
    .backoff(
        std::time::Duration::from_millis(100),
        std::time::Duration::from_secs(3),
        2,
    )
    .jitter(0.2);

let result = retry_if(
    policy,
    |error: &std::io::Error| error.kind() == std::io::ErrorKind::ConnectionReset,
    || connect_to_service(),
)?;
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

The initial API is synchronous and uses the calling thread for sleeping. Async runtimes are deliberately not required. The maximum number of attempts includes the first call. Deadline is a monotonic timer helper; it does not automatically interrupt a blocking operation.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
