"""Sequential real finite tempFS regressions. No checkout tests are imported."""

import hashlib
import json
import os
from pathlib import Path
import sys
import unittest
from runner_platform import native_reporter as legacy
from runner_platform.inventory import build_inventory
from runner_platform.common import InventoryError, digest
from runner_platform import native_callback_callers as callback_callers
from runner_platform import native_callback_unit as callback_unit
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform import native_callback_paths as paths
from runner_platform.sources import source_files
from runner_platform.native_callback_test_support import Fixture, plain
from callback_assertions import CallbackFixture


class CallbackTests(CallbackFixture, unittest.TestCase):
    def test_01_outer_callback_inner_existing_observer(self):
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        outer = self.fixture("outer_inner")
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        output = []
        outer.inject(inner_bridge=catalog.inner_bridge, INNER_BUNDLE=bundle, INNER_OUTPUT=output)
        old_active = legacy._active
        observed = outer.observe()
        self.complete(observed)
        self.assertEqual(len(output), 1)
        self.assertTrue(output[0]["events_complete"])
        self.assertTrue(output[0]["owned_before_restore"])
        self.assertIsNone(output[0]["restore_error"])
        self.assertTrue(output[0]["restored_identity"])
        self.assertIs(legacy._active, old_active)
        self.assertIsNone(sys.getprofile())
        (outer.root / "inner-full-payload.json").write_text(json.dumps(plain(output[0]), indent=2) + "\n")
        with self.assertRaises(TypeError):
            observed["counts"]["testsRun"] = 7

    def test_00_fixture_source_bytes_are_utf8_lf(self):
        catalog_source = catalog.CATALOG["plain"]["test_tiny"]
        catalog_fixture = self.fixture("plain")
        catalog_raw = (catalog_fixture.root / "scripts/testing/test_tiny.py").read_bytes()
        self.assertEqual(catalog_raw, catalog_source.encode("utf-8"))
        self.assertEqual(catalog_raw.decode("utf-8"), catalog_source)
        self.assertNotIn(b"\r\n", catalog_raw)
        self.assertEqual(catalog.hashes("plain")["scripts/testing/test_tiny.py"],
                         "a05b1059fd2b0f0e289cc70602a606b4ccf77f8ebbec99df7b664c37cb3eae46")
        self.assertEqual(hashlib.sha256(catalog_raw).hexdigest(),
                         "a05b1059fd2b0f0e289cc70602a606b4ccf77f8ebbec99df7b664c37cb3eae46")

        source = 'import unittest\nclass Sample(unittest.TestCase):\n    text = "日本語"\n    def test_ok(self):\n        pass\n'
        fixture = self.fixture(sources={"test_non_ascii": source})
        raw = (fixture.root / "scripts/testing/test_non_ascii.py").read_bytes()
        self.assertEqual(raw, source.encode("utf-8"))
        self.assertEqual(raw.decode("utf-8"), source)
        self.assertNotIn(b"\r\n", raw)
        self.assertEqual(
            hashlib.sha256(raw).hexdigest(),
            "73cdaff92588e001186bf1c3d94e98fb0241442180e38f33a077291a0051b5a2",
        )

    def test_02_forged_callbacks_helper_and_clone(self):
        for review in ("forged", "forged_start", "forged_skip", "clone_skip", "unknown_helper"):
            with self.subTest(review=review):
                observed = self.fixture(review).observe()
                self.refused(observed)
                self.assertTrue(any("caller_" in error for error in observed["producer_errors"]))
                self.assertEqual(observed["super_callback_counts"], observed["super_completed_counts"])

    def test_03_standard_skip_columns(self):
        for review in ("class_skip", "method_skip", "setup_skip", "body_skip", "teardown_skip", "cleanup_skip"):
            with self.subTest(review=review):
                observed = self.fixture(review).observe()
                self.complete(observed)
                self.assertFalse(observed["execution_success"])
                self.assertEqual(observed["counts"]["skipped"], 1)
                row = next(row for row in observed["caller_evidence"] if row["callback"] == "addSkip")
                expected = "decorator_skip_run_addSkip" if review in ("class_skip", "method_skip") else "outcome_skip"
                self.assertEqual(row["route"], expected)

    def test_04_outcomes_and_all_six_retention_channels(self):
        mapping = {"failure": "failures", "error": "errors", "expected": "expectedFailures", "unexpected": "unexpectedSuccesses"}
        for review, channel in mapping.items():
            with self.subTest(review=review):
                observed = self.fixture(review).observe()
                self.complete(observed)
                self.assertEqual(observed["result_counts"][channel]["attempted"], 1)
                self.assertEqual(observed["result_counts"][channel]["retained"], 1)
                self.assertEqual(observed["result_counts"]["collectedDurations"]["attempted"], 1)
                self.assertFalse(observed["execution_success"])

    def test_05_all_holder_error_skip_owner_columns(self):
        for review in sorted(key for key in catalog.CATALOG if key.startswith("holder_")):
            with self.subTest(review=review):
                observed = self.fixture(review).observe()
                self.assertTrue(observed["counts_complete"])
                self.assertTrue(observed["postflight_complete"])
                self.assertTrue(observed["result_retention_complete"])
                harness = [event for event in observed["events"] if event["kind"] == "harness"]
                self.assertTrue(harness)
                scope = "class" if "_class_" in review else "module"
                outcome = "skip" if "_skip_" in review else "error"
                self.assertTrue(all(event["scope"] == scope and event["outcome"] == outcome for event in harness))
                owner = "scripts/testing/test_holder_a.py" + ("::Sample" if scope == "class" else "")
                self.assertTrue(all(event["owner"] == owner for event in harness))
                expected = 1
                if "cleanup1" in review:
                    expected = 3 if scope == "class" and "_setup_" in review else 2 if scope == "class" else 2 if "_setup_" in review else 1
                self.assertEqual(len(harness), expected)
                self.assertEqual(observed["super_callback_counts"], observed["super_completed_counts"])
                self.assertFalse(any("caller" in error for error in observed["producer_errors"]))
                self.assertFalse(observed["execution_success"])
                if "_setup_" in review:
                    self.refused(observed)
                    self.assertTrue(observed["unobserved_native_source_ids"])
                else:
                    self.complete(observed)


class CallbackPortabilityTests(unittest.TestCase):
    def test_module_derived_root_is_cwd_independent(self):
        expected = Path(__file__).resolve().parent.parent.parent
        before = Path.cwd()
        temporary = paths.new_fixture_root("cwd-")
        try:
            os.chdir(temporary)
            self.assertEqual(paths.repo_root(), expected)
            self.assertEqual(paths.fixture_parent(), expected / "tmp/acceptance/native-callback-unit")
        finally:
            os.chdir(before)

    def test_fixture_generation_does_not_change_source_inventory(self):
        root = paths.repo_root()
        before_files = [(str(path.relative_to(root)), digest(path.read_bytes())) for path in source_files(root)]
        before_inventory = build_inventory(root)
        fixture = Fixture()
        self.addCleanup(fixture.close)
        self.assertTrue(fixture.observe()["finished"])
        self.assertEqual(before_files, [(str(path.relative_to(root)), digest(path.read_bytes()))
                                        for path in source_files(root)])
        self.assertEqual(before_inventory, build_inventory(root))
        self.assertEqual(fixture.root.parent, root / "tmp/acceptance/native-callback-unit")

    def test_exclusive_roots_and_invalid_prefix_refusal(self):
        first = paths.new_fixture_root("exclusive-")
        second = paths.new_fixture_root("exclusive-")
        self.assertNotEqual(first, second)
        self.assertTrue(paths.is_fixture_root(first))
        self.assertTrue(paths.is_fixture_root(second))
        with self.assertRaises(InventoryError):
            paths.new_fixture_root("../outside")
        with self.assertRaises(InventoryError):
            paths.new_fixture_root("/outside")

    def test_external_and_symlink_roots_refused(self):
        root = paths.new_fixture_root("symlink-")
        link = root / "alias"
        link.symlink_to(root, target_is_directory=True)
        self.assertFalse(paths.is_fixture_root(link))
        self.assertFalse(paths.is_fixture_root(paths.repo_root()))
        self.assertFalse(paths.is_fixture_root(root / ".."))

    def test_no_generic_imports_or_package_fixture_output(self):
        self.assertFalse((Path(callback_unit.__file__).parent / "fixtures").exists())
        self.assertNotIn("callback_unit", sys.modules)
        self.assertNotIn("callback_binding", sys.modules)
        self.assertNotIn("callback_callers", sys.modules)
        self.assertNotIn("closure_contract", sys.modules)
        self.assertNotIn("fixture_catalog", sys.modules)
        self.assertEqual(callback_unit.__package__, "runner_platform")
        self.assertTrue(sys.dont_write_bytecode)


if __name__ == "__main__":
    unittest.main()
