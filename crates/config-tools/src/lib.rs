//! Environment parsing and configuration validation helpers.

use std::env;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

/// The category of a configuration error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigErrorKind {
    /// A required environment variable was not present.
    Missing,
    /// An environment variable contained non-Unicode data.
    NotUnicode,
    /// A value could not be parsed or did not satisfy validation.
    InvalidValue,
}

/// A configuration error that does not retain or print the raw input value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    /// Configuration key or field name.
    pub name: String,
    /// Failure category.
    pub kind: ConfigErrorKind,
}

impl ConfigError {
    /// Construct a configuration error.
    pub fn new(name: impl Into<String>, kind: ConfigErrorKind) -> Self {
        Self {
            name: name.into(),
            kind,
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self.kind {
            ConfigErrorKind::Missing => "is required but missing",
            ConfigErrorKind::NotUnicode => "contains non-Unicode data",
            ConfigErrorKind::InvalidValue => "has an invalid value",
        };
        write!(formatter, "configuration {} {reason}", self.name)
    }
}

impl std::error::Error for ConfigError {}

/// Read a required Unicode environment variable.
pub fn required_var(name: &str) -> Result<String, ConfigError> {
    match env::var(name) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Err(ConfigError::new(name, ConfigErrorKind::Missing)),
        Err(env::VarError::NotUnicode(_)) => {
            Err(ConfigError::new(name, ConfigErrorKind::NotUnicode))
        }
    }
}

/// Read an optional Unicode environment variable.
pub fn optional_var(name: &str) -> Result<Option<String>, ConfigError> {
    match env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => {
            Err(ConfigError::new(name, ConfigErrorKind::NotUnicode))
        }
    }
}

/// Read and parse a required environment variable.
pub fn parse_var<T>(name: &str) -> Result<T, ConfigError>
where
    T: FromStr,
{
    required_var(name)?
        .parse()
        .map_err(|_| ConfigError::new(name, ConfigErrorKind::InvalidValue))
}

/// Parse a boolean from common configuration spellings.
pub fn parse_bool(name: &str, value: &str) -> Result<bool, ConfigError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(ConfigError::new(name, ConfigErrorKind::InvalidValue)),
    }
}

/// Parse a TCP/UDP port in the range 1 through 65535.
pub fn parse_port(name: &str, value: &str) -> Result<u16, ConfigError> {
    let port = value
        .parse::<u16>()
        .map_err(|_| ConfigError::new(name, ConfigErrorKind::InvalidValue))?;

    if port == 0 {
        return Err(ConfigError::new(name, ConfigErrorKind::InvalidValue));
    }

    Ok(port)
}

/// Reject a value that is empty or consists only of whitespace.
pub fn validate_non_empty(name: &str, value: &str) -> Result<(), ConfigError> {
    if value.trim().is_empty() {
        Err(ConfigError::new(name, ConfigErrorKind::InvalidValue))
    } else {
        Ok(())
    }
}

/// Require an existing regular file.
pub fn validate_existing_file(name: &str, path: impl AsRef<Path>) -> Result<(), ConfigError> {
    let metadata = std::fs::metadata(path)
        .map_err(|_| ConfigError::new(name, ConfigErrorKind::InvalidValue))?;

    if metadata.is_file() {
        Ok(())
    } else {
        Err(ConfigError::new(name, ConfigErrorKind::InvalidValue))
    }
}

/// Require an existing directory.
pub fn validate_existing_directory(
    name: &str,
    path: impl AsRef<Path>,
) -> Result<(), ConfigError> {
    let metadata = std::fs::metadata(path)
        .map_err(|_| ConfigError::new(name, ConfigErrorKind::InvalidValue))?;

    if metadata.is_dir() {
        Ok(())
    } else {
        Err(ConfigError::new(name, ConfigErrorKind::InvalidValue))
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_bool, parse_port, validate_non_empty, ConfigErrorKind};

    #[test]
    fn parses_boolean_spellings() {
        assert_eq!(parse_bool("FEATURE", "YES"), Ok(true));
        assert_eq!(parse_bool("FEATURE", "off"), Ok(false));

        assert_eq!(
            parse_bool("FEATURE", "sometimes")
                .expect_err("invalid boolean")
                .kind,
            ConfigErrorKind::InvalidValue
        );
    }

    #[test]
    fn validates_network_ports() {
        assert_eq!(parse_port("PORT", "443"), Ok(443));
        assert!(parse_port("PORT", "0").is_err());
        assert!(parse_port("PORT", "65536").is_err());
    }

    #[test]
    fn rejects_blank_required_values() {
        assert!(validate_non_empty("NAME", "  ").is_err());
        assert!(validate_non_empty("NAME", "service").is_ok());
    }
}
