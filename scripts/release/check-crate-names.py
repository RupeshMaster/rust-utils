#!/usr/bin/env python3
"""Check all short v06 package names against the live crates.io registry."""

from __future__ import annotations

import json
import sys
import urllib.error
import urllib.request

PACKAGES = (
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
)
EXPECTED_REPOSITORY = "https://github.com/Vider06/rust-utils"


def normalize(value: str | None) -> str | None:
    return value.removesuffix(".git").rstrip("/") if value else None


def inspect(package: str) -> tuple[str, str]:
    request = urllib.request.Request(
        f"https://crates.io/api/v1/crates/{package}",
        headers={"User-Agent": "rust-utils-crate-name-preflight/1.0"},
    )
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            payload = json.load(response)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return "AVAILABLE", "not registered"
        raise RuntimeError(f"HTTP {error.code}")

    crate = payload.get("crate") or {}
    if normalize(crate.get("repository")) == normalize(EXPECTED_REPOSITORY):
        return "OWNED", "already registered with this repository metadata"
    return "COLLISION", f"registered repository is {crate.get('repository')!r}"


def main() -> int:
    collisions = []
    for package in PACKAGES:
        try:
            status, detail = inspect(package)
        except (OSError, RuntimeError, json.JSONDecodeError) as error:
            print(f"ERROR     {package}: {error}", file=sys.stderr)
            return 2
        print(f"{status:9} {package}: {detail}")
        if status == "COLLISION":
            collisions.append(package)

    if collisions:
        print("Name collisions must be resolved before publishing: " + ", ".join(collisions))
        return 1

    print("All eleven names are available or already associated with this repository.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
