import json
import copy
import tempfile
import unittest
from pathlib import Path

from runner_platform import InventoryError, build_inventory, plan_native, validate_policy, validate_schema
from runner_documentation_contract import SEALED_NTFS_SOURCE, sealed_ntfs_policy_errors


def documented_policy_errors(documented, required, own_modules):
    errors = []
    expected = {source for source in required if source.split("::")[0] not in own_modules}
    if set(documented) != expected:
        errors.append("documented ID domain differs")
    shapes = {"P": (["linux", "macos", "windows"], []),
              "LW": (["linux", "windows"], []), "X": (["linux", "macos"], []),
              "G": (["linux", "windows"], ["macos"]), "M": (["macos"], [])}
    resolver_files = {"scripts/testing/git_object_sdk/test_resolver_capture_io.py",
                      "scripts/testing/git_object_sdk/test_resolver_guard.py",
                      "scripts/testing/git_object_sdk/test_resolver_zexpiry.py"}
    for source, classification in documented.items():
        if source not in required:
            continue
        entry = required[source]
        if entry["classification"] != classification:
            errors.append(f"classification differs: {source}")
            continue
        if source == SEALED_NTFS_SOURCE:
            errors.extend(sealed_ntfs_policy_errors(source, entry))
            continue
        positive, negative = shapes[classification]
        if classification == "G" and source.split("::")[0] in resolver_files:
            positive, negative = ["linux", "macos"], []
        if entry["positive_os"] != positive or entry["negative_os"] != negative:
            errors.append(f"OS domain differs: {source}")
        if set(entry["required_os"]) != set(positive + negative):
            errors.append(f"required OS differs: {source}")
    return errors


class RunnerInventoryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.testing = self.root / "scripts/testing"
        self.testing.mkdir(parents=True)
        (self.testing / "test_sample.py").write_text(
            "import unittest\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n", encoding="utf-8"
        )
        (self.testing / "support.py").write_text("VALUE = 1\n", encoding="utf-8")

    def tearDown(self):
        self.temp.cleanup()

    def policy(self, inv, systems=None):
        return {"schema_version": 1, "sources": {row["source_id"]: {
            "classification": "P",
            "required_os": systems or ["linux", "macos", "windows"],
            "positive_os": systems or ["linux", "macos", "windows"],
            "negative_os": [],
            "subtest_obligations": copy.deepcopy(row["subtest_obligations"]),
        } for row in inv["rows"]}}

    def test_builds_deterministic_diagnostic_inventory_including_support(self):
        first = build_inventory(self.root)
        self.assertEqual(first, build_inventory(self.root))
        self.assertEqual(len(first["source_manifest"]), 2)
        plan = plan_native(first, self.policy(first), "macos")
        self.assertFalse(plan["cross_os_complete"])
        self.assertEqual(plan["kind"], "native_plan")
        validate_schema(plan, "native_plan")

    def test_current_repository_policy_covers_every_static_body(self):
        import re
        repo = Path(__file__).resolve().parents[2]
        inventory = build_inventory(repo)
        policy = json.loads((repo / "scripts/testing/runner_platform/policy.json").read_text(encoding="utf-8"))
        required = validate_policy(inventory, policy)
        self.assertTrue(required)
        self.assertTrue(all(required.values()))
        current = None
        documented = {}
        for line in (repo / "docs/v0-1-0-runner-test-platform-design.md").read_text().splitlines():
            heading = re.fullmatch(r"### (scripts/testing/[^:]+)::([A-Za-z_][A-Za-z0-9_]*)", line)
            if heading:
                current = "::".join(heading.groups())
            entry = re.fullmatch(r"\| (test_[A-Za-z0-9_]+) \([0-9]+\) \| (P|LW|X|G|M) \| [LMW,]+ \|", line)
            if entry and current:
                documented[f"{current}.{entry[1]}"] = entry[2]
        self.assertTrue(documented)
        own_modules = {"scripts/testing/test_runner_platform_inventory.py",
                       "scripts/testing/test_runner_platform_collection.py",
                       "scripts/testing/test_runner_platform_collection_entry.py",
                       "scripts/testing/test_runner_platform_collection_process.py"}
        self.assertEqual(documented_policy_errors(documented, required, own_modules), [])
        for source, entry in required.items():
            if source.split("::")[0] in own_modules:
                self.assertEqual(entry["classification"], "P")
                self.assertEqual(entry["positive_os"], ["linux", "macos", "windows"])
                self.assertEqual(entry["negative_os"], [])

    def test_policy_requires_exact_ids_nonempty_unique_known_pairs(self):
        inv = build_inventory(self.root)
        good = self.policy(inv)
        self.assertEqual(len(validate_policy(inv, good)), 1)
        sample = next(iter(good["sources"]))
        valid_entry = good["sources"][sample]
        invalid = [
            {},
            {sample: {**valid_entry, "required_os": []}},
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
        inv = build_inventory(self.root)
        method = self.testing / "test_sample.py"
        method.write_text("import unittest\nclass Sample(unittest.TestCase):\n def test_two(self): pass\n", encoding="utf-8")
        changed = build_inventory(self.root)
        with self.assertRaises(InventoryError):
            validate_policy(changed, self.policy(inv))
        method.write_text("import unittest\nclass Sample(unittest.TestCase):\n def test_two(self): pass\n def test_three(self): pass\n", encoding="utf-8")
        with self.assertRaises(InventoryError):
            validate_policy(build_inventory(self.root), self.policy(inv))

    def test_rejects_source_add_remove_and_bytes_drift_via_manifest(self):
        original = build_inventory(self.root)
        (self.testing / "added.sh").write_text("true\n", encoding="utf-8")
        added = build_inventory(self.root)
        self.assertNotEqual(original["source_digest"], added["source_digest"])
        (self.testing / "added.sh").unlink()
        (self.testing / "support.py").write_text("VALUE = 2\n", encoding="utf-8")
        self.assertNotEqual(original["source_digest"], build_inventory(self.root)["source_digest"])
        (self.testing / "support.py").unlink()
        self.assertNotEqual(original["source_digest"], build_inventory(self.root)["source_digest"])

    def test_manifest_covers_workflow_justfile_and_nonpython_bytes(self):
        first = build_inventory(self.root)
        inputs = [self.root / "Justfile", self.root / ".github/workflows/runner.yml",
                  self.root / "scripts/extra/fixture.bin"]
        for path in inputs:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"original\x00")
            added = build_inventory(self.root)
            self.assertNotEqual(first["source_digest"], added["source_digest"])
            path.write_bytes(b"changed\x00")
            changed = build_inventory(self.root)
            self.assertNotEqual(added["source_digest"], changed["source_digest"])
            path.unlink()
            self.assertEqual(first["source_digest"], build_inventory(self.root)["source_digest"])

    def test_rejects_intermediate_directory_and_broken_symlinks(self):
        scripts = self.root / "scripts"
        saved = self.root / "saved"
        scripts.rename(saved)
        scripts.symlink_to(saved, target_is_directory=True)
        with self.assertRaisesRegex(InventoryError, "symlink"):
            build_inventory(self.root)
        scripts.unlink()
        saved.rename(scripts)
        (self.testing / "broken").symlink_to(self.root / "absent")
        with self.assertRaisesRegex(InventoryError, "symlink"):
            build_inventory(self.root)

    def test_prunes_generated_directories_and_rejects_symlinks(self):
        generated = self.testing / "target"
        generated.mkdir()
        (generated / "ignored.py").write_text("not valid python !!!", encoding="utf-8")
        self.assertEqual(len(build_inventory(self.root)["rows"]), 1)
        (generated / "ignored.py").unlink()
        generated.rmdir()
        target = self.root / "outside.py"
        target.write_text("VALUE = 2\n", encoding="utf-8")
        (self.testing / "linked.py").symlink_to(target)
        with self.assertRaises(InventoryError):
            build_inventory(self.root)

    def test_rejects_dynamic_and_unresolved_inheritance(self):
        path = self.testing / "test_sample.py"
        path.write_text("class Sample(Base):\n def test_one(self): pass\n", encoding="utf-8")
        with self.assertRaises(InventoryError):
            build_inventory(self.root)
        path.write_text("def load_tests(*args): return args\n", encoding="utf-8")
        with self.assertRaises(InventoryError):
            build_inventory(self.root)

    def test_main_alias_requires_exact_wrapper_and_entry(self):
        path = self.testing / "test_workspace_content_oracle_controller_ipc.py"
        path.write_text("import unittest\nclass ControllerIPC:\n def test_one(self): pass\nif __name__ == '__main__':\n from workspace_content_oracle_producer.platforms import require_controller_platform\n require_controller_platform()\n class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n unittest.main()\n", encoding="utf-8")
        row = next(row for row in build_inventory(self.root)["rows"] if row["source_id"].endswith("ControllerIPC.test_one"))
        self.assertEqual(row["collection_mode"], "main_only")
        path.write_text("class ControllerIPC:\n def test_one(self): pass\n", encoding="utf-8")
        with self.assertRaises(InventoryError):
            build_inventory(self.root)

    def test_rejects_bad_main_guard_and_platform_check_order(self):
        path = self.testing / "test_workspace_content_oracle_controller_ipc.py"
        prefix = "import unittest\nclass ControllerIPC:\n def test_one(self): pass\n"
        good_body = "    from workspace_content_oracle_producer.platforms import require_controller_platform\n    require_controller_platform()\n    class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n    unittest.main()\n"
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
        with self.assertRaises(InventoryError):
            validate_schema({"schema_version": True, "sources": {}}, "policy")
        with self.assertRaises(InventoryError):
            validate_schema({"schema_version": 1, "sources": {}, "extra": 1}, "policy")
        with self.assertRaises(InventoryError):
            validate_schema({"schema_version": 1, "sources": {"id": {"required_os": ["linux", 1]}}}, "policy")
        with self.assertRaises(InventoryError):
            validate_schema({"schema_version": 1, "sources": {"id": "linux"}}, "policy")
        alias_collision = {
            "schema_version": 1,
            "source_manifest": [],
            "source_digest": __import__("hashlib").sha256(b"[]").hexdigest(),
            "rows": [
                {"source_id": "a", "definition_hash": "0" * 64, "collection_mode": "discover", "runtime_aliases": ["same"]},
                {"source_id": "b", "definition_hash": "1" * 64, "collection_mode": "discover", "runtime_aliases": ["same"]},
            ],
        }
        with self.assertRaises(InventoryError):
            validate_schema(alias_collision, "inventory")
        unsafe = {"schema_version": 1, "source_manifest": [{"path": "scripts/testing\\evil.py", "sha256": "0" * 64}], "source_digest": "0" * 64, "rows": []}
        with self.assertRaises(InventoryError):
            validate_schema(unsafe, "inventory")
        path = self.root / "duplicate.json"
        path.write_text('{"sources":{},"sources":{}}', encoding="utf-8")
        with self.assertRaises(InventoryError):
            from runner_platform.inventory import _json
            _json(path)

    def test_rejects_inherited_generated_decorated_and_rebound_candidates(self):
        path = self.testing / "test_sample.py"
        (self.testing / "support.py").write_text("import unittest\nclass HiddenTests(unittest.TestCase):\n def test_hidden(self): pass\n", encoding="utf-8")
        variants = [
            "from support import HiddenTests\n",
            "from support import *\n",
            "from external import ImportedTests\nclass Suite(ImportedTests, unittest.TestCase): pass\n",
            "from external import ImportedTests\nclass Suite(unittest.TestCase, ImportedTests):\n def test_one(self): pass\n",
            "class Base(unittest.TestCase):\n def test_one(self): pass\nclass Suite(Base): pass\n",
            "Suite = type('Suite', (unittest.TestCase,), {'test_generated': lambda self: None})\n",
            "class Sample(unittest.TestCase):\n def test_one(self): pass\nsetattr(Sample, 'test_generated', helper)\n",
            "class Sample(unittest.TestCase):\n def test_one(self): pass\nSample.test_other: object = helper\n",
            "@replace\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n",
            "class Sample(unittest.TestCase):\n @replace\n def test_one(self): pass\n",
            "unittest = other\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n",
            "class Base(unittest.TestCase):\n def test_one(self): pass\nclass Outer:\n class Suite(Base): pass\n",
            "from .unittest import TestCase\nclass Sample(TestCase):\n def test_one(self): pass\n",
            "load_tests = lambda *args: args\n",
            "from generated import load_tests\n",
            "class Sample(unittest.TestCase):\n async def test_one(self): pass\n",
            "class Sample(unittest.TestCase):\n def test_one(self): pass\nAlias = Sample\n",
            "globals().update(make_tests())\n",
            "unittest.TestCase = object\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n",
            "def unittest(): pass\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n",
        ]
        for source in variants:
            path.write_text("import unittest\n" + source, encoding="utf-8")
            with self.assertRaises(InventoryError, msg=source):
                build_inventory(self.root)

    def test_all_five_exact_main_entries_and_rejects_unreachable_or_fake_entry(self):
        from runner_platform.common import ALIASES
        for filename, (mixin, wrapper) in ALIASES.items():
            path = self.root / filename
            prefix = f"import unittest\nclass {mixin}:\n def test_one(self): pass\n"
            guard = ("if __name__ == '__main__':\n"
                     " from workspace_content_oracle_producer.platforms import require_controller_platform\n"
                     " require_controller_platform()\n"
                     f" class {wrapper}({mixin}, unittest.TestCase): pass\n"
                     " unittest.main()\n")
            path.write_text(prefix + guard, encoding="utf-8")
            row = next(row for row in build_inventory(self.root)["rows"] if row["collection_mode"] == "main_only")
            self.assertEqual(row["runtime_aliases"], [f"__main__.{wrapper}.test_one"])
            variants = [
                guard.replace(" unittest.main()", " other.main()\n def never():\n  unittest.main()"),
                guard.replace("require_controller_platform\n", "require_controller_platform as unused\n"),
                guard.replace(" unittest.main()", " if False:\n  unittest.main()"),
                guard.replace(" unittest.main()", " pass\nelse:\n unittest.main()"),
                guard.replace(f"({mixin}, unittest.TestCase)", f"({mixin}, object)"),
                guard.replace(" unittest.main()", " unittest.main(argv=['filtered'])"),
                guard.replace(" require_controller_platform()", " require_controller_platform = stub\n require_controller_platform()"),
            ]
            for variant in variants:
                path.write_text(prefix + variant, encoding="utf-8")
                with self.assertRaises(InventoryError, msg=variant):
                    build_inventory(self.root)
            path.write_text(guard + prefix, encoding="utf-8")
            with self.assertRaises(InventoryError):
                build_inventory(self.root)
            path.unlink()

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
        obligation.update(resolution="explicit", cases=['runtime branch zero', 'runtime branch seven'])
        validate_policy(inv, good)
        obligation["context_hash"] = "0" * 64
        with self.assertRaises(InventoryError):
            validate_policy(inv, good)

    def test_native_plan_shape_digest_and_host_pair_coherence(self):
        inv = build_inventory(self.root)
        plan = plan_native(inv, self.policy(inv), "linux")
        validate_schema(plan, "native_plan")
        self.assertNotEqual(plan["inventory_digest"], inv["source_digest"])
        for mutate in (
            {"cross_os_complete": True}, {"host_os": "unknown"},
            {"required_pairs": plan["required_pairs"] * 2},
            {"required_pairs": []},
            {"required_pairs": plan["foreign_pairs"]}, {"extra": 1},
            {"kind": "inventory_diagnostic"},
        ):
            with self.assertRaises(InventoryError):
                validate_schema({**plan, **mutate}, "native_plan")
        with self.assertRaises(InventoryError):
            validate_schema(plan, "diagnostic")

    def test_nested_schema_mutations_do_not_hide_behind_invalid_ids(self):
        inv = build_inventory(self.root)
        good = self.policy(inv)
        source = next(iter(good["sources"]))
        for mutate in ({"required_os": ["linux", 1]}, {"positive_os": ["linux", "linux"]},
                       {"negative_os": ["freebsd"]}, {"extra": 1}):
            changed = copy.deepcopy(good)
            changed["sources"][source].update(mutate)
            with self.assertRaises(InventoryError):
                validate_schema(changed, "policy")
        path = self.testing / "test_workspace_content_oracle_controller_ipc.py"
        path.write_text("import unittest\nclass ControllerIPC:\n def test_one(self): pass\n def test_two(self): pass\nif __name__ == '__main__':\n from workspace_content_oracle_producer.platforms import require_controller_platform\n require_controller_platform()\n class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n unittest.main()\n", encoding="utf-8")
        inv = build_inventory(self.root)
        rows = [row for row in inv["rows"] if row["collection_mode"] == "main_only"]
        rows[1]["runtime_aliases"] = rows[0]["runtime_aliases"][:]
        with self.assertRaisesRegex(InventoryError, "duplicate runtime alias"):
            validate_schema(inv, "inventory")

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
