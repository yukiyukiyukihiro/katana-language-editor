"""Pure two-case replay and receipt regressions, not native execution."""

import copy
from pathlib import Path
import tempfile
import unittest

from d2_native.case_receipts import ENTRY_FIELDS, validate_cases
from d2_native.case_replay import exact
from d2_native.case_unit_support import metadata_fixture, write_children
from d2_native.d08_replay_fixtures import COPY_ROOT, bundle, context, receipt, replace_raw, validate
from d2_native.d08_replay_raw import raw
from d2_native.execution import replay_context
from d2_native.native_cases import APP_ID, CASES, PAIRS, partition, partition_record
from d2_native.process import coverage, execution, plan
from d2_native.receipt_shapes import SCHEMA
from d2_native.source import feature_policy, packed
from d2_native.target_metadata import parse as metadata
from d2_native.units import unit_passed


def native_bundle():
    ctx = context("Darwin", "native")
    records, raws = bundle(ctx)
    return ctx, records, raws, receipt(ctx, records, raws)


class NativeProtocolTests(unittest.TestCase):
    def test_two_case_roundtrip(self):
        ctx, records, raws, value = native_bundle()
        self.assertEqual(value["schema"], "kle.d2.acceptance.v4")
        self.assertEqual({tuple(row) for row in value["native_ids"]}, PAIRS)
        self.assertEqual([row["case_id"] for row in value["native_cases"]], ["L", "A"])
        with tempfile.TemporaryDirectory(dir=COPY_ROOT) as directory:
            self.assertEqual(validate(ctx, value, Path(directory), raws), value)

    def test_both_exact_commands(self):
        commands = plan("native", 1)
        self.assertEqual([row[0] for row in commands[-2:]], ["native", "native-app"])
        for case, (_, argv) in zip(CASES, commands[-2:]):
            self.assertIn(case["test_id"], argv)
            self.assertIn("--exact", argv)
            self.assertIn("--test-threads=1", argv)
            self.assertEqual(argv[argv.index("-p") + 1], "kle-storybook")
            self.assertEqual(argv[argv.index("--" + case["kind"]) + 1],
                             case.get("cargo_target", case["target"]))

    def test_metadata_package_kind_source_and_collision(self):
        original = metadata_fixture()
        self.assertEqual(metadata(packed(original), 0), original)
        for mutate in (lambda v: v["packages"][0]["targets"][1].update(kind=["lib"]),
                       lambda v: v["packages"][0]["targets"][1].update(src_path="/other/src/main.rs"),
                       lambda v: v["packages"][0]["targets"].append(v["packages"][0]["targets"][1]),
                       lambda v: v["packages"].append(dict(v["packages"][0], id="other", name="other")),
                       lambda v: v.update(workspace_members=[]),
                       lambda v: v["packages"][0]["features"].update(default=["native-acceptance"])):
            changed = copy.deepcopy(original)
            mutate(changed)
            with self.assertRaises(ValueError):
                metadata(packed(changed), 0)

    def test_metadata_required_in_replay(self):
        ctx, records, raws, _ = native_bundle()
        index = next(i for i, row in enumerate(records) if row["label"] == "target-metadata")
        del records[index]
        del raws[index]
        with self.assertRaises(ValueError):
            replay_context(ctx, "native", records, raws)

    def test_ordinary_pair_partition(self):
        ordinary = {("other", "must_not_disappear")}
        self.assertEqual(partition(list(PAIRS | ordinary), "Darwin", "all"), ordinary)
        for system in ("Linux", "Windows"):
            self.assertEqual(partition(list(ordinary), system, "all"), ordinary)
            self.assertEqual(partition_record(system)["compile_absent_ids"], sorted(PAIRS))
            with self.assertRaises(ValueError):
                partition(list(PAIRS | ordinary), system, "all")

    def test_missing_or_extra_partition(self):
        for case in CASES:
            row = (case["target"], case["test_id"])
            for rows in (PAIRS - {row}, PAIRS | {(case["target"], case["test_id"] + "_suffix")},
                         PAIRS | {("wrong_target", case["test_id"])}):
                with self.assertRaises(ValueError):
                    partition(list(rows), "Darwin", "all")

    def test_same_basename_target_collision(self):
        for case in CASES:
            filtered = 27 if case["case_id"] == "L" else 1
            good = raw({(case["target"], case["test_id"])}, filtered=filtered)
            inventory = {(case["target"], case["test_id"])} | {
                (case["target"], "inventory_" + str(index)) for index in range(filtered)}
            self.assertEqual(exact(good, 0, case, inventory), {(case["target"], case["test_id"])})
            for bad in (good.replace(case["source"].encode(), b"another.rs"),
                        good.replace(b"target/debug/deps/", b"untrusted/"), good + good):
                with self.assertRaises(ValueError):
                    exact(bad, 0, case, inventory)

    def test_exact_zero_ignored_or_other(self):
        for case in CASES:
            filtered = 27 if case["case_id"] == "L" else 1
            good = raw({(case["target"], case["test_id"])}, filtered=filtered)
            inventory = {(case["target"], case["test_id"])} | {
                (case["target"], "inventory_" + str(index)) for index in range(filtered)}
            for bad in (good.replace(b" ... ok", b" ... ignored"),
                        good.replace(case["test_id"].encode(), b"another_test"),
                        good.replace(b"1 passed", b"0 passed")):
                with self.assertRaises(ValueError):
                    exact(bad, 0, case, inventory)

    def test_native_case_missing_process(self):
        ctx, records, raws, _ = native_bundle()
        for index in (-1, -2):
            changed = records.copy()
            changed_raw = raws.copy()
            del changed[index]
            del changed_raw[index]
            with self.assertRaises(ValueError):
                replay_context(ctx, "native", changed, changed_raw)

    def test_native_not_ordinary(self):
        ctx, records, raws, _ = native_bundle()
        replace_raw(records, raws, "app", raw({(CASES[1]["target"], APP_ID)}))
        with self.assertRaises(ValueError):
            replay_context(ctx, "native", records, raws)

    def test_both_skips_preserve_all_scopes(self):
        for scope in ("all", "coverage", "host", "root", "app"):
            argv = execution(scope, 1)
            for case in CASES:
                index = argv.index(case["test_id"])
                self.assertEqual(argv[index - 1], "--skip")
        self.assertIn(APP_ID, coverage(1, 64))
        self.assertNotIn("--skip", execution("doc", 1))

    def test_child_shape_and_legacy_top(self):
        _, _, _, value = native_bundle()
        for row in value["native_cases"]:
            self.assertEqual(set(row), set(ENTRY_FIELDS))
        self.assertEqual(value["frames"], value["native_cases"][0]["child"])
        for mutate in (lambda v: v["native_cases"].pop(),
                       lambda v: v["native_cases"].reverse(),
                       lambda v: v.update(frames=None),
                       lambda v: v["native_cases"][1].update(extra=True)):
            self.reject_cases(value, mutate)

    def reject_cases(self, value, mutate):
        changed = copy.deepcopy(value)
        mutate(changed)
        with tempfile.TemporaryDirectory(dir=COPY_ROOT) as directory:
            root = Path(directory)
            write_children(root)
            with self.assertRaises(ValueError):
                validate_cases(changed, root, "Darwin")

    def test_stale_child_and_digest(self):
        _, _, _, value = native_bundle()
        for field, other in (("session_token", "old"), ("child_sha256", "0" * 64),
                             ("child_path", "evidence/other.json"), ("test_id", "other")):
            self.reject_cases(value, lambda v: v["native_cases"][1].update({field: other}))

    def test_wrong_parent_run_attempt_sha(self):
        _, _, _, value = native_bundle()
        for field, other in (("run_id", 124), ("run_attempt", 1), ("checkout_sha", "b" * 40)):
            self.reject_cases(value, lambda v: v.update({field: other}))

    def test_old_schema_has_no_success_fallback(self):
        ctx, _, raws, value = native_bundle()
        value["schema"] = "kle.d2.acceptance.v3"
        with tempfile.TemporaryDirectory(dir=COPY_ROOT) as directory:
            with self.assertRaisesRegex(ValueError, "invalid receipt identity"):
                validate(ctx, value, Path(directory), raws)
        self.assertEqual(SCHEMA, "kle.d2.acceptance.v4")

    def test_no_native_in_other_modes(self):
        for system in ("Darwin", "Linux", "Windows"):
            for mode in ("base-tests", "coverage"):
                ctx = context(system, mode)
                records, raws = bundle(ctx)
                value = receipt(ctx, records, raws)
                self.assertEqual(value["native_cases"], [])
                validate_cases(value, Path("unused"), system)
                value["native_ids"] = sorted(PAIRS)
                with self.assertRaises(ValueError):
                    validate_cases(value, Path("unused"), system)

    def test_default_feature_stays_forbidden(self):
        expected = {"default": [], "native-acceptance": ["katana-ui-core/native-ime-evidence"]}
        feature_policy({"features": expected})
        for features in (expected | {"default": ["native-acceptance"]},
                {"default": [], "native-acceptance": []}):
            with self.assertRaises(ValueError):
                feature_policy({"features": features})

    def test_zero_unit_or_partial_inventory_rejected(self):
        for value in (b"Ran 0 tests in 0.01s\n\nOK\n", b"Ran 1 test in 0.01s\n\nOK\n"):
            with self.assertRaises(ValueError):
                unit_passed(value, 0, {"test_expected.OwnerTests.test_required"})
