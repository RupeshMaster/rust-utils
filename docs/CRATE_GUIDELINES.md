# Crate design guidelines

A crate belongs here when it solves a recurring problem with a clear, stable contract and is useful outside one application.

## Before implementation

- Identify a concrete use case and likely consumers.
- Search crates.io and existing Rust ecosystem solutions.
- Check whether an established crate already solves the problem well.
- Define the crate's responsibility and non-goals.
- Identify platform, privilege, filesystem, process, and network assumptions.
- Check the package name on crates.io before planning publication.

## API design

- Keep the public surface small and cohesive.
- Prefer explicit configuration over hidden environment-dependent behavior.
- Return structured errors that preserve useful context.
- Avoid panics for invalid caller input.
- Make resource limits and timeouts configurable or clearly documented.
- Avoid exposing implementation-specific types unless they are part of the intended contract.
- Document behavior on unsupported platforms.
- Keep synchronous APIs synchronous; async integrations should be optional.

## Safety and security

- Prefer safe Rust.
- Any unsafe block needs a precise safety comment explaining its invariants.
- Treat paths, URLs, process arguments, environment variables, and network data as untrusted.
- Avoid shell invocation when direct process argument APIs are available.
- Use secure randomness for security-sensitive tokens.
- Bound input sizes, retries, and execution time.
- Do not weaken permissions or silently fall back to insecure behavior.
- Avoid implying that a checksum provides authenticity; authenticity requires a trusted signature key.

## Dependencies

- Prefer a small dependency tree.
- Justify dependencies that add native libraries, build scripts, or platform-specific requirements.
- Avoid wildcard versions.
- Do not use Git dependencies for published crates unless there is a compelling, documented reason.
- Review license compatibility and advisories.
- Do not wrap an established crate unless the wrapper adds a cohesive, documented contract.

## Testing

A crate should include, as applicable:

- Unit tests for core logic.
- Integration tests for public behavior.
- Negative tests for invalid input and failures.
- Platform-gated tests for platform-specific code.
- Deterministic tests that do not require Internet access or a graphical session.
- Documentation examples that compile.

## Documentation

Every crate should explain its purpose and non-goals, installation and a minimal usage example, supported platforms and known limitations, MSRV and feature flags, error behavior and relevant security considerations, and links to API documentation and source repository.

## Publication readiness

Do not publish a crate merely because it compiles. Require a reviewed API, tests, documentation, license metadata, changelog, package inspection, and an explicit release decision. Verify package-name availability and dependency/license policy before the first publication.
