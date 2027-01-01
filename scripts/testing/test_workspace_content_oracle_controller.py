"""Hash-pinned generation and syntax/source-bound tests; no controller execution."""

import ast
import unittest
import shlex
import sys
from pathlib import Path
from unittest.mock import patch

from workspace_content_oracle_controller.baseline import HASHES, patch_exact, pinned_templates
from workspace_content_oracle_controller.generate import render, source_paths, verify_generation
from workspace_content_oracle_controller.segments import RUN_PARTS
from workspace_content_oracle_producer.common import OUTPUT, ROOT, file_sha
from test_workspace_content_oracle_producer_support import frame_fixture


class ControllerUnits(unittest.TestCase):
    def test_templates_have_exact_known_baseline_and_match_counts(self):
        templates = pinned_templates()
        self.assertEqual(set(templates), set(HASHES))
        import hashlib
        for name, digest in HASHES.items():
            self.assertEqual(hashlib.sha256(templates[name].encode()).hexdigest(), digest)
        for text in ("absent", "anchor anchor"):
            with self.assertRaisesRegex(ValueError, "count"):
                patch_exact(text, "anchor", "replacement")

    def test_generated_sources_preserve_outer_checks(self):
        frame, _ = frame_fixture(self)
        verify_generation(frame)
        for path in frame.glob("*.sh"):
            self.assertLessEqual(len(path.read_text().splitlines()), 200)
        run = "".join((frame / name).read_text() for name in RUN_PARTS)
        for fragment in ('12582912', 'initial_target + 6291456', 'deadline --seconds 600',
                         'yield-to-KRR-rust-build', 'snapshot after', 'assert_snapshot after',
                         'remaining-stage-group.txt', 'postflight-exit.txt', 'nice -n 19',
                         '7<"$out/controller.channel" 8>&-', 'producer-stop-request.json'):
            self.assertIn(fragment, run)
        self.assertEqual(run.count('    sleep 1'), 1)
        self.assertLess(run.index('json_sample monitor'), run.index(' issue --frame'))
        self.assertNotIn(' finalize --frame', run)
        self.assertIn('supervise --frame', (frame / "launch.sh").read_text())
        self.assertIn('verify --frame', (frame / "prepare.sh").read_text())
        self.assertIn('producer-source-paths.nul', (frame / "prepare.sh").read_text())
        self.assertIn('-f "$out/controller-channel.ready.json"', run)
        self.assertIn('admission_pid=$!', run)

    def test_generation_rejects_modified_script(self):
        frame, _ = frame_fixture(self)
        (frame / "stages.sh").write_text("#!/bin/sh\nexit 0\n")
        with self.assertRaisesRegex(ValueError, "generated controller"):
            verify_generation(frame)

    def test_source_bound_modules_are_small_and_do_not_route_cargo_to_leaf(self):
        sources = [path for path in source_paths() if path.parent.name in (
            "workspace_content_oracle_controller", "workspace_content_oracle_producer")]
        for path in sources:
            text = path.read_text()
            with self.subTest(path=path):
                self.assertLessEqual(len(text.splitlines()), 200)
                tree = ast.parse(text)
                self.assertFalse(any(isinstance(node, ast.Name) and node.id == "run_leaf"
                                     for node in ast.walk(tree)))
        with self.assertRaisesRegex(ValueError, "anchor count"):
            render(dict(pinned_templates(), **{"run.sh": "changed"}), OUTPUT / "frame-unit")

    def test_all_owned_source_files_obey_200_line_limit(self):
        directory = ROOT / "scripts/testing"
        paths = [path for path in source_paths() if "producer" in str(path) or "controller" in str(path)]
        paths += list(directory.glob("test_workspace_content_oracle_producer*.py"))
        paths += list(directory.glob("test_workspace_content_oracle_controller*.py"))
        for path in paths:
            with self.subTest(path=path):
                self.assertLessEqual(len(path.read_text().splitlines()), 200)

    def test_render_rebinds_current_checkout_and_interpreter_with_explicit_anchors(self):
        import importlib
        module = importlib.import_module("workspace_content_oracle_controller.generate")
        relocated = OUTPUT / "relocated repo $literal"
        interpreter = str(relocated / "python path/bin/python3")
        with patch.object(module, "ROOT", relocated), patch.object(module.sys, "executable", interpreter):
            rendered = module.render(pinned_templates(), relocated / "tmp/frame-unit")
        combined = "".join(rendered.values())
        self.assertNotIn('/Users/hiroyuki_furuno/.pyenv/versions/3.14.3', combined)
        self.assertIn('root=' + shlex.quote(str(relocated)), combined)
        self.assertIn('exec ' + shlex.quote(interpreter) + ' -I -S -B', rendered["phase.sh"])
        self.assertIn('probe_bin=' + shlex.quote(str(Path(interpreter).parent)), rendered["launch.sh"])


if __name__ == "__main__":
    unittest.main()
