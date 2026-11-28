#!/usr/bin/env python3
"""Validate and test every published Cargo package independently."""

from __future__ import annotations

import json
import subprocess
import sys

EXPECTED_PACKAGES = {
    "v06-artifact",
    "v06-bytes",
    "v06-runner",
    "v06-config",
    "v06-clip",
    "v06-fs",
    "v06-lock",
    "v06-redact",
    "v06-retry",
    "v06-shutdown",
    "v06-system",
}


def run(command: list[str]) -> None:
    print("+", " ".join(command), flush=True)
    subprocess.run(command, check=True)


def inspect_workspace() -> list[str]:
    result = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        check=True,
        capture_output=True,
        text=True,
    )
    metadata = json.loads(result.stdout)
    actual = {
        package["name"]
        for package in metadata.get("packages", [])
        if package.get("source") is None
    }

    missing = EXPECTED_PACKAGES - actual
    unexpected = actual - EXPECTED_PACKAGES
    if missing or unexpected:
        details = []
        if missing:
            details.append("missing: " + ", ".join(sorted(missing)))
        if unexpected:
            details.append("unexpected: " + ", ".join(sorted(unexpected)))
        raise RuntimeError(
            "Cargo workspace inventory mismatch (" + "; ".join(details) + ")"
        )

    members = metadata.get("workspace_members", [])
    if len(members) != len(EXPECTED_PACKAGES):
        raise RuntimeError(
            f"Expected {len(EXPECTED_PACKAGES)} workspace members, found {len(members)}"
        )

    packages = sorted(actual)
    print(
        f"Validated {len(packages)} independent packages: "
        + ", ".join(packages),
        flush=True,
    )
    return packages


def main() -> int:
    packages = inspect_workspace()
    run(["cargo", "fmt", "--all", "--", "--check"])

    for package in packages:
        print(f"\n=== Tests: {package} ===", flush=True)
        run(
            [
                "cargo",
                "test",
                "--package",
                package,
                "--all-targets",
                "--all-features",
            ]
        )

    for package in packages:
        print(f"\n=== Package verification: {package} ===", flush=True)
        run(["cargo", "package", "--dry-run", "--package", package])

    run(
        [
            "cargo",
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ]
    )
    run(["cargo", "doc", "--workspace", "--no-deps", "--all-features"])
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except subprocess.CalledProcessError as error:
        print(
            f"Workspace quality gate failed with exit code {error.returncode}",
            file=sys.stderr,
        )
        raise SystemExit(error.returncode)
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"Workspace validation failed: {error}", file=sys.stderr)
        raise SystemExit(1)
