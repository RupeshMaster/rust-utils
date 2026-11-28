#!/usr/bin/env python3
"""Resolve and validate a rsutil crate release tag against Cargo metadata."""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess  # nosec B404 - fixed Cargo metadata invocation, no shell
import sys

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

TAG_PATTERN = re.compile(
    r"(?P<package>rsutil-[a-z]+)-v"
    r"(?P<version>(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*))"
)


def resolve_cargo() -> str:
    """Resolve Cargo through the runner's trusted PATH."""
    executable = shutil.which("cargo")
    if executable is None:
        raise RuntimeError("cargo executable was not found on PATH")
    return os.path.abspath(executable)


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: resolve-package.py <tag>")

    tag = sys.argv[1]
    match = TAG_PATTERN.fullmatch(tag)
    if match is None:
        raise SystemExit(
            "invalid release tag; expected rsutil-<crate>-v<major>.<minor>.<patch>"
        )

    package_name = match.group("package")
    version = match.group("version")
    if package_name not in PACKAGE_NAMES:
        raise SystemExit(f"unknown crate in release tag: {package_name}")

    metadata_result = subprocess.run(  # noqa: S603  # nosec B603
        [resolve_cargo(), "metadata", "--no-deps", "--format-version", "1"],
        check=True,
        capture_output=True,
        text=True,
        shell=False,
    )
    metadata = json.loads(metadata_result.stdout)
    matches = [
        package
        for package in metadata.get("packages", [])
        if package.get("name") == package_name
    ]
    if len(matches) != 1:
        raise SystemExit(
            f"expected exactly one workspace package named {package_name}, found {len(matches)}"
        )

    actual_version = matches[0].get("version")
    if actual_version != version:
        raise SystemExit(
            f"tag version {version} does not match {package_name} Cargo.toml version {actual_version}"
        )

    output_path = os.environ.get("GITHUB_OUTPUT")
    if output_path:
        with open(output_path, "a", encoding="utf-8") as output:
            output.write(f"name={package_name}\n")
            output.write(f"version={version}\n")

    print(f"Release target validated: {package_name} {version}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"Could not resolve release package: {error}", file=sys.stderr)
        raise SystemExit(1)
