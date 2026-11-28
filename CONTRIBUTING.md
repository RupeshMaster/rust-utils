# Contributing

Thank you for considering a contribution to rust-utils. This project values small, well-defined changes and libraries that are useful beyond a single application.

## Before opening a pull request

1. Check existing crates and open issues to avoid duplicating work.
2. Keep the change focused and explain the problem it solves.
3. Follow the [crate design guidelines](docs/CRATE_GUIDELINES.md).
4. Add or update tests for behavior, edge cases, and failures.
5. Update documentation and the changelog when behavior or public APIs change.
6. Run the relevant checks from [the development guide](docs/DEVELOPMENT.md).
7. Never commit credentials, private keys, local configuration, generated build output, or personal data.

## Pull requests

Describe the problem, approach, public API or compatibility changes, validation actually performed, and platform-specific behavior. Use a branch and open a pull request against main. Keep changes reasonably small. Never claim that a check passed unless it was actually run.

## Code expectations

- Prefer safe Rust; justify any use of unsafe with a local safety explanation.
- Avoid unnecessary dependencies.
- Do not silently swallow errors or turn failure into success.
- Keep platform-specific code behind explicit, documented boundaries.
- Avoid hidden global state and surprising process, filesystem, or network side effects.
- Public items need useful rustdoc.
- Tests must be deterministic and must not depend on network access.

## Documentation

Keep crate-specific usage and API details close to the crate. Put workspace-wide policy in docs/ and link to it rather than duplicating it.

## Licensing

By submitting a contribution, you agree that it is provided under the repository's Apache-2.0 license.
