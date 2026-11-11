"""Static test IDs for host_effect_join: HEJ-001 archive shape, HEJ-002 CLI, HEJ-003 rejection."""

import unittest

import host_effect_join as join


class HostEffectJoinTests(unittest.TestCase):
    def test_HEJ_001_accepts_exact_collapse_archive_and_rejects_unknown_member(self):
        index = b'{"schema":"kle.functional-deferred-tab-index.v1","input_origin":"synthetic_raw_input","input_stage":"input","applied_stage":"applied","settled_stage":"settled"}'
        files = {
            "host-effect-plan.json": b"{}", "host-effect.json": b"{}",
            "evidence/functional-stage-index.json": index,
            "evidence/functional-source-binding.json": b"{}",
            "evidence/workspace-before.json": b"{}",
            "evidence/workspace-after.json": b"{}",
            "evidence/workspace-effect.json": b"{}",
        }
        for stage in ("input", "applied", "settled"):
            files[f"evidence/{stage}.png"] = b"png"
            files[f"evidence/{stage}.forwarding.json"] = b"{}"
            files[f"evidence/{stage}.manifest.json"] = b"{}"
        join.validate_archive_shape(files)
        files["evidence/extra.json"] = b"{}"
        with self.assertRaises(ValueError):
            join.validate_archive_shape(files)

    def test_HEJ_002_builds_fixed_locked_rust_command(self):
        command = join._command("42", "macos-latest", [
            "--input", "input.json", "--source-closure", "closure.json",
            "--branches", "branches.json", "--mapping", "mapping.json",
        ])
        self.assertEqual(command[:6], ["cargo", "run", "--locked", "-p", "katana-parity-check", "--"])
        self.assertIn("validate-host-effect-binding", command)

    def test_HEJ_003_rejects_malformed_source_args(self):
        with self.assertRaises(ValueError):
            join._command("42", "macos-latest", ["--input", "x"])


if __name__ == "__main__":
    unittest.main()
