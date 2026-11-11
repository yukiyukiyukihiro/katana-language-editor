"""Real producer/receipt replay on synthetic bytes; never native or API evidence."""

import copy
from pathlib import Path
import tempfile

from .contract import strict_json
from .d08_replay_fixtures import COPY_ROOT, DIRECTORY, bundle, context, normal_rows, receipt, replace_raw, rows_for, validate
from .d08_replay_raw import PREFIX, SYSTEMS, expected, raw
from .execution import replay_context
from .units import extra_ids, unit_ids

METHODS = (
    "test_independent_literal_table", "test_linux_list_and_pass", "test_darwin_list_and_pass",
    "test_windows_list_and_pass", "test_each_required_id_missing_from_list",
    "test_each_required_id_missing_from_pass", "test_wrong_os_ids", "test_wrong_binary",
    "test_unknown_os", "test_unknown_id", "test_duplicate_list_id", "test_duplicate_pass_id",
    "test_non_ok_pass", "test_filtered_required_id", "test_list_footer_count", "test_result_count",
    "test_nonzero_process_exit", "test_producer_consumer_base_tests_all_os",
    "test_producer_consumer_coverage_all_os", "test_producer_consumer_native_and_component_base",
    "test_producer_rejects_missing_evidence", "test_consumer_rejects_missing_with_rehashed_records",
    "test_consumer_rejects_source_table_drift", "test_consumer_rejects_missing_process_proof",
    "test_closed_unit_ids_and_policy",
)


def drop(ctx, records, raws, item):
    scope = {"base-tests": "all", "coverage": "coverage", "native": "host"}[ctx["args"].mode]
    for listing in (True, False):
        label = scope + "-list" if listing else scope
        replace_raw(records, raws, label, raw(rows_for(ctx, scope, listing) - {item}, listing=listing))


class BoundaryCases:
    def __init__(self, case):
        self.case = case

    def positive(self, system, mode):
        ctx = context(system, mode)
        records, raws = bundle(ctx)
        if mode == "native":
            normal, native, _, _ = replay_context(ctx, "component-base", records[:-2], raws[:-2])
            self.case.assertEqual(normal, normal_rows(ctx))
            self.case.assertFalse(native)
        value = receipt(ctx, records, raws)
        actual = {tuple(row) for row in value["normal_ids"] if row[1].startswith(PREFIX)}
        self.case.assertEqual(actual, expected(system))
        with tempfile.TemporaryDirectory(prefix="d08-pure-receipt-", dir=COPY_ROOT) as directory:
            self.case.assertEqual(validate(ctx, value, Path(directory), raws), value)

    def missing_producer(self):
        for system in ("Linux", "Darwin"):
            modes = ("base-tests", "coverage", "native") if system == "Darwin" else ("base-tests", "coverage")
            for mode in modes:
                ctx = context(system, mode)
                for item in sorted(expected(system)):
                    records, raws = bundle(ctx)
                    drop(ctx, records, raws, item)
                    with self.case.assertRaisesRegex(ValueError, "D08 compiled"):
                        receipt(ctx, records, raws)

    def missing_consumer(self):
        for system in ("Linux", "Darwin"):
            modes = ("base-tests", "coverage", "native") if system == "Darwin" else ("base-tests", "coverage")
            for mode in modes:
                ctx = context(system, mode)
                for item in sorted(expected(system)):
                    records, raws = bundle(ctx)
                    value = receipt(ctx, records, raws)
                    drop(ctx, records, raws, item)
                    value["records"] = records
                    value["normal_ids"].remove(list(item))
                    with tempfile.TemporaryDirectory(prefix="d08-forged-raw-", dir=COPY_ROOT) as directory:
                        with self.case.assertRaisesRegex(ValueError, "D08 compiled"):
                            validate(ctx, value, Path(directory), raws)

    def source_drift(self):
        ctx = context("Linux", "coverage")
        records, raws = bundle(ctx)
        value = receipt(ctx, records, raws)
        changed = copy.deepcopy(ctx)
        changed["sources"]["scripts/testing/host_d08_capability.json"] = "0" * 64
        with tempfile.TemporaryDirectory(prefix="d08-source-drift-", dir=COPY_ROOT) as directory:
            with self.case.assertRaisesRegex(ValueError, "current source mismatch"):
                validate(changed, value, Path(directory), raws)

    def missing_process(self):
        for system in SYSTEMS:
            ctx = context(system, "coverage")
            records, raws = bundle(ctx)
            value = receipt(ctx, records, raws)
            value["records"] = records[:-1]
            with tempfile.TemporaryDirectory(prefix="d08-missing-proof-", dir=COPY_ROOT) as directory:
                with self.case.assertRaisesRegex(ValueError, "incomplete processes"):
                    validate(ctx, value, Path(directory), raws[:-1])

    def unit_domain(self):
        prefix = "test_d2_native_vtwo_d08.D08ReplayTests."
        required = {prefix + method for method in METHODS}
        actual = {item for item in unit_ids() if item.startswith(prefix)}
        self.case.assertEqual(len(required), 25)
        self.case.assertEqual(actual, required)
        policy = strict_json((DIRECTORY.parent / "runner_platform/policy.json").read_bytes())["sources"]
        for method in METHODS:
            key = "scripts/testing/test_d2_native_vtwo_d08.py::D08ReplayTests." + method
            self.case.assertEqual(policy[key]["classification"], "P")
            self.case.assertEqual(policy[key]["required_os"], ["linux", "macos", "windows"])
        self.closed_owner()

    def closed_owner(self):
        suite = dict(module="test_d2_native_vtwo_d08", **{"class": "D08ReplayTests"}, methods=list(METHODS))
        self.case.assertEqual(len(extra_ids([suite])), 25)
        for change in ({"module": "test_d2_native_vtwo_d09"}, {"class": "D09ReplayTests"},
                       {"class": "OtherTests"}, {"methods": ["test_case2"]},
                       {"methods": [METHODS[0], METHODS[0]]}):
            with self.case.assertRaises(ValueError):
                extra_ids([dict(suite, **change)])
