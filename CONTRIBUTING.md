# Contributing

Thank you for contributing to rust-utils. The project values focused, reusable libraries and small, reviewable changes.

## Before opening a pull request

1. Check existing crates and issues for duplicate functionality.
2. Keep the change focused and explain the problem it solves.
3. Follow [crate design guidelines](docs/CRATE_GUIDELINES.md).
4. Add tests for behavior, edge cases, and failure paths.
5. Update the affected crate README, workspace documentation, and changelog when behavior or public APIs change.
6. Run the relevant checks from [the development guide](docs/DEVELOPMENT.md).
7. Never commit credentials, private keys, local configuration, build output, or personal data.

## Pull requests

Open a branch and target main. Describe the problem, implementation, public API/compatibility impact, actual validation performed, and platform-specific behavior. Never state that a check passed unless it was run successfully.

## Code expectations

- Prefer safe Rust; justify unsafe code with a local safety explanation.
- Avoid unnecessary dependencies and hidden global state.
- Do not silently swallow errors or turn failure into success.
- Keep platform-specific code behind explicit, documented boundaries.
- Avoid surprising process, filesystem, or network side effects.
- Public items need useful rustdoc.
- Tests should be deterministic and should not require network access.

## Documentation

Every crate must have a README beside its Cargo.toml. It must explain purpose, installation, exact public API, usage, errors/recovery (or explicitly state that the API is infallible), and limitations. See [crate guidelines](docs/CRATE_GUIDELINES.md).

## Licensing

By submitting a contribution, you agree that it is provided under the repository's Apache-2.0 license.
