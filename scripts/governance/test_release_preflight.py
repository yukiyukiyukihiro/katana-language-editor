"""Release and ordinary pull requests must each run the full local gate once."""

import subprocess
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github/workflows/release-preflight.yml"
ORDINARY = "github.event_name == 'pull_request' && !startsWith(github.head_ref, 'release/v')"
RELEASE = "github.event_name == 'workflow_dispatch' || startsWith(github.head_ref, 'release/v')"


def commands(recipe):
    return subprocess.run(
        ["just", "--dry-run", "VERSION=v0.1.0", recipe],
        cwd=ROOT, text=True, capture_output=True, check=True, timeout=30,
    ).stderr.splitlines()


def check_routes(workflow):
    routes = []
    for step in workflow.split("      - name: ")[1:]:
        lines = [line.strip() for line in step.splitlines() if line.startswith("        ")]
        for line in lines:
            if not line.startswith("run: ") or " just " not in line:
                continue
            conditions = [item.removeprefix("if: ") for item in lines if item.startswith("if: ")]
            routes.append((conditions, line.split()[-1]))
    expected = [([ORDINARY], "pre-push-check"), ([RELEASE], "release-preflight-check")]
    if routes != expected:
        raise AssertionError(f"unexpected preflight routes: {routes}")


class ReleasePreflightTests(unittest.TestCase):
    def test_quality_and_release_steps_are_exclusive(self):
        source = WORKFLOW.read_text(encoding="utf-8")
        check_routes(source)
        for mutation in ("", f"        if: {RELEASE}\n"):
            with self.assertRaises(AssertionError):
                check_routes(source.replace(f"        if: {ORDINARY}\n", mutation))

    def test_preflight_runs_the_complete_push_gate_once_before_coverage(self):
        quality = commands("pre-push-check")
        release = commands("release-preflight-check")
        self.assertTrue(quality)
        start = release.index(quality[0])
        self.assertEqual(release[start:start + len(quality)], quality)
        self.assertEqual(release.count(quality[0]), 1)
        coverage = [i for i, line in enumerate(release) if "d2_native_acceptance.py coverage " in line]
        self.assertEqual(len(coverage), 1)
        self.assertLess(start + len(quality) - 1, coverage[0])
