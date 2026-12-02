# Accessibility

rust-utils aims to make its libraries and documentation usable by as many developers
and users as reasonably possible. Accessibility is considered part of API design,
documentation, examples, and project maintenance.

## Project interface

rust-utils is a collection of Rust libraries, not an end-user graphical application.
The crates do not provide their own user interface, website, or interactive terminal
experience. Accessibility of an application that uses these libraries therefore
depends primarily on that application's interface and the way it presents data and
errors.

The `rsutil-clip` crate accesses the native text clipboard. It does not provide a
separate interface or clipboard service, and it requires an available desktop
session and native clipboard backend.

## Supported environments

The workspace requires Rust 1.95 or newer. Platform and runtime support are
crate-specific; not every crate has identical requirements.

- The clipboard crate documents Windows, macOS, and Linux desktop sessions.
- Filesystem and process-related behavior depends on the guarantees and facilities
  of the host operating system and filesystem.
- Clipboard access may be unavailable in headless environments. Tests or applications
  running without a desktop session need an appropriate virtual or native clipboard
  backend.
- System information is best-effort. Some values may be unavailable or constrained
  by the operating system, container, or runtime environment.

Consult each crate's README for its exact requirements, limitations, and recovery
guidance. We do not claim that every crate works on every target or runtime.

## Accessibility practices

We aim to:

- Keep documentation structured with meaningful headings and descriptive link text.
- Prefer clear language, text explanations, and copyable code examples over
  information conveyed by appearance alone.
- Document platform-specific behavior, errors, limitations, and recovery steps.
- Keep public APIs explicit and predictable, with useful Rust documentation.
- Consider accessibility-related feedback when reviewing API and documentation changes.

This project has not undergone a formal accessibility audit, and we do not claim
conformance with WCAG or another accessibility standard. Where a crate is used by
an application with a user interface, that application is responsible for evaluating
its own accessibility requirements.

## Reporting an accessibility barrier

If you encounter an accessibility barrier in the documentation, examples, crate
APIs, or project workflows, please [open a GitHub issue](https://github.com/Vider06/rust-utils/issues)
and include:

- The affected crate, page, example, or workflow.
- What you were trying to do and what happened.
- The environment involved (operating system, terminal, assistive technology, or
  relevant tool), if you are comfortable sharing it.
- Any change that would make the experience more accessible.

You do not need to provide medical or other sensitive personal information. If you
cannot use the issue tracker because of the barrier, you may contact the maintainers
through another channel listed in the repository profile.

Please do not report security vulnerabilities in public issues; follow
[SECURITY.md](SECURITY.md) instead.
