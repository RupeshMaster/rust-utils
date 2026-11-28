# Release policy

## Independent packages

Each crate is a separate crates.io package with its own version and independent release lifecycle. The workspace itself is not published as a unit. The repository changelog records workspace changes; package-local changelogs may be added when a package begins an independent release history.

## Semantic versioning

Published crates follow Semantic Versioning:

- Patch: backward-compatible fixes and internal changes.
- Minor: backward-compatible functionality.
- Major: breaking public API or behavior changes.

Before 1.0.0, APIs may evolve more freely, but breaking changes must still be documented. All initial packages are at version 0.1.0 and are not published by this repository.

## Release checklist

Before publishing:

1. Review the public API and compatibility impact.
2. Verify the crate name is available and appropriate on crates.io.
3. Run formatting, tests, Clippy, and rustdoc checks.
4. Review dependencies, licenses, and security advisories.
5. Update the crate version and release notes.
6. Inspect the package with cargo package --list.
7. Run cargo publish --dry-run -p crate-name.
8. Verify README links and docs.rs metadata.
9. Obtain explicit maintainer approval for publication.

## Credentials and automation

Do not commit crates.io tokens. Prefer crates.io Trusted Publishing through GitHub Actions when the package and repository are configured for it. Publishing automation must be scoped to a single crate and a protected release event.

No workflow in this repository publishes crates automatically.
