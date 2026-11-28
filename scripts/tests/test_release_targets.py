"""Regression tests for manual and tag-driven release target selection."""

from __future__ import annotations

import importlib.util
from pathlib import Path
import unittest


SCRIPT_PATH = Path(__file__).resolve().parents[1] / "release" / "select-release-targets.py"
SPEC = importlib.util.spec_from_file_location("select_release_targets", SCRIPT_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"could not load release helper at {SCRIPT_PATH}")
select_release_targets = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(select_release_targets)

METADATA = {
    "packages": [
        {"name": package, "version": "0.1.0"}
        for package in select_release_targets.PACKAGES.values()
    ]
}


class ReleaseTargetSelectionTests(unittest.TestCase):
    def environment(self, **overrides: str) -> dict[str, str]:
        result = {
            "EVENT_NAME": "workflow_dispatch",
            "GITHUB_REF": "refs/heads/main",
            "RELEASE_MODE": "selected",
        }
        result.update(overrides)
        return result

    def test_full_selects_all_eleven_crates(self) -> None:
        targets = select_release_targets.select_targets(
            self.environment(RELEASE_MODE="full"), METADATA
        )
        self.assertEqual(len(targets), 11)
        self.assertEqual(
            {target["name"] for target in targets},
            set(select_release_targets.PACKAGES.values()),
        )
        self.assertTrue(all(target["tag"].startswith("rsutil-") for target in targets))

    def test_selected_includes_only_checked_crates(self) -> None:
        targets = select_release_targets.select_targets(
            self.environment(RELEASE_BYTES="true", RELEASE_CLIP="true"), METADATA
        )
        self.assertEqual(
            [target["name"] for target in targets],
            ["rsutil-bytes", "rsutil-clip"],
        )
        self.assertEqual(
            [target["tag"] for target in targets],
            ["rsutil-bytes-v0.1.0", "rsutil-clip-v0.1.0"],
        )

    def test_selected_requires_at_least_one_checkbox(self) -> None:
        with self.assertRaisesRegex(ValueError, "at least one"):
            select_release_targets.select_targets(self.environment(), METADATA)

    def test_manual_release_is_main_only(self) -> None:
        with self.assertRaisesRegex(ValueError, "only be started from main"):
            select_release_targets.select_targets(
                self.environment(GITHUB_REF="refs/heads/feature"), METADATA
            )

    def test_tag_event_selects_exactly_one_matching_crate(self) -> None:
        targets = select_release_targets.select_targets(
            {
                "EVENT_NAME": "push",
                "REF_NAME": "rsutil-bytes-v0.1.0",
            },
            METADATA,
        )
        self.assertEqual(
            targets,
            [{"name": "rsutil-bytes", "version": "0.1.0", "tag": "rsutil-bytes-v0.1.0"}],
        )

    def test_legacy_personal_prefix_is_rejected(self) -> None:
        with self.assertRaisesRegex(ValueError, "invalid or unknown"):
            select_release_targets.select_targets(
                {"EVENT_NAME": "push", "REF_NAME": "rsutil-bytes-v0.1.0"},
                METADATA,
            )

    def test_tag_version_must_match_manifest(self) -> None:
        with self.assertRaisesRegex(ValueError, "does not match"):
            select_release_targets.select_targets(
                {"EVENT_NAME": "push", "REF_NAME": "rsutil-bytes-v0.2.0"},
                METADATA,
            )


if __name__ == "__main__":
    unittest.main()
