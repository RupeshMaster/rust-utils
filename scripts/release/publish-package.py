#!/usr/bin/env python3
"""Publish an rsutil crate unless the exact version is already present on crates.io."""

from __future__ import annotations

import json
import os
import shutil
import subprocess  # nosec B404 - fixed Cargo publish invocation, no shell
import sys
import urllib.error
import urllib.request

EXPECTED_REPOSITORY = "https://github.com/Vider06/rust-utils"
PACKAGE_NAMES = {
    "rsutil-artifact",
    "rsutil-bytes",
    "rsutil-runner",
    "rsutil-config",
    "rsutil-clip",
    "rsutil-fs",
    "rsutil-lock",
    "rsutil-redact",
    "rsutil-retry",
    "rsutil-shutdown",
    "rsutil-system",
}


def resolve_cargo() -> str:
    """Resolve Cargo through the runner's trusted PATH."""
    executable = shutil.which("cargo")
    if executable is None:
        raise RuntimeError("cargo executable was not found on PATH")
    return os.path.abspath(executable)


def get_registry_payload(package: str) -> dict | None:
    request = urllib.request.Request(
        f"https://crates.io/api/v1/crates/{package}",
        headers={"User-Agent": "rust-utils-release/1.0"},
    )
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            return json.load(response)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise RuntimeError(f"crates.io returned HTTP {error.code}") from error


def normalize(value: str | None) -> str | None:
    return value.removesuffix(".git").rstrip("/") if value else None


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: publish-package.py <package> <version>")

    package, version = sys.argv[1:]
    if package not in PACKAGE_NAMES:
        raise RuntimeError(f"refusing to publish unknown workspace package: {package}")

    payload = get_registry_payload(package)
    if payload is not None:
        crate = payload.get("crate") or {}
        if normalize(crate.get("repository")) != normalize(EXPECTED_REPOSITORY):
            raise RuntimeError(
                f"refusing to publish {package}: crates.io repository metadata does not match "
                f"{EXPECTED_REPOSITORY}"
            )

        if any(item.get("num") == version for item in payload.get("versions", [])):
            print(f"{package} {version} is already published; skipping duplicate publication.")
            return 0

    print(f"Publishing {package} {version}...")
    subprocess.run(  # noqa: S603  # nosec B603
        [resolve_cargo(), "publish", "--package", package],
        check=True,
        shell=False,
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"Crate publication failed: {error}", file=sys.stderr)
        raise SystemExit(1)
