# Security policy

Security is part of each crate's API contract. Packages should validate untrusted input, document trust boundaries, and use conservative defaults.

## Reporting a vulnerability

Do not publish vulnerability details in a public issue or pull request.

Use GitHub's private vulnerability reporting feature for this repository when available. If private reporting is unavailable, contact the repository owner through the GitHub profile and request a private security contact.

Include the affected crate and version/commit, impact, safe reproduction steps or proof of concept, and known mitigations. Remove credentials and personal data from reports. Please allow maintainers reasonable time to investigate and prepare a fix before public disclosure.

## Supported versions

Until a crate has a published release policy, security fixes are handled on the default branch. Once packages are published, their support status and minimum supported versions will be documented here and in release notes.

## Maintainer practices

- Review dependency advisories and lockfile changes.
- Keep GitHub Actions permissions minimal.
- Never store credentials in source control or workflow files.
- Avoid shell interpolation of untrusted input.
- Bound resource use for parsers, subprocesses, and network operations.
- Document required privileges and platform assumptions.
- Treat checksum verification and signature authentication as different guarantees; public keys must come from a trusted source.

See the individual crate README files for package-specific trust boundaries and limitations.
