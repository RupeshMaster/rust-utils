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
    if not value:
        return None
    return value.removesuffix(".git").rstrip("/")


def registry_state(package: str) -> tuple[bool, bool]:
    url = f"https://crates.io/api/v1/crates/{package}"
    request = urllib.request.Request(
        url,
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
    return True, any(version.get("num") == version_arg for version in versions)


def main() -> int:
    global version_arg
    if len(sys.argv) != 3:
        raise SystemExit("usage: check-publication.py <package> <version>")

    package, version_arg = sys.argv[1:]
    registered, version_exists = registry_state(package)
    needs_publish = not version_exists
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as handle:
            handle.write(f"needs_publish={'true' if needs_publish else 'false'}\n")

    if version_exists:
        print(f"{package} {version_arg} already exists on crates.io; publication will be skipped.")
    elif registered:
        print(f"{package} exists under the expected repository; version {version_arg} needs publication.")
    else:
        print(f"{package} is not registered; first publication is required.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, json.JSONDecodeError) as error:
        print(f"Registry preflight failed: {error}", file=sys.stderr)
        raise SystemExit(1)
