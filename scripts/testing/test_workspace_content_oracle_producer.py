"""Unit-only metadata, environment and source-admission tests; no Cargo calls."""

import copy
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from workspace_content_oracle_producer.build import package_id
from workspace_content_oracle_producer.environment import require_fixed_inputs
from workspace_content_oracle_producer.channel import validate_context
from workspace_content_oracle_producer.common import OUTPUT, ROOT, canonical
from workspace_content_oracle_producer.snapshots import check_files, check_freeze, source_records
from workspace_content_oracle_receipts import POLICIES, _policy
from test_workspace_content_oracle_producer_support import frame_fixture


class ProducerUnits(unittest.TestCase):
    def metadata(self, role):
        manifest, source, target, _ = _policy(ROOT, role)
        return dict(target_directory=str(ROOT / "target"), packages=[dict(
            name=POLICIES[role][1], id="unit-package-id", manifest_path=str(manifest),
            targets=[dict(name=target, kind=["bin"], src_path=str(source))])])

    def test_metadata_selects_fixed_roles_only(self):
        for role in POLICIES:
            self.assertEqual(package_id(ROOT, role, canonical(self.metadata(role))), "unit-package-id")

    def test_metadata_rejects_ambiguity_wrong_graph_target_and_manifest(self):
        original = self.metadata("reference")
        variants = []
        changed = copy.deepcopy(original)
        changed["packages"].append(copy.deepcopy(changed["packages"][0]))
        variants.append(changed)
        for key, value in (("manifest_path", "/foreign/Cargo.toml"), ("name", "kle-storybook-host"),
                           ("id", ""), ("targets", [])):
            changed = copy.deepcopy(original)
            changed["packages"][0][key] = value
            variants.append(changed)
        variants.append(dict(original, target_directory="/foreign/target"))
        for value in variants:
            with self.subTest(value=value), self.assertRaises(ValueError):
                package_id(ROOT, "reference", canonical(value))

    def test_context_rejects_wrong_frame_nonce_pid_toolchain_and_deadline(self):
        frame, context = frame_fixture(self)
        deadline = context["deadline_monotonic"]
        validate_context(context, ROOT, frame, deadline)
        for key, value in (("root", "/foreign"), ("frame", "/old/frame"),
                           ("run_nonce", "old"), ("stage_pgid", True),
                           ("toolchain", "1.0"), ("source_freeze_sha256", ""),
                           ("deadline_monotonic", deadline + 1)):
            with self.subTest(key=key), self.assertRaises(ValueError):
                validate_context(dict(context, **{key: value}), ROOT, frame, deadline)

    def test_environment_rejects_actual_fixed_input_drift(self):
        environment = dict(CARGO_BUILD_JOBS="1", CARGO_NET_OFFLINE="true",
                           CARGO_TARGET_DIR=str(ROOT / "target"), RUSTUP_TOOLCHAIN="1.99.1",
                           RUSTUP_AUTO_INSTALL="0")
        require_fixed_inputs(ROOT, environment)
        for key in environment:
            with self.subTest(key=key), self.assertRaises(ValueError):
                require_fixed_inputs(ROOT, dict(environment, **{key: "wrong"}))

    def test_prepared_files_reject_lock_start_and_source_list_drift(self):
        frame, context = frame_fixture(self)
        check_files(ROOT, frame, context)
        for key in ("root_lock_sha256", "oracle_lock_sha256", "source_snapshot_sha256"):
            with self.subTest(key=key), self.assertRaises(ValueError):
                check_files(ROOT, frame, dict(context, **{key: "a" * 64}))
        (frame / "Cargo.lock.before").write_bytes(b"unit changed saved lock")
        with self.assertRaisesRegex(ValueError, "lock"):
            check_files(ROOT, frame, context)
        frame, context = frame_fixture(self)
        (frame / "started-at.txt").unlink()
        with self.assertRaisesRegex(ValueError, "missing"):
            check_files(ROOT, frame, context)
        frame, context = frame_fixture(self)
        (frame / "source.sha256").write_bytes(b"changed\n")
        with self.assertRaisesRegex(ValueError, "freeze"):
            check_freeze(ROOT, frame, context["source_freeze_sha256"])

    def test_source_records_match_legacy_bytes_and_detect_new_files(self):
        with tempfile.TemporaryDirectory(dir=OUTPUT) as directory:
            root = Path(directory)
            (root / "a").write_bytes(b"contents")
            (root / "directory").mkdir()
            records = source_records(root, [b"a", b"directory", b"gone", b"a"], [b"gone"])
            self.assertIn(b"directory\0directory\0other\0gone\0deleted-tracked\0gone\0", records)
            self.assertEqual(records, source_records(root, [b"gone", b"directory", b"a"], [b"gone"]))
            self.assertNotEqual(records, source_records(root, [b"a"], []))


if __name__ == "__main__":
    unittest.main()
