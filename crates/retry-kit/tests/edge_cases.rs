use std::time::Duration;
use v06_retry::RetryPolicy;

#[test]
fn clamps_attempts_and_backoff_configuration() {
    let policy = RetryPolicy::new(0)
        .backoff(Duration::from_millis(5), Duration::from_millis(1), 0);
    assert_eq!(policy.maximum_attempts(), 1);
    assert_eq!(policy.delay_for_retry(1), Duration::from_millis(5));
    assert_eq!(policy.delay_for_retry(100), Duration::from_millis(5));
}

#[test]
fn jitter_never_exceeds_the_configured_maximum() {
    let policy = RetryPolicy::new(3)
        .backoff(Duration::from_millis(100), Duration::from_millis(150), 2)
        .jitter(1.0);
    for retry_number in 1..100 {
        assert!(policy.delay_for_retry(retry_number) <= Duration::from_millis(150));
    }
}
