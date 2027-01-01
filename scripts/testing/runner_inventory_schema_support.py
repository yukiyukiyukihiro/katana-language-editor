def run_strict_schema_and_duplicate_json_keys(case):
    with case.assertRaises(case.InventoryError):
        case.validate_schema({"schema_version": True, "sources": {}}, "policy")
    with case.assertRaises(case.InventoryError):
        case.validate_schema({"schema_version": 1, "sources": {}, "extra": 1}, "policy")
    with case.assertRaises(case.InventoryError):
        case.validate_schema({"schema_version": 1, "sources": {"id": {"required_os": ["linux", 1]}}}, "policy")
    with case.assertRaises(case.InventoryError):
        case.validate_schema({"schema_version": 1, "sources": {"id": "linux"}}, "policy")
    alias_collision = {
        "schema_version": 1, "source_manifest": [], "source_digest": case.hashlib.sha256(b"[]").hexdigest(),
        "rows": [
            {"source_id": "a", "definition_hash": "0" * 64, "collection_mode": "discover", "runtime_aliases": ["same"]},
            {"source_id": "b", "definition_hash": "1" * 64, "collection_mode": "discover", "runtime_aliases": ["same"]},
        ],
    }
    with case.assertRaises(case.InventoryError):
        case.validate_schema(alias_collision, "inventory")
    unsafe = {"schema_version": 1, "source_manifest": [{"path": "scripts/testing\\evil.py", "sha256": "0" * 64}], "source_digest": "0" * 64, "rows": []}
    with case.assertRaises(case.InventoryError):
        case.validate_schema(unsafe, "inventory")
    path = case.root / "duplicate.json"
    path.write_text('{"sources":{},"sources":{}}', encoding="utf-8")
    with case.assertRaises(case.InventoryError):
        case.json_loader(path)


def run_rejects_inherited_generated_decorated_and_rebound_candidates(case):
    path = case.testing / "test_sample.py"
    (case.testing / "support.py").write_text("import unittest\nclass HiddenTests(unittest.TestCase):\n def test_hidden(self): pass\n", encoding="utf-8")
    variants = [
        "from support import HiddenTests\n", "from support import *\n",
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
        "load_tests = lambda *args: args\n", "from generated import load_tests\n",
        "class Sample(unittest.TestCase):\n async def test_one(self): pass\n",
        "class Sample(unittest.TestCase):\n def test_one(self): pass\nAlias = Sample\n",
        "globals().update(make_tests())\n", "unittest.TestCase = object\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n",
        "def unittest(): pass\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n",
    ]
    for source in variants:
        path.write_text("import unittest\n" + source, encoding="utf-8")
        with case.assertRaises(case.InventoryError, msg=source):
            case.build_inventory(case.root)


def run_all_five_exact_main_entries_and_rejects_unreachable_or_fake_entry(case):
    from runner_platform.common import ALIASES

    for filename, (mixin, wrapper) in ALIASES.items():
        path = case.root / filename
        prefix = f"import unittest\nclass {mixin}:\n def test_one(self): pass\n"
        guard = ("if __name__ == '__main__':\n"
                 " from workspace_content_oracle_producer.platforms import require_controller_platform\n"
                 " require_controller_platform()\n"
                 f" class {wrapper}({mixin}, unittest.TestCase): pass\n"
                 " unittest.main()\n")
        path.write_text(prefix + guard, encoding="utf-8")
        row = next(row for row in case.build_inventory(case.root)["rows"] if row["collection_mode"] == "main_only")
        case.assertEqual(row["runtime_aliases"], [f"__main__.{wrapper}.test_one"])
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
            with case.assertRaises(case.InventoryError, msg=variant):
                case.build_inventory(case.root)
        path.write_text(guard + prefix, encoding="utf-8")
        with case.assertRaises(case.InventoryError):
            case.build_inventory(case.root)
        path.unlink()


def run_native_plan_shape_digest_and_host_pair_coherence(case):
    inv = case.build_inventory(case.root)
    plan = case.plan_native(inv, case.policy(inv), "linux")
    case.validate_schema(plan, "native_plan")
    case.assertNotEqual(plan["inventory_digest"], inv["source_digest"])
    for mutate in (
        {"cross_os_complete": True}, {"host_os": "unknown"},
        {"required_pairs": plan["required_pairs"] * 2}, {"required_pairs": []},
        {"required_pairs": plan["foreign_pairs"]}, {"extra": 1},
        {"kind": "inventory_diagnostic"},
    ):
        with case.assertRaises(case.InventoryError):
            case.validate_schema({**plan, **mutate}, "native_plan")
    with case.assertRaises(case.InventoryError):
        case.validate_schema(plan, "diagnostic")


def run_nested_schema_mutations_do_not_hide_behind_invalid_ids(case):
    inv = case.build_inventory(case.root)
    good = case.policy(inv)
    source = next(iter(good["sources"]))
    for mutate in ({"required_os": ["linux", 1]}, {"positive_os": ["linux", "linux"]},
                   {"negative_os": ["freebsd"]}, {"extra": 1}):
        changed = case.copy.deepcopy(good)
        changed["sources"][source].update(mutate)
        with case.assertRaises(case.InventoryError):
            case.validate_schema(changed, "policy")
    path = case.testing / "test_workspace_content_oracle_controller_ipc.py"
    path.write_text("import unittest\nclass ControllerIPC:\n def test_one(self): pass\n def test_two(self): pass\nif __name__ == '__main__':\n from workspace_content_oracle_producer.platforms import require_controller_platform\n require_controller_platform()\n class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n unittest.main()\n", encoding="utf-8")
    inv = case.build_inventory(case.root)
    rows = [row for row in inv["rows"] if row["collection_mode"] == "main_only"]
    rows[1]["runtime_aliases"] = rows[0]["runtime_aliases"][:]
    with case.assertRaisesRegex(case.InventoryError, "duplicate runtime alias"):
        case.validate_schema(inv, "inventory")
