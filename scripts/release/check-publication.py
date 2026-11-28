#!/usr/bin/env python3
"""Check whether one exact crate version needs publication."""

from __future__ import annotations

import json
import os
import sys
import urllib.error
import urllib.request

EXPECTED_REPOSITORY = "https://github.com/Vider06/rust-utils"


def normalized_repository(value: str | None) -> str | None:
    if not value is not None:
        return None
    return value.removesuffix(".git").rstrip("/")


def registry_state(package: str, version: str) -> tuple[bool, bool]:
    request = urllib.request.Request(
        f"https://crates.io/api/v1/crates/{package}",
        headers={"User-Agent": "rust-utils-release-check/1.0"},
    )
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            payload = json.load(response)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return False, False
        raise RuntimeError(f"crates.io returned HTTP {error.code}") from error

    crate = payload.get("crate") or {}
    repository = normalized_repository(crate.get("repository"))
    expected = normalized_repository(EXPECTED_REPOSITORY)
    if repository != expected:
        raise RuntimeError(
            f"{package} is already registered to a different or unverifiable repository: "
            f"{crate.get('repository')!r}"
        )

    versions = payload.get("versions") or []
    return True, any(item.get("num") == version for item in versions)


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: check-publication.py <package> <version>")

    package, version = sys.argv[1:]
    registered, version_exists = registry_state(package, version)
    needs_publish = not version_exists
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as handle:
            handle.write(f"needs_publish={'true' if needs_publish else 'false'}\n")

    if version_exists:
        print(f"{package} {version} already exists on crates.io; publication will be skipped.")
    elif registered:
        print(f"{package} exists under the expected repository; version {version} needs publication.")
    else:
        print(f"{package} is not registered; first publication is required.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, json.JSONDecodeError) as error:
        print(f"Registry preflight failed: {error}", file=sys.stderr)
        raise SystemExit(1)
