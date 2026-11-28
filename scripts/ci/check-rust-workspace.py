#!/usr/bin/env python3
"""Run independently selectable quality gates for every workspace package."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess  # nosec B404 - fixed Cargo subcommands, no shell
import sys

EXPECTED_PACKAGES = {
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

ALLOWED_CARGO_COMMANDS = {
    "metadata",
    "fmt",
    "check",
    "test",
    "package",
    "clippy",
    "doc",
}


def resolve_cargo() -> str:
    """Resolve Cargo through the runner's trusted PATH, preserving rustup proxy names."""
    executable = shutil.which("cargo")
    if executable is None:
        raise RuntimeError("cargo executable was not found on PATH")
    return os.path.abspath(executable)


def run_cargo(
    cargo_executable: str,
    arguments: list[str],
    *,
    capture_output: bool = False,
) -> subprocess.CompletedProcess[str]:
    """Run a fixed Cargo command; package names come only from the workspace allow-list."""
    if not arguments or arguments[0] not in ALLOWED_CARGO_COMMANDS:
        raise RuntimeError("refusing an unsupported Cargo subcommand")

    command = [cargo_executable, *arguments]
    print("+", " ".join(["cargo", *arguments]), flush=True)
    # Arguments are constructed here, package IDs are allow-listed, and shell parsing is disabled.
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


def run_gate(gate: str, cargo: str, packages: list[str]) -> None:
    if gate == "fmt":
        run_cargo(cargo, ["fmt", "--all", "--", "--check"])
    elif gate == "check":
        run_cargo(
            cargo,
            ["check", "--workspace", "--all-targets", "--all-features", "--keep-going"],
        )
    elif gate == "clippy":
        run_cargo(
            cargo,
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
    elif gate == "test":
        run_cargo(
            cargo,
            ["test", "--workspace", "--all-targets", "--all-features"],
        )
    elif gate == "package":
        for package in packages:
            print(f"\n=== Package verification: {package} ===", flush=True)
            run_cargo(cargo, ["package", "--package", package])
    elif gate == "docs":
        run_cargo(
            cargo,
            ["doc", "--workspace", "--no-deps", "--all-features"],
        )
    elif gate == "all":
        for selected in ("fmt", "check", "clippy", "test", "package", "docs"):
            run_gate(selected, cargo, packages)
    else:
        raise RuntimeError(f"unsupported quality gate: {gate}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "gate",
        choices=("fmt", "check", "clippy", "test", "package", "docs", "all"),
        nargs="?",
        default="all",
        help="quality gate to execute (default: all)",
    )
    args = parser.parse_args()

    cargo = resolve_cargo()
    packages = inspect_workspace(cargo)
    run_gate(args.gate, cargo, packages)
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
