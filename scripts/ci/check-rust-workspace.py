#!/usr/bin/env python3
"""Run Rust quality gates when the workspace contains packages."""

from __future__ import annotations

import json
import subprocess
import sys


def run(command: list[str]) -> None:
    print("+", " ".join(command), flush=True)
    subprocess.run(command, check=True)


def main() -> int:
    metadata = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        check=True,
        capture_output=True,
        text=True,
    )
    workspace = json.loads(metadata.stdout)
    packages = workspace.get("packages", [])

    if not packages:
        print("The Cargo workspace is valid and currently contains no crates.")
        print("Rust package checks will run automatically when the first crate is added.")
        return 0

    run(["cargo", "fmt", "--all", "--", "--check"])
    run(["cargo", "test", "--workspace", "--all-targets"])
    run(["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"])
    run(["cargo", "doc", "--workspace", "--no-deps", "--all-features"])
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except subprocess.CalledProcessError as error:
        print(f"Rust workspace check failed with exit code {error.returncode}", file=sys.stderr)
        raise SystemExit(error.returncode)
