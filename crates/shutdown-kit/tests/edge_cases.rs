use std::time::Duration;
use rsutil_shutdown::Shutdown;

#[test]
fn wait_observes_a_request_that_precedes_the_wait() {
    let shutdown = Shutdown::new();
    assert!(shutdown.request());
    shutdown.wait();
    assert!(shutdown.wait_timeout(Duration::ZERO));
}

#[test]
fn zero_timeout_does_not_wait_for_an_unrequested_shutdown() {
    let shutdown = Shutdown::new();
    assert!(!shutdown.wait_timeout(Duration::ZERO));
}
