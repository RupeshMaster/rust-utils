# rsutil-shutdown

A cloneable thread-safe cooperative shutdown signal. Components share clones; a request wakes all current waiters.

## Install

~~~toml
[dependencies]
rsutil-shutdown = "0.1"
~~~

## Public API

Shutdown::new() or Default creates a signal initially false. Clone shares the same signal. request() returns true only for the first request and wakes all waiters. is_requested() checks state. wait() blocks until requested. wait_timeout(duration) returns true if requested before timeout, otherwise false.

## Usage

~~~rust
use rsutil_shutdown::Shutdown;
use std::thread;
use std::time::Duration;

fn main() {
    let shutdown = Shutdown::new();
    let worker_signal = shutdown.clone();
    let worker = thread::spawn(move || {
        while !worker_signal.wait_timeout(Duration::from_millis(250)) {
            // Cooperative work/checkpoint.
        }
        // Release resources and exit.
    });
    shutdown.request();
    worker.join().expect("worker exits");
}
~~~

## Errors and recovery

There is no crate-specific Result/error API. Poisoned internal mutexes are recovered. If a waiter does not stop, ensure it uses a clone of the same signal and that request() is called. The signal does not forcibly cancel threads or interrupt arbitrary blocking I/O.
