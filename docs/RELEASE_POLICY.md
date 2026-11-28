# Release policy

## Independent packages

The workspace contains eleven independently versioned Cargo packages. The workspace is not published as a unit. Each package is released under `rsutil-<crate>-v<version>`. Published versions are immutable and must never be reused.

## Release entry points

The release.yml workflow supports:

- Manual dispatch from main: choose full to select all eleven crates, or selected and check one or more package inputs. Runs from other refs and empty selections are rejected.
- Tag push: a valid `rsutil-<crate>-v<major>.<minor>.<patch>` tag publishes exactly one package. The tag must point to a commit reachable from main.

Manual runs first execute registry/package preflight and the complete workspace quality gate. The target selector then creates a matrix with the exact package, Cargo version, and tag. One matrix job is created per selected crate. fail-fast is false and max-parallel is one, so one failure does not cancel later packages and registry writes remain serialized.

Each package job revalidates the package/version/tag, runs formatting, package tests, Clippy, rustdoc, cargo package, checks the exact crates.io version, performs cargo publish --dry-run when needed, and publishes only that crate. The matching immutable Git tag and GitHub Release are created after publication. Existing tags must point to the exact release commit; they are never moved.

Tag pushes retain the one-crate path. GitHub Actions token-created tags do not start a second workflow run; the matrix job completes the matching GitHub Release itself.

## Registry and reruns

The workflow checks crates.io immediately before publishing. If the exact version exists and repository metadata matches this project, duplicate upload is skipped. Lookup failures or repository metadata mismatches fail closed. Reruns after a successful registry upload can finish tag/release creation without trying to republish the version.

## First publication and authentication

Create and verify the crates.io owner account and configure the GitHub Actions environment named release. CRATES_IO_API_TOKEN is supported as a bootstrap repository secret; scope it minimally and never commit/disclose it.

After a crate exists on crates.io, configure Trusted Publishing in that crate's settings: provider GitHub Actions, owner Vider06, repository rust-utils, workflow release.yml, environment release. Repeat for each package. Remove the bootstrap token after all packages use OIDC through rust-lang/crates-io-auth-action.

## Versioning and approval

Use SemVer independently per crate: patch for compatible fixes, minor for compatible features, major for breaking public API/behavior. Update that crate's Cargo.toml and changelog before tagging. Before publication, review APIs, metadata, dependencies, licenses, advisories, docs.rs metadata, authentication, and obtain explicit maintainer approval. Green CI is not publication approval.
