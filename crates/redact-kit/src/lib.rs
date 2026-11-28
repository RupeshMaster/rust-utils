//! Redaction helpers for registered secrets and debug-safe secret wrappers.

use std::fmt;

/// A value whose debug representation never exposes its contents.
pub struct Secret<T> {
    value: T,
}

impl<T> Secret<T> {
    /// Wrap a sensitive value.
    pub const fn new(value: T) -> Self {
        Self { value }
    }

    /// Borrow the underlying value. Callers must not log the returned value.
    pub const fn expose(&self) -> &T {
        &self.value
    }

    /// Consume the wrapper and return the underlying value.
    pub fn into_inner(self) -> T {
        self.value
    }
}

impl<T> fmt::Debug for Secret<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret([REDACTED])")
    }
}

/// Redacts explicitly registered secret strings from text.
#[derive(Default, Clone)]
pub struct Redactor {
    secrets: Vec<String>,
}

impl fmt::Debug for Redactor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Redactor")
            .field("registered_secret_count", &self.secrets.len())
            .finish()
    }
}

impl Redactor {
    /// Create an empty redactor.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a secret string. Empty strings are ignored.
    pub fn register_secret(&mut self, secret: impl Into<String>) {
        let secret = secret.into();

        if !secret.is_empty() && !self.secrets.contains(&secret) {
            self.secrets.push(secret);
        }
    }

    /// Return a redactor initialized with one secret.
    pub fn with_secret(mut self, secret: impl Into<String>) -> Self {
        self.register_secret(secret);
        self
    }

    /// Replace registered secrets with the literal marker \\[REDACTED\\].
    ///
    /// Longer secrets are replaced first.
    pub fn redact(&self, input: &str) -> String {
        let mut secrets: Vec<&str> = self.secrets.iter().map(String::as_str).collect();
        secrets.sort_by_key(|secret| std::cmp::Reverse(secret.len()));

        let mut output = input.to_owned();
        for secret in secrets {
            output = output.replace(secret, "[REDACTED]");
        }

        output
    }

    /// Return the number of registered non-empty secrets.
    pub fn secret_count(&self) -> usize {
        self.secrets.len()
    }
}

#[cfg(test)]
mod tests {
    use super::{Redactor, Secret};

    #[test]
    fn replaces_registered_secrets_longest_first() {
        let redactor = Redactor::new()
            .with_secret("token")
            .with_secret("token-value");

        assert_eq!(redactor.redact("value=token-value"), "value=[REDACTED]");
    }

    #[test]
    fn secret_debug_output_is_redacted() {
        let secret = Secret::new(String::from("do-not-print"));

        assert_eq!(format!("{secret:?}"), "Secret([REDACTED])");
        assert_eq!(secret.expose(), "do-not-print");
    }
}
