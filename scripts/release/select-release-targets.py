#!/usr/bin/env python3
"""Build a validated matrix of independently versioned crate release targets."""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess  # nosec B404 - fixed Cargo metadata invocation, no shell
import sys

PACKAGES = {
    "artifact": "rsutil-artifact",
    "bytes": "rsutil-bytes",
    "runner": "rsutil-runner",
    "config": "rsutil-config",
    "clip": "rsutil-clip",
    "fs": "rsutil-fs",
    "lock": "rsutil-lock",
    "redact": "rsutil-redact",
    "retry": "rsutil-retry",
    "shutdown": "rsutil-shutdown",
    "system": "rsutil-system",
}
TAG_PATTERN = re.compile(
    r"rsutil-(?P<crate>artifact|bytes|runner|config|clip|fs|lock|redact|retry|shutdown|system)-v"
    r"(?P<version>(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*))"
)


def cargo_metadata() -> dict:
    cargo = shutil.which("cargo")
    if cargo is None:
        raise RuntimeError("cargo executable was not found on PATH")
    result = subprocess.run(
        [os.path.abspath(cargo), "metadata", "--no-deps", "--format-version", "1"],
        check=True,
        capture_output=True,
        text=True,
        shell=False,
    )
    return json.loads(result.stdout)


def select_targets(environment: dict[str, str], metadata: dict) -> list[dict[str, str]]:
    packages = {
        package["name"]: package["version"]
        for package in metadata.get("packages", [])
        if package.get("name") in PACKAGES.values()
    }
    if set(packages) != set(PACKAGES.values()):
        missing = sorted(set(PACKAGES.values()) - set(packages))
        raise ValueError(f"workspace metadata is missing expected crates: {', '.join(missing)}")

    if environment.get("EVENT_NAME") == "push":
        tag = environment.get("REF_NAME", "")
        match = TAG_PATTERN.fullmatch(tag)
        if match is None:
            raise ValueError(f"invalid or unknown release tag: {tag}")
        crate = match.group("crate")
        name = PACKAGES[crate]
        version = match.group("version")
        if packages[name] != version:
            raise ValueError(
                f"tag version {version} does not match {name} Cargo.toml version {packages[name]}"
            )
        return [{"name": name, "version": version, "tag": tag}]

    if environment.get("EVENT_NAME") != "workflow_dispatch":
        raise ValueError("unsupported release event")
    if environment.get("GITHUB_REF") != "refs/heads/main":
        raise ValueError("manual crate releases may only be started from main")

    mode = environment.get("RELEASE_MODE", "selected")
    if mode not in {"full", "selected"}:
        raise ValueError("release mode must be 'full' or 'selected'")
    if mode == "full":
        selected = list(PACKAGES.values())
    else:
        selected = [
            name
            for key, name in PACKAGES.items()
            if environment.get(f"RELEASE_{key.upper()}", "").lower() == "true"
        ]
        if not selected:
            raise ValueError("selected mode requires at least one crate checkbox")

    return [
        {
            "name": name,
            "version": packages[name],
            "tag": f"rsutil-{key}-v{packages[name]}",
        }
        for key, name in PACKAGES.items()
        if name in selected
    ]


def main() -> int:
    targets = select_targets(dict(os.environ), cargo_metadata())
    output = os.environ.get("GITHUB_OUTPUT")
    if not output:
        raise RuntimeError("GITHUB_OUTPUT is required")
    with open(output, "a", encoding="utf-8") as handle:
        handle.write("matrix=" + json.dumps({"include": targets}, separators=(",", ":")) + "\n")
    for target in targets:
        print(f"Selected release target: {target['name']} {target['version']} ({target['tag']})")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"Could not select release targets: {error}", file=sys.stderr)
        raise SystemExit(1)
