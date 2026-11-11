"""Pure strict log/artifact/source contracts, never simulated authenticated transport."""

import copy
from pathlib import Path
import unittest

from d2_native.case_artifacts import validate as artifact_bytes
from d2_native.case_proof import MARKER, PROOF_FILES, extract, marker_value, validate_workflow
from d2_native.case_unit_support import case_bundle
from d2_native.d08_replay_fixtures import COPY_ROOT, bundle, context, receipt
from d2_native.native_cases import CASES
from d2_native.source import packed
from d2_native.units import unit_ids


def value():
    ctx = context("Darwin", "native")
    records, raws = bundle(ctx)
    return receipt(ctx, records, raws)


def log(record, job="D2 Native Copy", step="native-execution"):
    return (job + "\t" + step + "\t2026-10-23T00:00:00Z " + MARKER +
            packed(marker_value(record)).decode("ascii") + "\n").encode()


class NativeProofTests(unittest.TestCase):
    def test_both_cases_in_actual_step_marker(self):
        record = value()
        self.assertIsNone(extract(log(record), 0, "D2 Native Copy", record))
        self.assertEqual([r["case_id"] for r in marker_value(record)["cases"]], ["L", "A"])

    def test_wrong_step_job_missing_duplicate_marker(self):
        record = value()
        for raw in (b"", log(record) * 2, log(record, step="native-verification"),
                    log(record, job="Other"), log(record).replace(MARKER.encode(), b"echo " + MARKER.encode())):
            with self.assertRaises(ValueError):
                extract(raw, 0, "D2 Native Copy", record)

    def test_stale_log_identity(self):
        record = value()
        for field, other in (("run_id", 124), ("run_attempt", 1), ("checkout_sha", "b" * 40),
                             ("source_sha256", "d" * 64)):
            old = copy.deepcopy(record)
            old[field] = other
            with self.assertRaises(ValueError):
                extract(log(old), 0, "D2 Native Copy", record)

    def test_changed_child_or_raw_in_marker(self):
        record = value()
        for case_index in (0, 1):
            for field in ("child_sha256", "session_token"):
                old = copy.deepcopy(record)
                old["native_cases"][case_index][field] = "stale"
                with self.assertRaises(ValueError):
                    extract(log(old), 0, "D2 Native Copy", record)
        old = copy.deepcopy(record)
        old["records"][-1]["raw_sha256"] = "0" * 64
        with self.assertRaises(ValueError):
            extract(log(old), 0, "D2 Native Copy", record)

    def test_log_exit_and_noncanonical_json(self):
        record = value()
        with self.assertRaises(ValueError):
            extract(log(record), 1, "D2 Native Copy", record)
        raw = log(record).replace(b'{"cases":', b'{ "cases":')
        with self.assertRaises(ValueError):
            extract(raw, 0, "D2 Native Copy", record)

    def test_artifact_both_children_exact_bytes(self):
        expected = {"receipt.json": b"synthetic v4", "raw/native.log": b"L", "raw/native-app.log": b"A"}
        expected.update((c["child_path"], raw) for c, raw in zip(CASES, case_bundle()[1]))
        artifact_bytes(expected.copy(), expected)
        for path in expected:
            missing, forged = expected.copy(), expected.copy()
            del missing[path]
            forged[path] = b"stale bytes"
            for bad in (missing, forged, dict(expected, extra=b"unknown")):
                with self.assertRaises(ValueError):
                    artifact_bytes(bad, expected)

    def test_workflow_and_golden(self):
        workflow = (COPY_ROOT / ".github/workflows/d2-native-acceptance.yml").read_bytes()
        validate_workflow(workflow)
        golden = (COPY_ROOT / "tools/katana-parity-check/src/release_gate_d2_contract.rs").read_text()
        embedded = golden.split('const NATIVE_WORKFLOW: &str = r#"', 1)[1].split('"#;', 1)[0]
        self.assertEqual(embedded.encode(), workflow.rstrip())
        archived = (Path(__file__).parent / "d2_native/c-release-contract.txt").read_text()
        self.assertEqual(golden.splitlines()[1:], archived.splitlines()[1:])
        for literal in (b"--all-targets", b"--all-features", b"--locked", b"--no-run", b"--in-job",
                        b"evidence/evidence/", b"workflow_call:"):
            with self.assertRaises(ValueError):
                validate_workflow(workflow.replace(literal, b"REMOVED"))

    def test_native_command_must_be_canonical_run_block(self):
        workflow = (COPY_ROOT / ".github/workflows/d2-native-acceptance.yml").read_bytes()
        comment = workflow.replace(b"          python3 scripts/testing/d2_native_acceptance.py native",
                                  b"          # python3 scripts/testing/d2_native_acceptance.py native")
        moved = workflow.replace(b"      - name: native-execution\n        id: native-execution",
                                 b"      - name: native-copy-description\n        id: native-execution")
        moved = moved.replace(b"      - name: native-verification", b"      - name: native-execution\n        id: native-execution\n        run: echo moved\n      - name: native-verification")
        for changed in (comment, moved):
            with self.assertRaises(ValueError):
                validate_workflow(changed)

    def test_fixed_source_proof_paths(self):
        self.assertEqual(len(PROOF_FILES), len(set(PROOF_FILES)))
        for path in ("scripts/testing/d2_native/native_cases.py", "scripts/testing/d2_native/case_execution.py",
                     "scripts/testing/d2_native/receipt.py", "tools/kle-storybook/src/window/native_copy/grant.rs",
                     "tools/kle-storybook/tests/workspace_projection_candidate/native_clipboard.rs"):
            self.assertIn(path, PROOF_FILES)
        self.assertTrue(all(not p.startswith(("/", "tmp/")) and ".." not in Path(p).parts for p in PROOF_FILES))

    def test_new_exact_inventory_nonempty(self):
        ids = unit_ids()
        discovered = {f"{self.__module__}.{type(self).__name__}.{name}"
                      for name in dir(type(self)) if name.startswith("test_")}
        self.assertTrue(discovered)
        self.assertEqual({i for i in ids if i.startswith(self.__module__ + ".")}, discovered)
