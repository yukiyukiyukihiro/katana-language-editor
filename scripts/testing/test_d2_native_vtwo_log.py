"""Synthetic official tab3 log and authenticated-source contract regressions."""

import base64
import unittest

from d2_native.github_metadata import current_artifact, native_job
from d2_native.job_logs import extract, log_command
from d2_native.provenance import MARKER
from d2_native.source import digest
from d2_native.test_support import artifact_fixture, job_fixture
from d2_native.vtwo_test_support import CHECKOUT, TRIGGER, log_fixture, provenance_fixture, workflow_fixture
from d2_native.workflow_proof import WORKFLOW, contents, validate_workflow


class LogProofTests(unittest.TestCase):
    def test_exact_log_record_and_initial_body_bom(self):
        value, raw = provenance_fixture(), log_fixture()
        self.assertEqual(extract(raw, 0, "D2 Native Copy", value), value)
        timestamp_bom = log_fixture().replace(b"2026-10-23T", "\ufeff2026-10-23T".encode(), 1)
        self.assertEqual(extract(timestamp_bom, 0, "D2 Native Copy", value), value)
        raw = raw.replace(MARKER.encode(), ("\ufeff" + MARKER).encode(), 1)
        self.assertEqual(extract(raw, 0, "D2 Native Copy", value), value)

    def test_missing_duplicate_and_failed_log(self):
        raw, value = log_fixture(), provenance_fixture()
        for changed in (b"", raw + raw, raw.replace(MARKER.encode(), b"not-a-marker=")):
            with self.assertRaises(ValueError):
                extract(changed, 0, "D2 Native Copy", value)
        with self.assertRaises(ValueError):
            extract(raw, 1, "D2 Native Copy", value)

    def test_wrong_step_job_and_command_echo(self):
        value, raw = provenance_fixture(), log_fixture()
        for changed in (log_fixture(step="UNKNOWN STEP"), log_fixture(step="native-execution"),
                        log_fixture(job="another job"), raw.replace(MARKER.encode(), b"echo " + MARKER.encode())):
            with self.assertRaises(ValueError):
                extract(changed, 0, "D2 Native Copy", value)

    def test_old_attempt_wrong_merge_and_source_record(self):
        value = provenance_fixture()
        for field, changed in (("run_attempt", 1), ("run_id", 124), ("source_sha256", "f" * 64),
                               ("event_raw_sha256", "f" * 64)):
            forged = dict(value)
            forged[field] = changed
            with self.assertRaises(ValueError):
                extract(log_fixture(forged), 0, "D2 Native Copy", value)

    def test_malformed_tab_timestamp_and_noncanonical_json(self):
        raw, value = log_fixture(), provenance_fixture()
        for changed in (raw.replace(b"\t", b" ", 1), raw.replace(b"2026-10-23T", b"not-time-"),
                        raw.replace(b'{"checkout_sha"', b'{ "checkout_sha"')):
            with self.assertRaises(ValueError):
                extract(changed, 0, "D2 Native Copy", value)

    def test_official_full_host_repo_command(self):
        self.assertEqual(log_command(123, 7, 2), ["gh", "run", "view", "123", "--repo",
                         "github.com/yukiyukiyukihiro/katana-language-editor", "--job", "7", "--attempt", "2", "--log"])
        for value in (True, 0, -1, "https://unknown.invalid"):
            with self.assertRaises(ValueError):
                log_command(123, value, 2)

    def test_two_identity_job_and_artifact_binding(self):
        job, artifact = job_fixture(), artifact_fixture()
        job["head_sha"] = artifact["workflow_run"]["head_sha"] = TRIGGER
        self.assertEqual(native_job([job], 123, 2, TRIGGER), job)
        self.assertEqual(current_artifact([artifact], 123, 2, TRIGGER), artifact)
        job["head_sha"] = CHECKOUT
        with self.assertRaises(ValueError):
            native_job([job], 123, 2, TRIGGER)
        artifact["workflow_run"]["head_sha"] = CHECKOUT
        with self.assertRaises(ValueError):
            current_artifact([artifact], 123, 2, TRIGGER)

    def test_provenance_step_order_missing_and_skipped(self):
        for mode in ("missing", "skipped", "order", "duplicate"):
            job = job_fixture()
            if mode == "missing":
                del job["steps"][1]
            elif mode == "skipped":
                job["steps"][1]["conclusion"] = "skipped"
            elif mode == "order":
                job["steps"][1]["number"] = 9
            else:
                job["steps"].append(dict(job["steps"][1]))
            with self.assertRaises(ValueError):
                native_job([job], 123, 2, CHECKOUT)

    def test_authenticated_fixed_workflow_and_script_hash(self):
        raw = workflow_fixture()
        data = dict(type="file", path=WORKFLOW, encoding="base64", content=base64.b64encode(raw).decode())
        self.assertEqual(contents(data, WORKFLOW, digest(raw)), raw)
        for changed in (raw.replace(b"python3 scripts/testing/d2_checkout_provenance.py", b"echo forged"),
                        raw.replace(b"id: checkout-provenance", b"id: checkout-provenance\n        if: false")):
            with self.assertRaises(ValueError):
                validate_workflow(changed)
        with self.assertRaises(ValueError):
            contents(data, WORKFLOW, "f" * 64)
