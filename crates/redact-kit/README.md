# redact-kit

Redact registered secret strings from diagnostics and wrap sensitive values so their debug representation never reveals contents.

## Usage

~~~rust
use redact_kit::{Redactor, Secret};

let token = Secret::new(String::from("token-value"));
let redactor = Redactor::new().with_secret(token.expose());
let diagnostic = redactor.redact("authorization: token-value");

assert_eq!(diagnostic, "authorization: [REDACTED]");
println!("{token:?}"); // Secret([REDACTED])
~~~

The redactor only knows secrets explicitly registered with it. It is not a general-purpose parser for arbitrary logs, URLs, or key/value formats. Register every secret before producing diagnostics, and avoid formatting the original value directly.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
