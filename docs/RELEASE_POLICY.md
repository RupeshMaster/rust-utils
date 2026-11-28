# Release policy

## Independent packages

Each crate is a separate crates.io package with its own version, changelog, documentation, and release history. The workspace itself is not published as a unit.

## Semantic versioning

Published crates follow Semantic Versioning:

- Patch: backward-compatible fixes and internal changes.
- Minor: backward-compatible functionality.
- Major: breaking public API or behavior changes.

Before a crate reaches 1.0.0, its API may evolve more freely, but breaking changes must still be documented.

## Release checklist

Before publishing:

1. Review the public API and compatibility impact.
2. Run formatting, tests, Clippy, and rustdoc checks.
3. Review dependencies, licenses, and security advisories.
4. Update the crate changelog and version.
5. Inspect the package with cargo package --list.
6. Run cargo publish --dry-run -p crate-name.
7. Verify README links and docs.rs metadata.
8. Obtain explicit maintainer approval for publication.

## Credentials and automation

Do not commit crates.io tokens. Prefer crates.io Trusted Publishing through GitHub Actions when the package and repository are configured for it. Publishing automation must be scoped to a single crate and a protected release event.

No workflow in this repository publishes crates automatically at this stage.
