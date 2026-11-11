"""Real temporary native collection, never actual-checkout admission."""

import copy
from pathlib import Path
import unittest

from runner_platform import InventoryError, validate_schema
from runner_platform.collection_contract import ADMISSION, host_os
from runner_platform.collection_test_support import CollectionFixture, SAMPLE


class CollectionTests(CollectionFixture, unittest.TestCase):
    def test_real_discovery_records_definition_without_any_body_or_fixtures(self):
        self.write("test_sample.py", SAMPLE.replace(
            " def test_one(self): MARKER.touch()",
            " @unittest.skipIf(False, 'active fixture')\n def test_one(self):\n"
            "  literal = '''embedded script\ncolumn-zero literal\n'''\n  MARKER.touch()"))
        inventory, plan = self.reviewed()
        result = self.collect(plan)
        self.assertEqual(result["kind"], "collection")
        self.assertTrue(result["collection_only"])
        self.assertFalse(result["cross_os_complete"])
        self.assertEqual(result["source_before"], inventory["source_digest"])
        self.assertEqual(result["candidates"][0]["definition_qualname"], "Sample.test_one")
        self.assertEqual(result["candidates"][0]["runtime_id"], "test_sample.Sample.test_one")
        self.assertEqual(len(result["collected_source_ids"]), 1)
        self.assertEqual(result["host_os"], host_os())
        self.assertTrue(all(child["exit"] == 0 for child in result["children"]))
        self.assertFalse((self.root / "body-marker").exists())

    def test_native_main_alias_and_foreign_assignments_use_actual_os(self):
        _, plan = self.reviewed(main=True)
        result = self.collect(plan)
        aliases = [item["runtime_id"] for item in result["candidates"]]
        self.assertEqual("__main__.LocalControllerIPC.test_one" in aliases, host_os() == "macos")
        self.assertEqual(len(result["children"]), 2 if host_os() == "macos" else 1)
        self.assertEqual(result["foreign_assignments"], plan["foreign_pairs"])
        self.assertFalse((self.root / "body-marker").exists())

    def test_foreign_discovery_is_observed_not_filtered_or_declared_executed(self):
        self.write("test_sample.py", SAMPLE.replace("import unittest", "import unittest\nimport sys")
                   .replace(" def test_one", " @unittest.skipIf(sys.platform == 'darwin', 'foreign fixture')\n def test_one"))
        self.reviewed()
        from runner_platform.collection_contract import POLICY
        from runner_platform.common import packed, read_json
        from runner_platform.inventory import build_inventory, plan_native
        policy = read_json(self.root / POLICY)
        row = next(iter(policy["sources"].values()))
        row.update(classification="LW", required_os=["linux", "windows"], positive_os=["linux", "windows"])
        (self.root / POLICY).write_bytes(packed(policy))
        self.write("test_required.py", SAMPLE.replace("Sample", "Required"))
        inventory = build_inventory(self.root)
        required = inventory["rows"][0]
        policy["sources"][required["source_id"]] = dict(classification="P", required_os=["linux", "macos", "windows"],
            positive_os=["linux", "macos", "windows"], negative_os=[], subtest_obligations=[])
        (self.root / POLICY).write_bytes(packed(policy))
        from runner_platform.collection_admission import manifest
        document = dict(schema_version=1, kind="collection_admission", review="explicit two-class fixture review",
                        files=[item for item in manifest(self.root) if item["path"] != ADMISSION])
        (self.root / ADMISSION).write_bytes(packed(document))
        plan = plan_native(build_inventory(self.root), policy, host_os())
        result = self.collect(plan)
        self.assertEqual(len(result["candidates"]), 2)
        self.assertEqual(len(result["collected_source_ids"]), 1 if host_os() == "macos" else 2)
        self.assertFalse((self.root / "body-marker").exists())

    def test_stale_hash_added_deleted_source_and_constructor_mutation_refuse_prelaunch(self):
        _, plan = self.reviewed()
        self.write("test_sample.py", SAMPLE.replace(" def setUp", " def __init__(self, name):\n  super().__init__(name)\n  self.test_one()\n def setUp"))
        with self.assertRaisesRegex(InventoryError, "admission"):
            self.collect(plan)
        self.assertFalse((self.root / "tmp/acceptance/result").exists())
        self.assertFalse((self.root / "body-marker").exists())
        self.write("test_sample.py", SAMPLE)
        self.write("new_support.py", "VALUE = 1\n")
        with self.assertRaisesRegex(InventoryError, "admission"):
            self.collect(plan)
        (self.testing / "new_support.py").unlink()
        (self.testing / "test_sample.py").unlink()
        with self.assertRaisesRegex(InventoryError, "admission"):
            self.collect(plan)

    def test_constructor_and_magic_remain_rejected_even_if_fixture_is_rehashed(self):
        self.write("test_sample.py", SAMPLE.replace(" def setUp", " def __init__(self, name):\n  super().__init__(name)\n  self.test_one()\n def setUp"))
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "constructor/magic"):
            self.collect(plan)
        self.assertFalse((self.root / "body-marker").exists())
        self.write("test_sample.py", SAMPLE.replace(" def setUp", " def __getattribute__(self, name):\n  return object.__getattribute__(self, name)\n def setUp"))
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "constructor/magic"):
            self.collect(plan)

    def test_stdlib_shadow_is_refused_before_marker_even_when_explicitly_hashed(self):
        self.write("fractions.py", "from pathlib import Path\nPath(__file__).parents[2].joinpath('shadow-marker').touch()\n")
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "stdlib shadow"):
            self.collect(plan)
        self.assertFalse((self.root / "shadow-marker").exists())
        (self.testing / "fractions.py").unlink()
        self.write("qualified_package/__init__.py", "")
        self.write("qualified_package/io.py", "VALUE = 'qualified-io'\n")
        self.write("qualified_package/fractions.py", "VALUE = 'qualified-fractions'\n")
        self.write("test_sample.py", SAMPLE + "\nimport io, qualified_package.io, qualified_package.fractions\n"
                   "assert io.__name__ == 'io'\n"
                   "assert qualified_package.io.VALUE == 'qualified-io'\n"
                   "assert qualified_package.fractions.VALUE == 'qualified-fractions'\n")
        _, plan = self.reviewed()
        result = self.collect(plan)
        self.assertEqual(len(result["collected_source_ids"]), 1)
        self.assertFalse((self.root / "shadow-marker").exists())
        self.assertFalse((self.root / "body-marker").exists())

    def test_inherited_constructor_and_loader_hook_are_refused_before_launch(self):
        self.write("constructor_support.py", "class ConstructorBase:\n def __init__(self, name):\n  self.test_one()\n")
        self.write("test_sample.py", SAMPLE.replace("class Sample(unittest.TestCase):", "from constructor_support import ConstructorBase\nclass Sample(ConstructorBase, unittest.TestCase):"))
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "constructor/magic"):
            self.collect(plan)
        self.write("test_sample.py", SAMPLE + "\ndef load_tests(loader, tests, pattern):\n raise RuntimeError('must not enter loader hook')\n")
        with self.assertRaisesRegex(InventoryError, "dynamic module definitions"):
            self.reviewed()
        self.assertFalse((self.root / "body-marker").exists())

    def test_plan_os_digest_output_exclusivity_and_schema_are_strict(self):
        _, plan = self.reviewed()
        other = copy.deepcopy(plan)
        other["host_os"] = next(value for value in ("linux", "macos", "windows") if value != host_os())
        with self.assertRaisesRegex(InventoryError, "plan differs"):
            self.collect(other)
        result = self.collect(plan)
        with self.assertRaises(FileExistsError):
            self.collect(plan)
        with self.assertRaises(InventoryError):
            from runner_platform.native import collect_native
            collect_native(self.root, plan, self.root / "outside")
        for field, value in (("collection_only", False), ("cross_os_complete", True),
                             ("pass", True), ("cleanup_complete", True), ("kind", "execution")):
            changed = dict(result)
            changed[field] = value
            with self.assertRaises(InventoryError):
                validate_schema(changed, "collection")
        with self.assertRaises(InventoryError):
            validate_schema(result, "native_plan")
        ignore = self.root / ".gitignore"
        ignore.unlink()
        ignore.symlink_to(self.root / "missing-ignore")
        with self.assertRaisesRegex(InventoryError, "symlink"):
            self.collect(plan, "symlink-ignore")
        ignore.unlink()
        ignore.write_text("tmp\n", encoding="utf-8")

    def test_import_error_unknown_missing_duplicate_alias_and_declared_skip_are_errors(self):
        self.write("test_sample.py", "import absent_collection_fixture\n" + SAMPLE)
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "child failed"):
            self.collect(plan, "import")
        self.write("support.py", "def change(module):\n module.Alias = module.Sample\n")
        self.write("test_sample.py", SAMPLE + "\nimport support, sys\nsupport.change(sys.modules[__name__])\n")
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "duplicate"):
            self.collect(plan, "duplicate")
        self.write("support.py", "def change(module):\n del module.Sample\n")
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "missing"):
            self.collect(plan, "missing")
        self.write("support.py", "def change(module):\n module.Sample.__module__ = 'wrong_alias'\n")
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "alias"):
            self.collect(plan, "alias")
        self.write("support.py", "import unittest\nclass Unknown(unittest.TestCase):\n def test_extra(self): pass\ndef change(module):\n module.Extra = Unknown\n")
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "unknown runtime definition"):
            self.collect(plan, "unknown")
        self.write("test_sample.py", SAMPLE.replace(" def test_one", " @unittest.skip('not allowed')\n def test_one"))
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "skip/expectedFailure"):
            self.collect(plan, "skip")
        self.write("test_sample.py", SAMPLE.replace(" def test_one", " @unittest.expectedFailure\n def test_one"))
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "skip/expectedFailure"):
            self.collect(plan, "expected-failure")
        self.assertFalse((self.root / "body-marker").exists())
