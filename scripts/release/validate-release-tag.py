#!/usr/bin/env python3
"""Validate an immutable crate tag against the current release commit.

An existing tag may point to an older ancestor of main (for example, when a
release workflow or documentation change was merged after tagging). It is
reusable only when the crate's publishable source is unchanged. The sole
manifest exception is a category-only correction from an unsupported crates.io
slug to the supported "os" category before first publication.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path


TAG_PATTERN = re.compile(
    r"(?P<package>rsutil-[a-z]+)-v"
    r"(?P<version>(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*))"
)


def run_git(*args: str, check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", *args],
        check=check,
        capture_output=True,
        text=True,
        shell=False,
    )


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: validate-release-tag.py <tag> <release-commit>")

    tag, release_commit = sys.argv[1:]
    match = TAG_PATTERN.fullmatch(tag)
    if match is None:
        raise SystemExit(f"invalid crate release tag: {tag}")

    package_name = match.group("package")
    tag_version = match.group("version")
    cargo = shutil.which("cargo")
    if cargo is None:
        raise SystemExit("cargo executable was not found on PATH")

    metadata_result = subprocess.run(
        [cargo, "metadata", "--no-deps", "--format-version", "1"],
        check=True,
        capture_output=True,
        text=True,
        shell=False,
    )
    packages = [
        item
        for item in json.loads(metadata_result.stdout).get("packages", [])
        if item.get("name") == package_name
    ]
    if len(packages) != 1:
        raise SystemExit(
            f"expected exactly one workspace package named {package_name}, found {len(packages)}"
        )

    package = packages[0]
    if package.get("version") != tag_version:
        raise SystemExit(
            f"tag {tag} declares {tag_version}, but main contains "
            f"{package_name} {package.get('version')}"
        )

    repository_root = Path(run_git("rev-parse", "--show-toplevel").stdout.strip())
    manifest_path = Path(package["manifest_path"]).resolve()
    try:
        package_dir = manifest_path.parent.relative_to(repository_root)
    except ValueError as error:
        raise SystemExit("crate manifest is outside the checked-out repository") from error

    tag_commit = run_git("rev-list", "-n", "1", tag).stdout.strip()
    ancestor = run_git(
        "merge-base", "--is-ancestor", tag_commit, release_commit, check=False
    )
    if ancestor.returncode != 0:
        raise SystemExit(
            f"tag {tag} points to {tag_commit}, which is not an ancestor of "
            f"release commit {release_commit}; refusing to reuse or move it"
        )

    changed = run_git(
        "diff",
        "--name-only",
        tag_commit,
        release_commit,
        "--",
        "Cargo.toml",
        package_dir.as_posix(),
    ).stdout.strip().splitlines()

    # A category-only correction is safe before first publication: crates.io
    # rejected the original unsupported category, while package code and
    # version remain unchanged. Keep the already-created immutable tag.
    allowed_category_only_change = False
    manifest_relative = (package_dir / "Cargo.toml").as_posix()
    if changed == [manifest_relative]:
        import tomllib

        previous_manifest = run_git(
            "show", f"{tag_commit}:{manifest_relative}"
        ).stdout
        current_manifest = (repository_root / manifest_relative).read_text(encoding="utf-8")
        previous_data = tomllib.loads(previous_manifest)
        current_data = tomllib.loads(current_manifest)
        previous_categories = previous_data.get("package", {}).get("categories")
        current_categories = current_data.get("package", {}).get("categories")
        previous_data.get("package", {}).pop("categories", None)
        current_data.get("package", {}).pop("categories", None)
        allowed_category_only_change = (
            previous_data == current_data
            and previous_categories != current_categories
            and current_categories == ["os"]
        )

    if changed and not allowed_category_only_change:
        details = ", ".join(changed[:12])
        raise SystemExit(
            f"crate {package_name} changed after tag {tag}; refusing to publish "
            f"current contents under the old immutable tag. Changed paths: {details}"
        )

    print(
        f"Existing tag {tag} is valid: its commit is on the current main history "
        f"and {package_name}'s publishable source is unchanged."
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(f"Could not validate release tag: {error}", file=sys.stderr)
        raise SystemExit(1)
