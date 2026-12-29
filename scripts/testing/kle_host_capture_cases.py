"""Production of local tab-group captures and their archive checks."""
import json
import os

import tempfile
from pathlib import Path
from unittest.mock import patch

import host_effect_github
import kle_host_workflow_inputs as inputs
import kle_host_workflow_postrun as postrun
import kle_host_workflow_producer as producer


class CaptureCases:
    def check_selector(self):
        candidate = "sha256:" + "a" * 64
        identity = dict(expected_leaf_id="source-candidate:" + candidate,
                        expected_source_candidate_fingerprint=candidate)
        raw = json.dumps(identity).encode()
        args = ["--input", "leaf-manifest.json"]
        with patch.object(inputs, "closure", return_value=raw) as closure:
            self.assertEqual(inputs.select(args, "macos-latest", 42, case=inputs.UNGROUP_CASE), identity)
            closure.assert_called_once_with("select-host-effect-stage", *args, "--profile-id",
                                            "macos-latest", "--run-id", "42", "--case",
                                            inputs.UNGROUP_CASE, capture=True)
        with patch.object(inputs, "closure", return_value=raw) as closure:
            self.assertEqual(inputs.select(args, "macos-latest", 42, case=inputs.TRANSFER_CASE), identity)
            closure.assert_called_once_with("select-host-effect-stage", *args, "--profile-id",
                                            "macos-latest", "--run-id", "42", "--case",
                                            inputs.TRANSFER_CASE, capture=True)
        with patch.object(inputs, "closure", return_value=raw) as closure:
            self.assertEqual(inputs.select(args, "macos-latest", 42, case=inputs.POSITION_CASE), identity)
            closure.assert_called_once_with("select-host-effect-stage", *args, "--profile-id",
                                            "macos-latest", "--run-id", "42", "--case",
                                            inputs.POSITION_CASE, capture=True)
        with patch.object(inputs, "closure", return_value=raw) as closure:
            self.assertEqual(inputs.select(args, "macos-latest", 42), identity)
            closure.assert_called_once_with("select-host-effect-collapse", *args, "--profile-id",
                                            "macos-latest", "--run-id", "42", capture=True)
        with patch.object(inputs, "closure") as closure:
            with self.assertRaisesRegex(ValueError, "unsupported hosted host-effect case"):
                inputs.select(args, "macos-latest", 42, case="native")
            closure.assert_not_called()
        with self.assertRaisesRegex(ValueError, "choose one hosted diagnostic archive format"):
            postrun.collect_diagnostic_archives(42, 1, "unused", require_collapse_document=True,
                                               require_tab_ungroup=True)

    def check_claims(self, output, evidence, expected, mode, env_name, test, claims):
        kwargs = {"ungroup": mode == "ungroup", "transfer": mode == "transfer",
                  "position": mode == "position"}
        with patch.dict(os.environ, {"KLE_TAB_GROUP_EVIDENCE_DIR": "stale",
                                     "KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR": "stale",
                                     "KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR": "stale",
                                     "KLE_TAB_GROUP_POSITION_REORDER_EVIDENCE_DIR": "stale",
                                     "KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR": "stale"}):
            environment = producer.capture_environment(output, evidence, False, **kwargs)
        self.assertEqual(environment[env_name], expected)
        for other in set(("KLE_TAB_GROUP_EVIDENCE_DIR",
                          "KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR",
                          "KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR",
                          "KLE_TAB_GROUP_POSITION_REORDER_EVIDENCE_DIR",
                          "KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR")) - {env_name}:
            self.assertNotIn(other, environment)
        producer.require_one_test(f"{test}: test\n\n1 test, 0 benchmarks\n",
                                  ungroup=mode == "ungroup",
                                  transfer=mode == "transfer",
                                  position=mode == "position")
        with self.assertRaisesRegex(ValueError, "expected exactly one"):
            producer.require_one_test(
                f"{test}: test\nextra:: test\n\n2 tests, 0 benchmarks\n",
                ungroup=mode == "ungroup", transfer=mode == "transfer",
                position=mode == "position")
        for stage in claims:
            (evidence / f"{stage}.claim").touch()
        (evidence / "drag-input.png").write_bytes(b"layout-only")
        self.assertEqual(producer.captured_media(evidence, **kwargs),
                         {"evidence/drag-input.png": b"layout-only"})
        (evidence / "functional-source-binding.json").write_bytes(b"generated")
        with self.assertRaisesRegex(ValueError, "generated evidence present during capture"):
            producer.captured_media(evidence, **kwargs)
        (evidence / "functional-source-binding.json").unlink()
        for stage in claims:
            (evidence / f"{stage}.claim").unlink()
        (evidence / "drag-input.png").unlink()

    def check_missing_provenance(self, archive_format, temporary):
        output = Path(temporary).resolve() / "kle-host-evidence"
        with patch.dict(os.environ, {"KLE_HOST_EFFECT_EVIDENCE_FORMAT": archive_format}), \
                patch.object(producer.safe, "directory") as directory, \
                patch.object(producer.subprocess, "check_output") as check_output, \
                patch.object(producer.subprocess, "run") as run:
            with self.assertRaisesRegex(ValueError, "tab capture provenance context is required"):
                producer.capture(output, False)
        directory.assert_not_called()
        check_output.assert_not_called()
        run.assert_not_called()

    def check_private_capture(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary).resolve() / "kle-host-evidence-42-1"
            evidence = output / "evidence"
            evidence.mkdir(parents=True)
            for stage in ("drag-input", "ungroup-applied", "ungroup-settled"):
                (evidence / f"{stage}.claim").touch()
            (evidence / "drag-input.png").write_bytes(b"captured")
            identity = {"expected_leaf_id": "source-candidate:" + "a" * 70,
                        "expected_source_candidate_fingerprint": "sha256:" + "a" * 64}
            identity["expected_leaf_id"] = "source-candidate:" + identity[
                "expected_source_candidate_fingerprint"]
            media = producer.captured_media(evidence, ungroup=True)
            producer.write_capture_provenance(output, "linux", 42, 1, "b" * 40,
                                              host_effect_github.UNGROUP_FORMAT, identity, media)
            provenance = producer.capture_provenance_path(output)
            self.assertEqual(provenance.parent, output.parent)
            self.assertEqual(set(item.name for item in provenance.iterdir()),
                             {"capture-provenance.json"})
            producer.verify_capture_provenance(
                output, "linux", 42, 1, "b" * 40, host_effect_github.UNGROUP_FORMAT,
                identity, media)
            self._check_ungroup_archive_rechecks_captured_media(output, identity)
            (evidence / "drag-input.png").write_bytes(b"replaced")
            with self.assertRaisesRegex(ValueError, "captured same-slot provenance mismatch"):
                producer.verify_capture_provenance(
                    output, "linux", 42, 1, "b" * 40, host_effect_github.UNGROUP_FORMAT,
                    identity, producer.captured_media(evidence, ungroup=True))
            self.assertFalse((output / "host-effect-plan.json").exists())
            self.assertFalse((output / "host-effect.json").exists())

    def _check_ungroup_archive_rechecks_captured_media(self, output, identity):
        evidence = output / "evidence"
        plan, record = output / "host-effect-plan.json", output / "host-effect.json"
        plan.write_bytes(b"{}")
        record.write_text(json.dumps({
            "schema": "kle.host-effect-binding-diagnostic.v2",
            "host_effect_plan_sha256": inputs.digest(plan.read_bytes()),
            "leaf_id": identity["expected_leaf_id"],
            "source_candidate_fingerprint": identity["expected_source_candidate_fingerprint"],
        }))
        generated = evidence / "functional-source-binding.json"
        generated.write_bytes(b"{}")
        context = ("linux", 42, 1, "b" * 40, host_effect_github.UNGROUP_FORMAT)
        image = evidence / "drag-input.png"
        original = image.read_bytes()
        with patch.object(producer, "stage_upload", return_value=output) as upload:
            self.assertEqual(producer.verify_archive(output, identity, ungroup=True,
                             provenance_context=context), record)
            image.write_bytes(b"replaced after initial verification")
            with self.assertRaisesRegex(ValueError, "captured same-slot provenance mismatch"):
                producer.verify_archive(output, identity, ungroup=True, provenance_context=context)
            self.assertEqual(upload.call_count, 1)
        image.write_bytes(original)
        generated.unlink()
        plan.unlink()
        record.unlink()
