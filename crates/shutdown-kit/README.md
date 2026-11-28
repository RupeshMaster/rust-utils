# rsutil-shutdown

A small, cloneable shutdown signal for coordinating graceful application termination across threads.

## Install

~~~toml
[dependencies]
rsutil-shutdown = "0.1.0"
~~~

## Usage

~~~rust
use rsutil_shutdown::Shutdown;
use std::thread;

let shutdown = Shutdown::new();
let worker_signal = shutdown.clone();

let worker = thread::spawn(move || {
    worker_signal.wait();
    // Finish current work and release resources.
});

shutdown.request();
worker.join().expect("worker exits");
~~~

The crate does not install operating-system signal handlers. Applications can connect Ctrl-C or service-manager signals to Shutdown::request using their preferred platform integration.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
