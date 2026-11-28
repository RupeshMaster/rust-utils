# Roadmap

This roadmap describes direction, not a promise that every proposed crate will be implemented.

## Foundation

- [x] Establish the Cargo workspace.
- [x] Define crate design and documentation standards.
- [x] Add baseline CI, security scanning, and repository templates.
- [ ] Audit reusable functionality in GitRun and other projects before selecting the first crate.
- [ ] Select the first crate based on a concrete use case and a complete API design.

## First crate

- [ ] Implement a focused, independently useful library.
- [ ] Add unit and integration tests, examples, and rustdoc.
- [ ] Document supported targets and MSRV.
- [ ] Validate packaging with cargo package --dry-run.
- [ ] Review dependency, license, and security impact.

## Publishing

- [ ] Establish per-crate versioning and release notes.
- [ ] Configure trusted publishing only when a crate is ready.
- [ ] Publish the first stable crate after review and explicit maintainer approval.

## Ongoing quality

- Keep dependencies minimal and reviewed.
- Keep platform support explicit and tested.
- Prefer backward-compatible changes within a stable major version.
- Remove or revise roadmap items when evidence changes.
