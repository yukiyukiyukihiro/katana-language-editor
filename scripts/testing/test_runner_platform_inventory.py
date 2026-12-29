import copy
import unittest

from runner_platform import InventoryError, build_inventory, plan_native, validate_policy, validate_schema
from runner_inventory_fixture_support import (
    documented_policy_errors,
    prepare_fixture,
    run_builds_deterministic_diagnostic_inventory,
    run_current_repository_policy_covers_every_static_body,
    run_manifest_covers_workflow_justfile_and_nonpython_bytes,
    run_main_alias_requires_exact_wrapper_and_entry,
    run_prunes_generated_directories_and_rejects_symlinks,
    run_rejects_dynamic_and_unresolved_inheritance,
    run_rejects_intermediate_directory_and_broken_symlinks,
    run_rejects_same_count_replacement_and_new_method,
    run_rejects_source_add_remove_and_bytes_drift_via_manifest,
)
from runner_inventory_schema_support import (
    run_all_five_exact_main_entries_and_rejects_unreachable_or_fake_entry,
    run_native_plan_shape_digest_and_host_pair_coherence,
    run_nested_schema_mutations_do_not_hide_behind_invalid_ids,
    run_rejects_inherited_generated_decorated_and_rebound_candidates,
    run_strict_schema_and_duplicate_json_keys,
)


class RunnerInventoryTests(unittest.TestCase):
    def setUp(self):
        prepare_fixture(self)

    def tearDown(self):
        self.temp.cleanup()

    def policy(self, inv, systems=None):
        return {"schema_version": 1, "sources": {row["source_id"]: {
            "classification": "P", "required_os": systems or ["linux", "macos", "windows"],
            "positive_os": systems or ["linux", "macos", "windows"], "negative_os": [],
            "subtest_obligations": copy.deepcopy(row["subtest_obligations"]),
        } for row in inv["rows"]}}

    def test_builds_deterministic_diagnostic_inventory_including_support(self):
        run_builds_deterministic_diagnostic_inventory(self)

    def test_current_repository_policy_covers_every_static_body(self):
        run_current_repository_policy_covers_every_static_body(self)

    def test_policy_requires_exact_ids_nonempty_unique_known_pairs(self):
        inv = build_inventory(self.root)
        good = self.policy(inv)
        self.assertEqual(len(validate_policy(inv, good)), 1)
        sample = next(iter(good["sources"]))
        valid_entry = good["sources"][sample]
        invalid = [
            {}, {sample: {**valid_entry, "required_os": []}},
            {sample: {**valid_entry, "required_os": ["linux", "linux"]}},
            {sample: {**valid_entry, "required_os": ["freebsd"]}},
            {sample: {**valid_entry, "positive_os": ["macos"]}},
            {sample: {**valid_entry, "positive_os": []}},
            {sample: {**valid_entry, "required_os": ["macos"], "positive_os": ["macos"], "negative_os": ["linux"]}},
            {sample: {**valid_entry, "negative_os": ["linux"]}},
            {sample: {**valid_entry, "subtest_obligations": ["invented"]}},
        ]
        for sources in invalid:
            with self.subTest(sources=sources), self.assertRaises(InventoryError):
                validate_policy(inv, {"schema_version": 1, "sources": sources})

    def test_rejects_same_count_replacement_and_new_method(self):
        run_rejects_same_count_replacement_and_new_method(self)

    def test_rejects_source_add_remove_and_bytes_drift_via_manifest(self):
        run_rejects_source_add_remove_and_bytes_drift_via_manifest(self)

    def test_manifest_covers_workflow_justfile_and_nonpython_bytes(self):
        run_manifest_covers_workflow_justfile_and_nonpython_bytes(self)

    def test_rejects_intermediate_directory_and_broken_symlinks(self):
        run_rejects_intermediate_directory_and_broken_symlinks(self)

    def test_prunes_generated_directories_and_rejects_symlinks(self):
        run_prunes_generated_directories_and_rejects_symlinks(self)

    def test_rejects_dynamic_and_unresolved_inheritance(self):
        run_rejects_dynamic_and_unresolved_inheritance(self)

    def test_main_alias_requires_exact_wrapper_and_entry(self):
        run_main_alias_requires_exact_wrapper_and_entry(self)

    def test_rejects_bad_main_guard_and_platform_check_order(self):
        path = self.testing / "test_workspace_content_oracle_controller_ipc.py"
        prefix = "import unittest\nclass ControllerIPC:\n def test_one(self): pass\n"
        good_body = ("    from workspace_content_oracle_producer.platforms import require_controller_platform\n"
                     "    require_controller_platform()\n    class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n"
                     "    unittest.main()\n")
        variants = [
            "if __name__ != '__main__':\n" + good_body,
            "if __name__ == '__main__':\n    from workspace_content_oracle_producer.platforms import require_controller_platform\n    require_controller_platform()\n    class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\nunittest.main()\n",
            "if __name__ == '__main__':\n    class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n" + good_body.split("    class LocalControllerIPC", 1)[0] + "    unittest.main()\n",
            "if __name__ == '__main__':\n    class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n    from workspace_content_oracle_producer.platforms import require_controller_platform\n    require_controller_platform()\n    unittest.main()\n",
        ]
        for guard in variants:
            path.write_text(prefix + guard, encoding="utf-8")
            with self.subTest(guard=guard), self.assertRaises(InventoryError):
                build_inventory(self.root)

    def test_rejects_nested_dynamic_and_unproven_test_definitions(self):
        path = self.testing / "test_sample.py"
        invalid_sources = [
            "class Outer:\n class Inner(unittest.TestCase):\n  def test_nested(self): pass\n",
            "def __getattr__(name): return object()\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n",
            "import unittest\nclass ImportedBase: pass\nclass Sample(ImportedBase):\n def test_one(self): pass\n",
            "import unittest\nclass Sample(unittest.TestCase):\n def test_one(self): pass\nSample.test_dynamic = make_test()\n",
            "import unittest\nclass Sample(unittest.TestCase):\n def test_one(self): pass\nclass Generated(type('Generated', (), {})): pass\n",
        ]
        for source in invalid_sources:
            path.write_text(source, encoding="utf-8")
            with self.subTest(source=source), self.assertRaises(InventoryError):
                build_inventory(self.root)

    def test_strict_schema_and_duplicate_json_keys(self):
        run_strict_schema_and_duplicate_json_keys(self)

    def test_rejects_inherited_generated_decorated_and_rebound_candidates(self):
        run_rejects_inherited_generated_decorated_and_rebound_candidates(self)

    def test_all_five_exact_main_entries_and_rejects_unreachable_or_fake_entry(self):
        run_all_five_exact_main_entries_and_rejects_unreachable_or_fake_entry(self)

    def test_literal_subtest_values_and_branch_drift_are_enforced(self):
        path = self.testing / "test_sample.py"
        source = "import unittest\nclass Sample(unittest.TestCase):\n def test_one(self):\n  for code in (0, 7):\n   with self.subTest(code=code): pass\n"
        path.write_text(source, encoding="utf-8")
        inv = build_inventory(self.root)
        item = inv["rows"][0]["subtest_obligations"][0]
        self.assertEqual(item["resolution"], "literal")
        self.assertEqual(item["cases"], ['{"code":0}', '{"code":7}'])
        good = self.policy(inv)
        validate_policy(inv, good)
        path.write_text(source.replace("(0, 7)", "(0, 9)"), encoding="utf-8")
        with self.assertRaises(InventoryError):
            validate_policy(build_inventory(self.root), good)
        invalid = copy.deepcopy(good)
        next(iter(invalid["sources"].values()))["subtest_obligations"][0]["cases"].pop()
        with self.assertRaises(InventoryError):
            validate_policy(inv, invalid)
        path.write_text(source.replace("for code in (0, 7):", "codes = [0]\n  codes.append(7)\n  for code in codes:"), encoding="utf-8")
        mutated = build_inventory(self.root)
        self.assertEqual(mutated["rows"][0]["subtest_obligations"][0]["resolution"], "unresolved")
        with self.assertRaises(InventoryError):
            validate_policy(mutated, self.policy(mutated))

    def test_unresolved_subtests_require_source_bound_explicit_cases(self):
        path = self.testing / "test_sample.py"
        path.write_text("import unittest\nclass Sample(unittest.TestCase):\n def test_one(self):\n  for code in runtime_values():\n   with self.subTest(code=code): pass\n", encoding="utf-8")
        inv = build_inventory(self.root)
        good = self.policy(inv)
        with self.assertRaises(InventoryError):
            validate_policy(inv, good)
        obligation = next(iter(good["sources"].values()))["subtest_obligations"][0]
        obligation.update(resolution="explicit", cases=["runtime branch zero", "runtime branch seven"])
        validate_policy(inv, good)
        obligation["context_hash"] = "0" * 64
        with self.assertRaises(InventoryError):
            validate_policy(inv, good)

    def test_native_plan_shape_digest_and_host_pair_coherence(self):
        run_native_plan_shape_digest_and_host_pair_coherence(self)

    def test_nested_schema_mutations_do_not_hide_behind_invalid_ids(self):
        run_nested_schema_mutations_do_not_hide_behind_invalid_ids(self)

    def test_duplicate_subtest_and_unknown_nested_fields_are_rejected(self):
        path = self.testing / "test_sample.py"
        path.write_text("import unittest\nclass Sample(unittest.TestCase):\n def test_one(self):\n  with self.subTest(code=0): pass\n", encoding="utf-8")
        inv = build_inventory(self.root)
        good = self.policy(inv)
        obligation = next(iter(good["sources"].values()))["subtest_obligations"][0]
        obligation["cases"] *= 2
        with self.assertRaises(InventoryError):
            validate_schema(good, "policy")
        inv["rows"][0]["subtest_obligations"][0]["unknown"] = True
        with self.assertRaises(InventoryError):
            validate_schema(inv, "inventory")


if __name__ == "__main__":
    unittest.main()
