//! Cooperative shutdown signalling for threads and application components.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug)]
struct Inner {
    requested: AtomicBool,
    gate: Mutex<()>,
    wake: Condvar,
}

/// A cloneable shutdown signal shared between application components.
#[derive(Debug, Clone)]
pub struct Shutdown {
    inner: Arc<Inner>,
}

impl Default for Shutdown {
    fn default() -> Self {
        Self::new()
    }
}

impl Shutdown {
    /// Create a new shutdown signal in the non-requested state.
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                requested: AtomicBool::new(false),
                gate: Mutex::new(()),
                wake: Condvar::new(),
            }),
        }
    }

    /// Request shutdown and wake all current waiters. Returns true only once.
    pub fn request(&self) -> bool {
        let _guard = self
            .inner
            .gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());

        let first_request = !self.inner.requested.swap(true, Ordering::AcqRel);
        if first_request {
            self.inner.wake.notify_all();
        }

        first_request
    }

    /// Return whether shutdown has been requested.
    pub fn is_requested(&self) -> bool {
        self.inner.requested.load(Ordering::Acquire)
    }

    /// Block until shutdown is requested.
    pub fn wait(&self) {
        if self.is_requested() {
            return;
        }

        let guard = self
            .inner
            .gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let _guard = self
            .inner
            .wake
            .wait_while(guard, |_| !self.is_requested())
            .unwrap_or_else(|error| error.into_inner());
    }

    /// Wait up to timeout for shutdown and return whether it was requested.
    pub fn wait_timeout(&self, timeout: Duration) -> bool {
        if self.is_requested() {
            return true;
        }

        let started = Instant::now();
        let mut guard = self
            .inner
            .gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());

        loop {
            if self.is_requested() {
                return true;
            }

            let remaining = timeout.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                return false;
            }

            let result = self.inner.wake.wait_timeout(guard, remaining);
            let (next_guard, wait_result) =
                result.unwrap_or_else(|error| error.into_inner());
            guard = next_guard;

            if wait_result.timed_out() && !self.is_requested() {
                return false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Shutdown;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn request_wakes_waiter() {
        let shutdown = Shutdown::new();
        let worker_signal = shutdown.clone();
        let worker = thread::spawn(move || worker_signal.wait());

        thread::sleep(Duration::from_millis(10));
        assert!(shutdown.request());
        assert!(!shutdown.request());

        worker.join().expect("waiter exits");
        assert!(shutdown.is_requested());
    }

    #[test]
    fn timeout_returns_false_until_requested() {
        let shutdown = Shutdown::new();

        assert!(!shutdown.wait_timeout(Duration::from_millis(1)));
        shutdown.request();
        assert!(shutdown.wait_timeout(Duration::from_millis(1)));
    }
}
