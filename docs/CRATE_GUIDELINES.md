# Crate guidelines

Every package must solve one reusable problem, expose a focused API, and document its actual behavior.

## API design

- Prefer small types/functions with explicit inputs and outputs.
- Make fallible operations return a crate-specific or well-defined standard error.
- Keep errors actionable; never include secret input values in messages.
- Avoid hidden global state and surprising side effects.
- State platform, concurrency, resource-bound, and compatibility limitations.
- Keep dependencies scoped to the crate that needs them.
- Never claim guarantees that the implementation cannot provide.

## Required crate README

Every crate must contain README.md beside Cargo.toml. Include:

1. What the crate does and deliberately does not do.
2. Installation using the published package name.
3. Exact public API: exported types, functions, methods, builder defaults, error variants, and important semantics.
4. Complete examples using the real public API.
5. Every public error category, meaning, and recovery steps. If infallible, say so and document fallback behavior.
6. Platform, security, concurrency, resource, and compatibility limitations.
7. Links to related workspace guides where useful.

Never invent APIs, defaults, errors, platform support, or guarantees. Check source and tests after API changes.

## Testing and versioning

Test public behavior, boundaries, and failure paths. State OS prerequisites for integration tests. Run tests, Clippy, and rustdoc for public API changes. Each crate is independently versioned; use SemVer, update its own Cargo.toml, and never reuse a published version.
