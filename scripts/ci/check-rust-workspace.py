#!/usr/bin/env python3
"""Validate and test every published Cargo package independently."""

from __future__ import annotations

import json
import os
import shutil
import subprocess  # nosec B404 - this CI helper invokes fixed Cargo subcommands without a shell
import sys
from pathlib import Path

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

ALLOWED_CARGO_COMMANDS = {"metadata", "fmt", "test", "package", "clippy", "doc"}


def resolve_cargo() -> str:
    """Resolve Cargo through the runner's trusted PATH, preserving rustup proxy names."""
    executable = shutil.which("cargo")
    if executable is None:
        raise RuntimeError("cargo executable was not found on PATH")
    # abspath makes the executable path explicit but intentionally does not resolve
    # symlinks: rustup dispatches its proxy by the name 'cargo'.
    return os.path.abspath(executable)


def run_cargo(
    cargo_executable: str,
    arguments: list[str],
    *,
    capture_output: bool = False,
) -> subprocess.CompletedProcess[str]:
    """Run a fixed Cargo command; package names are checked against the workspace allow-list."""
    if not arguments or arguments[0] not in ALLOWED_CARGO_COMMANDS:
        raise RuntimeError("refusing an unsupported Cargo subcommand")

    command = [cargo_executable, *arguments]
    print("+", " ".join(["cargo", *arguments]), flush=True)
    # This subprocess call is intentional: arguments are built in this script,
    # package IDs come only from EXPECTED_PACKAGES, and shell parsing is disabled.
    return subprocess.run(  # noqa: S603  # nosec B603
        command,
        check=True,
        capture_output=capture_output,
        text=True,
        shell=False,
    )


def inspect_workspace(cargo_executable: str) -> list[str]:
    result = run_cargo(
        cargo_executable,
        ["metadata", "--no-deps", "--format-version", "1"],
        capture_output=True,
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
    cargo_executable = resolve_cargo()
    packages = inspect_workspace(cargo_executable)
    run_cargo(cargo_executable, ["fmt", "--all", "--", "--check"])

    for package in packages:
        # inspect_workspace() requires exact equality with EXPECTED_PACKAGES.
        if package not in EXPECTED_PACKAGES:
            raise RuntimeError(f"refusing unrecognized Cargo package: {package}")
        print(f"\n=== Tests: {package} ===", flush=True)
        run_cargo(
            cargo_executable,
            ["test", "--package", package, "--all-targets", "--all-features"],
        )

    for package in packages:
        print(f"\n=== Package verification: {package} ===", flush=True)
        run_cargo(cargo_executable, ["package", "--package", package])

    run_cargo(
        cargo_executable,
        [
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
    )
    run_cargo(cargo_executable, ["doc", "--workspace", "--no-deps", "--all-features"])
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except subprocess.CalledProcessError as error:
        print(
            f"Workspace quality gate failed with exit code {error.returncode}",
            file=sys.stderr,
        )
        raise SystemExit(error.returncode) from error
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"Workspace validation failed: {error}", file=sys.stderr)
        raise SystemExit(1) from error
