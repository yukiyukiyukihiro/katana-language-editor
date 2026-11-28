"""Source-level dependency contracts; no fabricated mapping or hosted execution."""

import re
import unittest
from pathlib import Path

import kle_host_workflow_inputs as inputs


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
        self.assertIn("        default: legacy\n        options:\n          - legacy\n          - collapse-document-v1\n", host)
        host_job = job(host, "host-effect")
        self.assertIn("      KLE_HOST_EFFECT_EVIDENCE_FORMAT: " + "$" + "{{ inputs.evidence_format }}", host_job)
        self.assertIn("-${{ github.run_attempt }}-upload/", host_job)
        for label in ("Select legacy diagnostic archive", "Select collapse document diagnostic archive"):
            self.assertLess(host_job.index(label), host_job.index("Capture host effect"))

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


if __name__ == "__main__":
    unittest.main()
