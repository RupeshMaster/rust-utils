# Releasing crates

The `Crate release` workflow publishes packages from `main` and uses the GitHub Actions environment named `release`.

## First publication of a crate

crates.io does not allow configuring a Trusted Publisher until a crate has been published at least once. For the initial publication:

1. Sign in to [crates.io](https://crates.io/) and verify the account email address.
2. Open **Account Settings → API Tokens → New Token** and create a temporary token with the **publish-new** permission. Do not paste the token into the repository, a commit, an issue, or a chat.
3. In GitHub, open **Vider06/rust-utils → Settings → Environments → release**. Create the `release` environment if it does not exist.
4. Add an environment secret named `CRATES_IO_API_TOKEN` and paste the token value.
5. Run **Actions → Crate release** on the `main` branch. Choose `full` to publish all workspace crates, or `selected` to publish only checked crates.

The workflow performs the quality gates and `cargo publish --dry-run` before authentication. It authenticates before creating any new version tag, then publishes packages sequentially. Existing immutable tags from an interrupted attempt are validated and reused; they are never moved.

## Configure Trusted Publishing for subsequent releases

After each crate has been published once, open that crate's page on crates.io and go to **Settings → Trusted Publishing**. Add a GitHub Actions trusted publisher with:

- Repository owner: `Vider06`
- Repository name: `rust-utils`
- Workflow filename: `release.yml`
- Environment: `release`

Repeat this for every crate in the workspace. Once all crates that will be released have a Trusted Publisher configured and a successful OIDC release has been tested, remove the temporary `CRATES_IO_API_TOKEN` environment secret (and revoke the token on crates.io). Future releases will use short-lived OIDC credentials.

## Important

Publishing a crate version to crates.io is effectively permanent. Review package contents and versions before dispatching a release. Do not rerun a full release until the credentials are configured.
