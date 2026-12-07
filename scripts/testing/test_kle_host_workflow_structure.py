"""Source-level dependency contracts; no fabricated mapping or hosted execution."""

import json
import os
import re
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import kle_host_workflow_inputs as inputs
import kle_host_workflow_postrun as postrun
import kle_host_workflow_producer as producer
import host_effect_github


def job(text, name):
    blocks = re.split(r"(?=^  [a-z][a-z0-9-]+:\s*$)", text, flags=re.MULTILINE)
    matches = [block for block in blocks if block.startswith(f"  {name}:\n")]
    if len(matches) != 1:
        raise ValueError(f"expected one job: {name}")
    return matches[0]


def read(relative):
    return (inputs.ROOT / relative).read_text()


class SourceWorkflowStructureTests(unittest.TestCase):
    def test_both_callers_use_same_commit_source_only_generation(self):
        for case in ("source-closure.yml", "kle-host-effect.yml"):
            with self.subTest(case=case):
                caller = job(read(".github/workflows/" + case), "reviewed-source")
                self.assertEqual(caller.strip().splitlines(), [
                    "reviewed-source:", "    name: Generate reviewed source",
                    "    uses: ./.github/workflows/source-closure-generation.yml",
                ])
        generated = read(".github/workflows/source-closure-generation.yml")
        self.assertIn("  workflow_call:", generated)
        self.assertNotIn("produce-consumer-profile:", generated)
        self.assertNotIn("emit-consumer-plan", generated)

    def test_total_enrich_is_actual_and_retained_count_independent(self):
        root = "tools/katana-parity-check/src/source_closure/"
        total = read(root + "operational_generic_mapping/host_workflow_total.rs")
        self.assertIn(".require_collection_ready(", total)
        self.assertIn("mapping.enrich(&inputs.manifest.canonical_binding, &inputs.branches)?", total)
        self.assertNotIn("consumer_plan", total)
        self.assertNotIn("stages.is_empty", total)
        mapping = read("scripts/testing/kle_host_workflow_mapping.py")
        self.assertIn('inputs.closure("validate-total-mapping", *args)', mapping)
        self.assertNotIn("emit-consumer-plan", mapping)
        lifecycle = read(root + "operational_lifecycle.rs")
        self.assertIn('command(\n        "validate-total-mapping",', lifecycle)
        self.assertIn('operational_generic_mapping::host_workflow_total::validate,', lifecycle)

    def test_mixed_effect_source_can_reach_host_without_consumer_gate(self):
        host = read(".github/workflows/kle-host-effect.yml")
        capture = job(host, "host-effect")
        self.assertIn("    needs: reviewed-source\n", capture)
        self.assertNotIn("validate-joined-consumer", host)
        self.assertNotIn("source-closure.yml", job(host, "reviewed-source"))
        self.assertIn("    needs: host-effect\n", job(host, "compare-profiles"))
        self.assertNotIn("always()", host)
        self.assertNotIn("continue-on-error", host)

    def test_consumer_only_publication_still_rejects_mixed_effects(self):
        root = "tools/katana-parity-check/src/source_closure/"
        join = read(root + "operational_consumer_join.rs")
        validation = read(root + "consumer_release_evidence/validation.rs")
        self.assertIn("validate_no_host_effect_consumer_leafs(&leafs)?", join)
        self.assertIn("validate_no_host_effect_consumer_leafs(", validation)
        release = read(".github/workflows/source-closure.yml")
        producer = job(release, "produce-consumer-profile")
        self.assertIn("Validate retained consumer partition", producer)
        self.assertIn("source-closure emit-consumer-plan", producer)
        joined = job(release, "validate-joined-consumer")
        self.assertIn("needs: [reviewed-source, produce-consumer-profile]", joined)
        for case in ("Join verified consumer profiles", "Validate KLE release parity",
                     "Upload assembled source-closure evidence"):
            with self.subTest(case=case):
                self.assertIn("- name: " + case, joined)
        self.assertNotIn("continue-on-error", release)

    def test_source_failure_stops_both_callers_and_preserves_postpub_layout(self):
        generated = read(".github/workflows/source-closure-generation.yml")
        assemble = job(generated, "assemble-validate-materialize")
        self.assertIn("    needs: capture-profile\n", assemble)
        self.assertIn("Stage source closure for execution evidence", assemble)
        self.assertIn("Validate reviewed source mapping", assemble)
        self.assertIn("Prepare native host E2E layout", assemble)
        self.assertIn("Upload native host E2E layout", assemble)
        self.assertNotIn("continue-on-error", generated)
        self.assertNotIn("if: always()", generated)
        release = read(".github/workflows/source-closure.yml")
        self.assertIn("    needs: reviewed-source\n", job(release, "produce-consumer-profile"))
        native = job(release, "native-host-e2e")
        self.assertIn("needs: [reviewed-source, validate-joined-consumer]", native)
        self.assertIn("github.ref_protected && inputs.run_native_host_e2e == true", native)
        self.assertIn("Run full KatanA editor parity gate", native)
        self.assertIn("default: false", release)

    def test_source_input_guard_and_helper_share_the_same_fixed_contract(self):
        generated = read(".github/workflows/source-closure-generation.yml")
        validation = job(generated, "assemble-validate-materialize")
        self.assertIn("run: |\n          for required in \\", validation)
        for name in sorted(inputs.REVIEWED_MEMBERS):
            if name == inputs.MAPPING_NAME:
                path = "generic-interaction-annotation-catalog.json"
            else:
                path = "source-collection/" + name
            self.assertIn(path, validation)
        self.assertIn("python3 scripts/testing/kle_host_workflow_mapping.py check-inputs", validation)
        self.assertIn("! -s", validation)
        self.assertIn("-L", validation)
        host = read(".github/workflows/kle-host-effect.yml")
        self.assertIn("        default: legacy\n        options:\n          - legacy\n"
                      "          - collapse-document-v1\n          - tab-ungroup-v1\n"
                      "          - tab-transfer-v1\n", host)
        host_job = job(host, "host-effect")
        self.assertIn("      KLE_HOST_EFFECT_EVIDENCE_FORMAT: " + "$" + "{{ inputs.evidence_format }}", host_job)
        self.assertIn("-${{ github.run_attempt }}-upload/", host_job)
        for label in ("Select legacy diagnostic archive", "Select collapse document diagnostic archive",
                      "Select tab ungroup diagnostic archive", "Select tab transfer diagnostic archive"):
            self.assertLess(host_job.index(label), host_job.index("Capture host effect"))
        self.assertIn("if: inputs.evidence_format == 'tab-ungroup-v1'", host_job)
        self.assertIn("if: inputs.evidence_format == 'tab-transfer-v1'", host_job)

    def test_source_outputs_bind_upload_id_raw_digest_and_attempt(self):
        generated = read(".github/workflows/source-closure-generation.yml")
        self.assertIn("id: reviewed_upload", generated)
        self.assertIn("artifact-id: " + "$" + "{{ steps.reviewed_upload.outputs.artifact-id }}", generated)
        self.assertIn("artifact-digest: sha256:" + "$" + "{{ steps.reviewed_upload.outputs.artifact-digest }}", generated)
        host = read(".github/workflows/kle-host-effect.yml")
        self.assertNotIn("actions/download-artifact", host)
        self.assertIn("      actions: read", job(host, "host-effect"))
        self.assertNotIn("actions: read", job(host, "reviewed-source"))
        for case in ("ARTIFACT_ID", "ARTIFACT_DIGEST", "RUN_ID", "ATTEMPT", "CANDIDATE"):
            with self.subTest(case=case):
                self.assertIn("KLE_SOURCE_" + case, host)
        self.assertNotIn("postrun", host)

    def test_ungroup_selector_is_explicit_and_does_not_change_collapse_default(self):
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

    def test_ungroup_capture_owns_only_its_output_and_exact_claims(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary).resolve()
            evidence = output / "evidence"
            evidence.mkdir()
            expected = (producer.verbatim_windows_path(str(evidence))
                        if os.name == "nt" else str(evidence))
            for mode, env_name, test, claims in (
                    ("ungroup", "KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR", producer.UNGROUP_TEST,
                     ("drag-input", "ungroup-applied", "ungroup-settled")),
                    ("transfer", "KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR", producer.TRANSFER_TEST,
                     ("drag-input", "transfer-applied", "transfer-settled")),
                    ("position", "KLE_TAB_GROUP_POSITION_REORDER_EVIDENCE_DIR", producer.POSITION_TEST,
                     ("drag-input", "reorder-applied", "reorder-settled"))):
                with self.subTest(mode=mode):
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
            (evidence / "drag-input.claim").write_bytes(b"not empty")
            with self.assertRaisesRegex(ValueError, "invalid capture claim set"):
                producer.captured_media(evidence, transfer=True)

    def test_drag_capture_rejects_missing_provenance_before_output_or_storybook(self):
        for archive_format in (host_effect_github.UNGROUP_FORMAT,
                                host_effect_github.TRANSFER_FORMAT,
                                host_effect_github.POSITION_FORMAT):
            with self.subTest(archive_format=archive_format), tempfile.TemporaryDirectory() as temporary:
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

    def test_ungroup_capture_provenance_starts_in_private_sibling_and_rejects_media_mismatch(self):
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


if __name__ == "__main__":
    unittest.main()
