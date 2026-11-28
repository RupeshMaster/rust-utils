"""Regression tests for the crates.io release helper scripts."""

from __future__ import annotations

import contextlib
import importlib.util
import io
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch


REPOSITORY_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_PATH = REPOSITORY_ROOT / "scripts" / "release" / "check-publication.py"
SPEC = importlib.util.spec_from_file_location("check_publication", SCRIPT_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"could not load release helper at {SCRIPT_PATH}")
check_publication = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = check_publication
SPEC.loader.exec_module(check_publication)


class PublicationOutputTests(unittest.TestCase):
    def run_main(self, output_path: Path, registry_state: tuple[bool, bool]) -> int:
        with (
            patch.dict(os.environ, {"GITHUB_OUTPUT": str(output_path)}),
            patch.object(sys, "argv", ["check-publication.py", "rsutil-bytes", "0.1.0"]),
            patch.object(
                check_publication,
                "registry_state",
                return_value=registry_state,
            ),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            return check_publication.main()

    def test_new_version_writes_a_real_github_output_line(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output_path = Path(directory) / "github-output"

            self.assertEqual(self.run_main(output_path, (False, False)), 0)

            self.assertEqual(output_path.read_text(encoding="utf-8"), "needs_publish=true\n")

    def test_existing_version_disables_publication(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            output_path = Path(directory) / "github-output"

            self.assertEqual(self.run_main(output_path, (True, True)), 0)

            self.assertEqual(output_path.read_text(encoding="utf-8"), "needs_publish=false\n")


if __name__ == "__main__":
    unittest.main()
