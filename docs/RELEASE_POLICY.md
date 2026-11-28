# Release policy

## Independent packages

Each crate is a separate crates.io package with its own version and independent release lifecycle. The workspace itself is not published as a unit. One Git tag selects exactly one package.

All initial packages start at version 0.1.0. Published versions are immutable: never reuse an already published version number.

## Release workflow

The single `release.yml` workflow supports two entry points:

- **Manual dispatch on `main`:** the workflow accepts no user-supplied inputs and always releases all eleven crates. This keeps the build output independent of dispatch parameters and satisfies the repository's workflow security policy. The workflow creates one independent matrix job per crate.
- **Version tag push:** a `rsutil-<crate>-v<version>` tag continues to select exactly one crate, preserving the tag-driven release path.

For each selected crate, the workflow validates its current Cargo.toml version, confirms the commit is reachable from `main`, runs formatting, tests, Clippy, rustdoc and package verification, checks crates.io, performs `cargo publish --dry-run` when needed, publishes only that crate, and creates its matching GitHub Release and version tag. Matrix jobs use `fail-fast: false`, so a failure in one crate does not cancel the other selected releases. Each crate has an independent result.

Manual release runs must be started from `main`. They create the matching `rsutil-<crate>-v<version>` Git tag at the selected main commit. Existing tags are never moved: if a tag already points to a different commit, that crate's release fails closed.

The publish step checks crates.io immediately before publishing. If that exact version is already present under this repository, it skips the duplicate upload and continues to the GitHub Release. This makes reruns safe when crates.io publication succeeded but a later GitHub Release step failed. Registry lookup failures or repository metadata mismatches fail closed.

## First publication bootstrap

1. Create a crates.io account by signing in with GitHub and verify the account email.
2. Generate a crates.io API token with the `publish-new` permission.
3. Add it to the GitHub repository as an Actions secret named `CRATES_IO_API_TOKEN`. Never commit the token or paste it into chat.
4. Create the GitHub Actions environment named `release`.
5. Configure first-publication authentication or Trusted Publishing for each crate before starting a release.

The workflow uses the API token only for first publication. A crate cannot configure Trusted Publishing until it exists on crates.io.

## Trusted Publishing

After the first publication of each crate, open that crate's crates.io Settings and add a Trusted Publisher with:

- Provider: GitHub Actions
- Repository owner: Vider06
- Repository: rust-utils
- Workflow: release.yml
- Environment: release

Repeat this for every crate. Once all eleven crates are configured, delete the `CRATES_IO_API_TOKEN` repository secret. Subsequent releases authenticate with a short-lived OIDC token from `rust-lang/crates-io-auth-action` instead of a stored API token.

The GitHub Actions environment named `release` must exist. Configure deployment-tag restrictions for `rsutil-*-v*` if desired. Keep release permissions limited to `contents: write` and `id-token: write`.

## Semantic versioning

Published crates follow Semantic Versioning:

- Patch: backward-compatible fixes and internal changes.
- Minor: backward-compatible functionality.
- Major: breaking public API or behavior changes.

Before 1.0.0, APIs may evolve more freely, but breaking changes must still be documented. Each crate is versioned independently.

## Pre-publication checklist

Before starting a release:

1. Review the public API and compatibility impact.
2. Select only the intended crates; use `full` only when all eleven are ready.
3. Confirm each selected crate's version was updated and has not already been published.
4. Run formatting, tests, Clippy, rustdoc, and `cargo package`.
5. Review dependencies, licenses, and security advisories.
6. Verify README links and docs.rs metadata.
7. Ensure first-publication authentication or Trusted Publishing is configured.
8. Obtain explicit maintainer approval for publication.

No release should be started until the package's first-publication authentication path is ready.
