"""Pinned attempt binding units; never generate metadata or reuse an old frame."""

from pathlib import Path
import tempfile
import unittest

from . import generation as G


class AttemptBindingTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.frame = self.root / G.FRESH_CONTROLLER_RELATIVE / "frame"
        self.binding = {key: "a" * 64 for key in G.CONTEXT_BINDING}
        self.binding.update(cwd=str(self.root), locked=True, toolchain=G.TOOLCHAIN)
        self.binding = G.context_binding(self.binding, self.frame)

    def context(self):
        return {"environment": {}, "cargo_config_files": {},
                "operational": G.operational_environment(self.root, self.frame), "binding": dict(self.binding)}

    def test_exact_attempt_frame_and_operational_values(self):
        context = self.context()
        G.require_context(context, self.binding)
        self.assertEqual(set(context["operational"]), G.OPERATIONAL_KEYS)
        self.assertEqual(len(G.OPERATIONAL_KEYS), 13)
        self.assertEqual(context["operational"]["KLE_GATE_OUTPUT"], str(self.frame.parent))
        self.assertEqual(context["operational"]["KLE_METADATA_OUTPUT"], str(self.frame.parent))
        self.assertEqual(context["operational"]["RUNNER_TEMP"], str(self.frame.parent / "reference-cache"))

    def test_old_frame_is_not_reusable(self):
        old = self.root / "tmp/acceptance/sdk-dual-graph-fresh-controller-20261023/frame"
        with self.assertRaisesRegex(ValueError, "single pinned"):
            G.operational_environment(self.root, old)

    def test_other_attempt_is_not_arbitrarily_selected(self):
        with self.assertRaisesRegex(ValueError, "single pinned"):
            G.operational_environment(self.root, self.root / "tmp/acceptance/other/frame")

    def test_nested_frame_is_not_accepted(self):
        with self.assertRaisesRegex(ValueError, "single pinned"):
            G.operational_environment(self.root, self.frame / "nested")

    def test_relative_frame_is_not_accepted(self):
        with self.assertRaisesRegex(ValueError, "canonical absolute"):
            G.operational_environment(self.root, "frame")

    def test_noncanonical_frame_is_not_normalized_into_acceptance(self):
        with self.assertRaisesRegex(ValueError, "canonical absolute"):
            G.operational_environment(self.root, str(self.frame.parent / "alias/../frame"))

    def test_symlink_frame_is_rejected(self):
        self.frame.parent.mkdir(parents=True)
        destination = self.root / "outside"
        destination.mkdir()
        self.frame.symlink_to(destination, target_is_directory=True)
        with self.assertRaises(ValueError):
            G.operational_environment(self.root, self.frame)

    def test_both_rebased_paths_disagree_with_external_binding(self):
        context = self.context()
        other = self.root / "other"
        frame = other / G.FRESH_CONTROLLER_RELATIVE / "frame"
        context["binding"].update(cwd=str(other), frame=str(frame))
        context["operational"] = G.operational_environment(other, frame)
        with self.assertRaisesRegex(ValueError, "binding disagreement"):
            G.require_context(context, self.binding)

    def test_missing_frame_argument_has_no_legacy_fallback(self):
        with self.assertRaises(TypeError):
            G.operational_environment(self.root)
