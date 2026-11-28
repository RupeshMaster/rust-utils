use rsutil_redact::{Redactor, Secret};

#[test]
fn ignores_empty_and_duplicate_secrets() {
    let mut redactor = Redactor::new();
    redactor.register_secret("");
    redactor.register_secret("token");
    redactor.register_secret("token");
    assert_eq!(redactor.secret_count(), 1);
    assert_eq!(redactor.redact("token and safe"), "[REDACTED] and safe");
}

#[test]
fn debug_output_does_not_expose_secret_or_registered_values() {
    let secret = Secret::new(String::from("private-value"));
    let redactor = Redactor::new().with_secret("registered-value");
    assert!(!format!("{secret:?}").contains("private-value"));
    assert!(!format!("{redactor:?}").contains("registered-value"));
}
