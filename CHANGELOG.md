# Changelog

Notable workspace and crate changes are documented here. Each crate is independently versioned. The project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Add exact SI/IEC byte-count parsing to rsutil-bytes, with fractional-byte validation and explicit unit/overflow errors.
- Add compound human-readable duration parsing to rsutil-config, with exact nanosecond precision and no additional dependencies.

- Complete crate-level README documentation for all eleven packages: purpose, installation, public API, examples, errors, recovery, and limitations.
- A manual release matrix connecting full/selected dispatch inputs to concrete package, version, and tag targets.
- Independent publication jobs with per-crate outcomes and non-cancelling matrix behavior.

### Changed

- Connected the existing release target selector to the manual workflow so full and selected modes publish their requested packages after preflight.
- Kept tag-triggered publication as a one-crate path and aligned the release policy, root documentation, crate catalogue, and development guidance.
- Validated immutable release tags against the exact main commit before creating GitHub Releases.

### Fixed

- rsutil-runner: output capture now retries a pipe read interrupted by a signal instead of failing the run with `OutputRead`.
- rsutil-runner: `Runner::run` no longer waits for processes started by the child. One that inherited the output pipes could delay `TimedOut` long after the timeout, or block the run indefinitely after the child had exited. A timed-out run now returns at once, and a child that exited returns its status and the output captured so far, flagged as truncated, once the timeout expires.
- rsutil-redact: `Redactor::redact` no longer leaks part of a secret that overlaps another match (`abcd` and `cdef` in `abcdef` left `ef` behind), and short secrets that occur inside `[REDACTED]` no longer corrupt markers already inserted.
