#!/usr/bin/env python3
"""Publish a crate unless the exact version is already present on crates.io."""

from __future__ import annotations

import json
import subprocess
import sys
import urllib.error
import urllib.request

EXPECTED_REPOSITORY = "https://github.com/Vider06/rust-utils"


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
    subprocess.run(["cargo", "publish", "--package", package], check=True)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"Crate publication failed: {error}", file=sys.stderr)
        raise SystemExit(1)
