use rsutil_config::{ConfigErrorKind, parse_bool, parse_port, validate_non_empty};

#[test]
fn parses_whitespace_and_case_insensitive_boolean_values() {
    assert_eq!(parse_bool("FEATURE", "  TrUe  "), Ok(true));
    assert_eq!(parse_bool("FEATURE", " OFF "), Ok(false));
    assert_eq!(
        parse_bool("FEATURE", ""),
        Err(rsutil_config::ConfigError::new(
            "FEATURE",
            ConfigErrorKind::InvalidValue
        ))
    );
}

#[test]
fn accepts_maximum_port_and_rejects_zero() {
    assert_eq!(parse_port("PORT", "65535"), Ok(65535));
    assert_eq!(
        parse_port("PORT", "0").unwrap_err().kind,
        ConfigErrorKind::InvalidValue
    );
    assert!(validate_non_empty("NAME", "\t ").is_err());
}
