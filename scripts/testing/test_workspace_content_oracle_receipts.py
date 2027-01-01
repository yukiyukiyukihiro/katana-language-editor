"""Unit fixtures for receipt admission; these are not compiled-oracle executions."""

import copy
import json
import tempfile
import unittest
from pathlib import Path

from workspace_content_oracle_receipts import (
    POLICIES, _policy, from_cargo_output, validate_pair,
)


class BuildReceiptTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name).resolve()
        self.context = dict(run_nonce="run-1", toolchain="1.99.1",
                            target_triple="aarch64-apple-darwin",
                            source_snapshot_sha256="a" * 64,
                            root_lock_sha256="b" * 64,
                            oracle_lock_sha256="c" * 64)
        self.receipts, self.ids, self.outputs, self.invocations = {}, {}, {}, {}
        self.exit_codes = dict.fromkeys(POLICIES, 0)
        self.source_after = dict.fromkeys(POLICIES, self.context["source_snapshot_sha256"])
        for role in POLICIES:
            self._record(role)

    def _record(self, role):
        manifest, source, target, args = _policy(self.root, role)
        executable = self.root / "target" / "debug" / target
        executable.parent.mkdir(parents=True, exist_ok=True)
        executable.write_bytes(role.encode())
        self.ids[role] = f"path+file://{manifest.parent}#{POLICIES[role][1]}@0.1.0"
        self.invocations[role] = dict(cargo_args=args, cargo_build_jobs=1,
                                      nice=19, toolchain=self.context["toolchain"])
        message = dict(reason="compiler-artifact", package_id=self.ids[role],
                       manifest_path=str(manifest),
                       target=dict(name=target, kind=["bin"], src_path=str(source)),
                       profile=dict(test=False), executable=str(executable))
        self.outputs[role] = (json.dumps(message) + "\n" + json.dumps(
            dict(reason="build-finished", success=True)) + "\n").encode()
        self.receipts[role] = self._from_output(role, self.outputs[role])

    def _from_output(self, role, output, exit_code=0):
        return from_cargo_output(
            self.root, role, self.context, self.ids[role], output, exit_code,
            self.context["source_snapshot_sha256"], self.invocations[role])

    def _validate(self, receipts=None, context=None):
        return validate_pair(self.root, self.receipts if receipts is None else receipts,
                             self.context if context is None else context,
                             self.ids, self.outputs, self.invocations,
                             self.exit_codes, self.source_after)

    def test_reconstructs_both_roles_from_independent_cargo_output(self):
        paths = self._validate()
        self.assertEqual(set(paths), {"reference", "consumer"})
        self.assertNotEqual(paths["reference"], paths["consumer"])

    def test_rejects_old_run_source_lock_and_toolchain_receipts(self):
        for key, value in (("run_nonce", "run-2"), ("source_snapshot_sha256", "d" * 64),
                           ("root_lock_sha256", "e" * 64),
                           ("oracle_lock_sha256", "f" * 64), ("toolchain", "1.95.0")):
            context = dict(self.context, **{key: value})
            with self.subTest(key=key), self.assertRaises(ValueError):
                self._validate(context=context)

    def test_rejects_swapped_roles_or_same_executable_bytes(self):
        swapped = {"reference": self.receipts["consumer"],
                   "consumer": self.receipts["reference"]}
        with self.assertRaises(ValueError):
            self._validate(receipts=swapped)
        consumer = Path(self.receipts["consumer"]["artifact_path"])
        consumer.write_bytes(b"reference")
        self.receipts["consumer"] = self._from_output("consumer", self.outputs["consumer"])
        with self.assertRaises(ValueError):
            self._validate()

    def test_rejects_binary_changes_even_when_receipt_fields_are_unchanged(self):
        Path(self.receipts["reference"]["artifact_path"]).write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self._validate()

    def test_rejects_changed_receipt_fields_and_boolean_resource_values(self):
        for key, value in (("role", "consumer"), ("bin", "wrong"),
                           ("artifact_sha256", "0" * 64),
                           ("compiler_output_sha256", "1" * 64),
                           ("cargo_build_jobs", True), ("nice", 0),
                           ("build_exit_code", False), ("build_args", [])):
            receipts = copy.deepcopy(self.receipts)
            receipts["reference"][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self._validate(receipts=receipts)

    def test_rejects_missing_or_multiple_matching_artifacts_and_nonzero_build(self):
        output = self.outputs["reference"]
        artifact, finished = output.splitlines()
        for malformed in (finished, artifact, artifact + b"\n" + artifact + b"\n" + finished,
                          output + b"{}\n", output.replace(b'"success": true', b'"success": 1')):
            with self.subTest(output=malformed), self.assertRaises(ValueError):
                self._from_output("reference", malformed)
        for code in (1, -15, False):
            with self.subTest(code=code), self.assertRaises(ValueError):
                self._from_output("reference", output, exit_code=code)

    def test_rejects_wrong_manifest_source_target_or_artifact_location(self):
        artifact, finished = self.outputs["reference"].splitlines()
        original = json.loads(artifact)
        for key, value in (("manifest_path", "/foreign/Cargo.toml"),
                           ("executable", str(self.root / "foreign")),
                           ("profile", {"test": True}),
                           ("target", dict(original["target"], src_path="/foreign/bin.rs"))):
            message = dict(original, **{key: value})
            raw = json.dumps(message).encode() + b"\n" + finished
            with self.subTest(key=key), self.assertRaises(ValueError):
                self._from_output("reference", raw)

    def test_rejects_observed_invocation_drift_and_source_changes(self):
        self.invocations["reference"]["cargo_build_jobs"] = 2
        with self.assertRaises(ValueError):
            self._validate()
        self.invocations["reference"]["cargo_build_jobs"] = 1
        with self.assertRaises(ValueError):
            from_cargo_output(self.root, "reference", self.context, self.ids["reference"],
                              self.outputs["reference"], 0, "d" * 64,
                              self.invocations["reference"])

    def test_rejects_independent_failed_exit_despite_successful_cargo_json(self):
        self.exit_codes["reference"] = 17
        self.assertEqual(self.receipts["reference"]["build_exit_code"], 0)
        with self.assertRaises(ValueError):
            self._validate()

    def test_rejects_independent_post_build_source_drift_despite_receipt_claim(self):
        self.source_after["consumer"] = "d" * 64
        self.assertEqual(self.receipts["consumer"]["source_after_sha256"], "a" * 64)
        with self.assertRaises(ValueError):
            self._validate()


if __name__ == "__main__":
    unittest.main()
