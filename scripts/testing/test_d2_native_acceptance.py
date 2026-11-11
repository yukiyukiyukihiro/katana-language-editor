"""Original 36 test IDs; frame and remote concerns delegate to assertion helpers."""

import unittest

from d2_native import legacy_evidence_cases, legacy_frame_cases, legacy_remote_cases
from d2_native.contract import HOST_TARGET, NATIVE, REPO, ROOT_TARGET, join, partition, supplements
from d2_native.output import inventory, passed
from d2_native.process import coverage, execution, plan
from d2_native.source import feature_policy
from d2_native.units import unit_passed
from d2_native.test_support import SHA, original_ids, result_fixture

class NativeContractTests(unittest.TestCase):
    def test_frame_positive(self):
        legacy_frame_cases.frame_positive(self)

    def test_frame_boolean_integer_distinction(self):
        legacy_frame_cases.frame_boolean_integer_distinction(self)

    def test_frame_missing_extra_duplicate(self):
        legacy_frame_cases.frame_missing_extra_duplicate(self)

    def test_frame_count_order(self):
        legacy_frame_cases.frame_count_order(self)

    def test_frame_value_mismatch(self):
        legacy_frame_cases.frame_value_mismatch(self)

    def test_inventory_preserves_target_identity(self):
        raw = (f"    Running unittests src/lib.rs (target/debug/deps/{HOST_TARGET}-0123456789abcdef)\n"
               "same_name: test\n1 test, 0 benchmarks\n"
               f"    Running tests/root.rs (target/debug/deps/{ROOT_TARGET}-0123456789abcdef)\n"
               "same_name: test\n1 test, 0 benchmarks\n").encode()
        self.assertEqual(set(inventory(raw, 0)), {(HOST_TARGET, "same_name"), (ROOT_TARGET, "same_name")})

    def test_inventory_collision(self):
        for rows in ([(ROOT_TARGET, NATIVE), (HOST_TARGET, NATIVE)],
                     [(ROOT_TARGET, NATIVE), (ROOT_TARGET, NATIVE + "_other")],
                     [(ROOT_TARGET, NATIVE), (ROOT_TARGET, NATIVE)], []):
            with self.assertRaises(ValueError):
                partition(rows, True)

    def test_inventory_missing_summary(self):
        raw = (f"    Running test ({ROOT_TARGET}-0123456789abcdef)\n{NATIVE}: test\n").encode()
        with self.assertRaises(ValueError):
            inventory(raw, 0)

    def test_native_pass(self):
        expected = {(ROOT_TARGET, NATIVE)}
        self.assertEqual(passed(result_fixture(), 0, expected, exact_native=True), expected)

    def test_zero_match(self):
        raw = result_fixture(count=0).replace(f"test {NATIVE} ... ok\n".encode(), b"")
        with self.assertRaises(ValueError):
            passed(raw, 0, {(ROOT_TARGET, NATIVE)}, exact_native=True)

    def test_ignored(self):
        with self.assertRaises(ValueError):
            passed(result_fixture(status="ignored", count=0, ignored=1), 0, {(ROOT_TARGET, NATIVE)})

    def test_failed(self):
        with self.assertRaises(ValueError):
            passed(result_fixture(status="FAILED", count=0, failed=1), 0, {(ROOT_TARGET, NATIVE)})

    def test_wrong_id(self):
        with self.assertRaises(ValueError):
            passed(result_fixture(name="other"), 0, {(ROOT_TARGET, NATIVE)})

    def test_duplicate_ok(self):
        raw = result_fixture().replace(b"running 1 test\n", f"running 1 test\ntest {NATIVE} ... ok\n".encode())
        with self.assertRaises(ValueError):
            passed(raw, 0, {(ROOT_TARGET, NATIVE)})

    def test_missing_summary(self):
        raw = result_fixture().split(b"test result:")[0]
        with self.assertRaises(ValueError):
            passed(raw, 0, {(ROOT_TARGET, NATIVE)})

    def test_duplicate_summary(self):
        raw = result_fixture() + b"test result:" + result_fixture().split(b"test result:")[1]
        with self.assertRaises(ValueError):
            passed(raw, 0, {(ROOT_TARGET, NATIVE)})

    def test_nonzero_exit(self):
        for code in (1, -9, True):
            with self.assertRaises(ValueError):
                passed(result_fixture(), code, {(ROOT_TARGET, NATIVE)})

    def test_base_join(self):
        base = original_ids()
        native = {(ROOT_TARGET, NATIVE)}
        extra = {(HOST_TARGET, "new_notice_unit")}
        self.assertEqual(len(base), 25)
        self.assertIsNone(join(base, (base - native) | extra, native, extra))

    def test_base_missing(self):
        base, native = original_ids(), {(ROOT_TARGET, NATIVE)}
        extra = {(HOST_TARGET, "new_notice_unit")}
        normal = base - native
        normal.remove(sorted(normal)[0])
        with self.assertRaises(ValueError):
            join(base, normal | extra, native, extra)
        with self.assertRaises(ValueError):
            join(base, base | extra, native, extra)

    def test_supplement_collision(self):
        value = dict(schema="kle.d2.supplements.v1", source_paths=[], rust_ids=[
            dict(package="kle-storybook", target=ROOT_TARGET, id=NATIVE)])
        with self.assertRaises(ValueError):
            supplements(value, original_ids())
        value["rust_ids"] = []
        with self.assertRaises(ValueError):
            supplements(value, original_ids())

    def test_qualification(self):
        legacy_remote_cases.qualification(self)

    def test_qualification_rejections(self):
        legacy_remote_cases.qualification_rejections(self)

    def test_run_identity(self):
        legacy_remote_cases.run_identity(self)

    def test_run_profile_rejections(self):
        legacy_remote_cases.run_profile_rejections(self)

    def test_workflow_id_path_binding(self):
        legacy_remote_cases.workflow_id_path_binding(self)

    def test_job_steps(self):
        legacy_remote_cases.job_steps(self)

    def test_job_skipped_missing(self):
        legacy_remote_cases.job_skipped_missing(self)

    def test_job_hosted(self):
        legacy_remote_cases.job_hosted(self)

    def test_job_run_source(self):
        legacy_remote_cases.job_run_source(self)

    def test_artifact_identity(self):
        legacy_remote_cases.artifact_identity(self)

    def test_artifact_forgery(self):
        legacy_remote_cases.artifact_forgery(self)

    def test_feature_policy(self):
        expected = {"default": [],
                    "native-acceptance": ["katana-ui-core/native-ime-evidence"]}
        self.assertIsNone(feature_policy({"features": expected}))
        for features in ({"default": [], "native-acceptance": []},
                         expected | {"default": ["native-acceptance"]},
                         {"default": [], "native-acceptance": ["dep:native-ime-evidence"]},
                         expected | {"extra": []},
                         expected | {"default": ["other"], "other": ["katana-ui-core/native-ime-evidence"]},
                         {"native-acceptance": ["katana-ui-core/native-ime-evidence"]},
                         {"default": [], "native-acceptance": "katana-ui-core/native-ime-evidence"},
                         {}):
            with self.assertRaises(ValueError):
                feature_policy({"features": features})

    def test_commands(self):
        args = execution("all", 2)
        self.assertTrue({"--workspace", "--all-features", "--all-targets", "--locked"} <= set(args))
        self.assertEqual(args.count(NATIVE), 1)
        self.assertIn("--doc", execution("doc", 2))
        self.assertNotIn("--skip", execution("doc", 2))
        self.assertIn("--exact", execution("root", 1, native=True))
        self.assertIn("--summary-only", coverage(1, 64))
        for threshold in (0, 63, 101, True):
            with self.assertRaises(ValueError):
                coverage(1, threshold)
        self.assertEqual([row[0] for row in plan("native", 1)[-2:]], ["native", "native-app"])

    def test_unit_output(self):
        raw = b"test_example (test_module.Example.test_example) ... ok\n\nRan 1 test in 0.001s\n\nOK\n"
        expected = {"test_module.Example.test_example"}
        self.assertEqual(unit_passed(raw, 0, expected), expected)
        for changed in (raw.replace(b"... ok", b"... skipped 'reason'"), raw + raw,
                        raw.replace(b"Ran 1 test", b"Ran 0 tests"), raw.replace(b"OK", b"FAILED")):
            with self.assertRaises(ValueError):
                unit_passed(changed, 0, expected)

    def test_receipt_source_hash(self):
        legacy_evidence_cases.receipt_source_hash(self)

    def test_archive_forged_bytes_and_paths(self):
        legacy_evidence_cases.archive_forged_bytes_and_paths(self)

    def test_verification_without_native_markers(self):
        legacy_remote_cases.verification_without_native_markers(self)

    def test_verification_rejects_wrong_context(self):
        legacy_remote_cases.verification_rejects_wrong_context(self)

if __name__ == "__main__":
    unittest.main()
