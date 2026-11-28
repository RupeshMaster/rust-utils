# rsutil-config

Small helpers for reading environment variables and validating values before application startup.

## Install

~~~toml
[dependencies]
rsutil-config = "0.1.0"
~~~

## Usage

~~~rust
use rsutil_config::{parse_bool, parse_port, required_var};

let mode = required_var("APP_MODE")?;
let enabled = parse_bool("APP_ENABLED", "true")?;
let port = parse_port("APP_PORT", "8080")?;

println!("{mode}: enabled={enabled}, port={port}");
# Ok::<(), rsutil_config::ConfigError>(())
~~~

Errors identify the configuration key and failure category, but do not include the raw value. This avoids accidentally echoing credentials or tokens into logs.

The crate provides environment parsing and common validation; it is not a TOML, YAML, or JSON configuration-file parser.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
