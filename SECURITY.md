# Security policy

Security is part of the API contract. Crates in this workspace should validate untrusted input, document trust boundaries, and choose conservative defaults.

## Reporting a vulnerability

Please do not publish vulnerability details in a public issue or pull request.

Use GitHub's private vulnerability reporting feature for this repository when it is available. If private reporting is unavailable, contact the repository owner through the GitHub profile and request a private security contact.

Include the affected crate and version or commit, a concise impact description, reproduction steps or a proof of concept if safe to share, and known mitigations.

Please allow maintainers reasonable time to investigate and prepare a fix before public disclosure.

## Supported versions

Until a crate has a published release policy, security fixes are handled on the default branch. Once crates are published, their individual support status and minimum supported versions will be documented here and in their release notes.

## Maintainer practices

- Review dependency advisories and lockfile changes.
- Keep GitHub Actions permissions minimal.
- Never store credentials in source control or workflow files.
- Avoid shell interpolation of untrusted input.
- Bound resource usage for parsers, subprocesses, and network operations.
- Document required privileges and platform assumptions.
