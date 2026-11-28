# Release policy

## Independent packages

Each v06 crate is a separate crates.io package with its own version and independent release lifecycle. The workspace itself is not published as a unit. One Git tag selects exactly one package.

All initial packages start at version 0.1.0. Published versions are immutable: never reuse an already published version number.

## Release tags

Tags use this format:

~~~text
v06-<package>-v<major>.<minor>.<patch>
~~~

Examples:

~~~text
v06-artifact-v0.1.0
v06-bytes-v0.1.0
v06-clip-v0.1.0
~~~

The single `release.yml` workflow handles both manual registry preflight and tag-driven publication. Each `v06-<package>-v<version>` tag selects exactly one crate; its run verifies the package and exact version from Cargo metadata, checks that the tagged commit is reachable from `main`, runs tests, Clippy, rustdoc, package verification and `cargo publish --dry-run`, then publishes only that crate and creates its matching GitHub Release. Release runs for the same tag are serialized.

The publish step checks crates.io immediately before publishing. If that exact version is already present under this repository, it skips the duplicate upload and continues to the GitHub Release. This makes reruns safe when crates.io publication succeeded but a later GitHub Release step failed. Registry lookup failures or repository metadata mismatches fail closed.

## First publication bootstrap

1. Create a crates.io account by signing in with GitHub and verify the account email.
2. Generate a crates.io API token with the `publish-new` permission.
3. Add it to the GitHub repository as an Actions secret named `CRATES_IO_API_TOKEN`. Never commit the token or paste it into chat.
4. Create the GitHub Actions environment named `release`.
5. Push one matching version tag per crate only after the release branch is merged and all checks are green.

The workflow uses the API token only for first publication. A crate cannot configure Trusted Publishing until it exists on crates.io.

Before the first tag, run the **Crate release** workflow manually from the Actions tab on `main`. A manual run performs the registry preflight for all eleven package names and runs the complete workspace quality and packageability gates; it does not publish anything. Name availability is time-sensitive and is not reserved by this check.

## Trusted Publishing

After the first publication of each crate, open that crate's crates.io Settings and add a Trusted Publisher with:

- Provider: GitHub Actions
- Repository owner: Vider06
- Repository: rust-utils
- Workflow: release.yml
- Environment: release

Repeat this for every crate. Once all eleven crates are configured, delete the `CRATES_IO_API_TOKEN` repository secret. Subsequent tags authenticate with a short-lived OIDC token from `rust-lang/crates-io-auth-action` instead of a stored API token.

The GitHub Actions environment named `release` must exist. Configure deployment-tag restrictions for `v06-*` if desired. Keep release permissions limited to `contents: write` and `id-token: write`.

## Semantic versioning

Published crates follow Semantic Versioning:

- Patch: backward-compatible fixes and internal changes.
- Minor: backward-compatible functionality.
- Major: breaking public API or behavior changes.

Before 1.0.0, APIs may evolve more freely, but breaking changes must still be documented. Each crate is versioned independently.

## Pre-publication checklist

Before pushing a release tag:

1. Review the public API and compatibility impact.
2. Run the registry preflight and confirm every intended name is available.
3. Run formatting, tests, Clippy, rustdoc, and `cargo package`.
4. Review dependencies, licenses, and security advisories.
5. Update only the intended crate's version and release notes.
6. Verify README links and docs.rs metadata.
7. Confirm the tag matches the exact package version.
8. Ensure first-publication authentication or Trusted Publishing is configured.
9. Obtain explicit maintainer approval for publication.

No release tag should be pushed until the package's first-publication authentication path is ready.
