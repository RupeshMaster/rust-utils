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
        }
        result.update(overrides)
        return result

    def test_manual_dispatch_selects_all_eleven_crates_without_inputs(self) -> None:
        targets = select_release_targets.select_targets(self.environment(), METADATA)
        self.assertEqual(len(targets), 11)
        self.assertEqual(
            {target["name"] for target in targets},
            set(select_release_targets.PACKAGES.values()),
        )
        self.assertTrue(all(target["tag"].startswith("rsutil-") for target in targets))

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
                {"EVENT_NAME": "push", "REF_NAME": "v06-bytes-v0.1.0"},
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
