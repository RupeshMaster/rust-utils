#!/usr/bin/env python3
"""Validate the expected Cargo workspace and run its quality gates."""

from __future__ import annotations

import json
import subprocess
import sys

EXPECTED_PACKAGES = {
    "artifact-guard",
    "byte-tools",
    "cmd-runner",
    "config-tools",
    "crossclip",
    "fs-guard",
    "process-lock",
    "redact-kit",
    "retry-kit",
    "shutdown-kit",
    "system-info",
}


def run(command: list[str]) -> None:
    print("+", " ".join(command), flush=True)
    subprocess.run(command, check=True)


def inspect_workspace() -> None:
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
        raise RuntimeError("Cargo workspace inventory mismatch (" + "; ".join(details) + ")")

    members = metadata.get("workspace_members", [])
    if len(members) != len(EXPECTED_PACKAGES):
        raise RuntimeError(
            f"Expected {len(EXPECTED_PACKAGES)} workspace members, found {len(members)}"
        )

    print(
        f"Validated {len(actual)} workspace packages: "
        + ", ".join(sorted(actual)),
        flush=True,
    )


def main() -> int:
    inspect_workspace()
    run(["cargo", "fmt", "--all", "--", "--check"])
    run(["cargo", "test", "--workspace", "--all-targets"])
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
            f"Rust workspace check failed with exit code {error.returncode}",
            file=sys.stderr,
        )
        raise SystemExit(error.returncode)
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"Workspace validation failed: {error}", file=sys.stderr)
        raise SystemExit(1)
