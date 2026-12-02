//! Environment parsing and configuration validation helpers.

use std::env;
use std::fmt;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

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
pub fn validate_existing_directory(name: &str, path: impl AsRef<Path>) -> Result<(), ConfigError> {
    let metadata = std::fs::metadata(path)
        .map_err(|_| ConfigError::new(name, ConfigErrorKind::InvalidValue))?;

    if metadata.is_dir() {
        Ok(())
    } else {
        Err(ConfigError::new(name, ConfigErrorKind::InvalidValue))
    }
}

/// Parse a human-readable duration into a Duration.
///
/// Components can be concatenated or separated by whitespace. Supported
/// case-sensitive units are ns, us, ms, s, m, h, and d. Decimal components
/// are accepted only when they resolve to exact nanoseconds. Negative values,
/// unknown units, and sub-nanosecond precision are rejected.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use rsutil_config::parse_duration;
/// assert_eq!(parse_duration("TIMEOUT", "30s"), Ok(Duration::from_secs(30)));
/// assert_eq!(parse_duration("TIMEOUT", "1h30m"), Ok(Duration::from_secs(5_400)));
/// ```
pub fn parse_duration(name: &str, value: &str) -> Result<Duration, ConfigError> {
    let invalid = || ConfigError::new(name, ConfigErrorKind::InvalidValue);
    let input = value.trim();
    if input.is_empty() {
        return Err(invalid());
    }
    let bytes = input.as_bytes();
    let mut position = 0;
    let mut total_ns = 0_u128;
    let mut components = 0_u32;

    while position < bytes.len() {
        while position < bytes.len() && bytes[position].is_ascii_whitespace() {
            position += 1;
        }
        if position == bytes.len() {
            break;
        }
        let start = position;
        while position < bytes.len() && bytes[position].is_ascii_digit() {
            position += 1;
        }
        if start == position {
            return Err(invalid());
        }
        let whole = input[start..position]
            .parse::<u128>()
            .map_err(|_| invalid())?;
        let fraction = if position < bytes.len() && bytes[position] == b'.' {
            position += 1;
            let start = position;
            while position < bytes.len() && bytes[position].is_ascii_digit() {
                position += 1;
            }
            if start == position {
                return Err(invalid());
            }
            Some(&input[start..position])
        } else {
            None
        };
        let unit_start = position;
        while position < bytes.len() && bytes[position].is_ascii_alphabetic() {
            position += 1;
        }
        if unit_start == position {
            return Err(invalid());
        }
        let scale = match &input[unit_start..position] {
            "ns" => 1_u128,
            "us" => 1_000,
            "ms" => 1_000_000,
            "s" => 1_000_000_000,
            "m" => 60_000_000_000,
            "h" => 3_600_000_000_000,
            "d" => 86_400_000_000_000,
            _ => return Err(invalid()),
        };
        let mut component = whole.checked_mul(scale).ok_or_else(invalid)?;
        if let Some(fraction) = fraction {
            let denominator = 10_u128
                .checked_pow(u32::try_from(fraction.len()).map_err(|_| invalid())?)
                .ok_or_else(invalid)?;
            let numerator = fraction.parse::<u128>().map_err(|_| invalid())?;
            let scaled = numerator.checked_mul(scale).ok_or_else(invalid)?;
            if scaled % denominator != 0 {
                return Err(invalid());
            }
            component = component
                .checked_add(scaled / denominator)
                .ok_or_else(invalid)?;
        }
        total_ns = total_ns.checked_add(component).ok_or_else(invalid)?;
        components += 1;
    }
    if components == 0 {
        return Err(invalid());
    }
    let seconds = u64::try_from(total_ns / 1_000_000_000).map_err(|_| invalid())?;
    let nanos = (total_ns % 1_000_000_000) as u32;
    Ok(Duration::new(seconds, nanos))
}

#[cfg(test)]
mod tests {
    use super::{ConfigErrorKind, parse_bool, parse_duration, parse_port, validate_non_empty};
    use std::time::Duration;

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
    fn parses_duration_units_and_compound_values() {
        assert_eq!(
            parse_duration("TIMEOUT", "30s"),
            Ok(Duration::from_secs(30))
        );
        assert_eq!(
            parse_duration("TIMEOUT", "1h30m"),
            Ok(Duration::from_secs(5_400))
        );
        assert_eq!(
            parse_duration("TIMEOUT", "1h 30m"),
            Ok(Duration::from_secs(5_400))
        );
        assert_eq!(
            parse_duration("TIMEOUT", "500ms"),
            Ok(Duration::from_millis(500))
        );
        assert_eq!(
            parse_duration("TIMEOUT", "1.25s"),
            Ok(Duration::from_millis(1_250))
        );
        assert_eq!(
            parse_duration("TIMEOUT", "250us"),
            Ok(Duration::from_micros(250))
        );
    }

    #[test]
    fn rejects_invalid_duration_values() {
        for value in ["", " ", "-1s", "1", "1fortnight", "1.s", "0.1ns", "1sxyz"] {
            assert_eq!(
                parse_duration("TIMEOUT", value).unwrap_err().kind,
                ConfigErrorKind::InvalidValue,
                "value: {value}"
            );
        }
        assert!(parse_duration("TIMEOUT", "18446744073709551616s").is_err());
    }

    #[test]
    fn rejects_blank_required_values() {
        assert!(validate_non_empty("NAME", "  ").is_err());
        assert!(validate_non_empty("NAME", "service").is_ok());
    }
}
