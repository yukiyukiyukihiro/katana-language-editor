import copy
import hashlib
import json
import tempfile
from pathlib import Path

from runner_documentation_contract import SEALED_NTFS_SOURCE, sealed_ntfs_policy_errors


def prepare_fixture(case):
    case.temp = tempfile.TemporaryDirectory()
    case.root = Path(case.temp.name)
    case.repo = Path(__file__).resolve().parents[2]
    case.testing = case.root / "scripts/testing"
    case.testing.mkdir(parents=True)
    (case.testing / "test_sample.py").write_text(
        "import unittest\nclass Sample(unittest.TestCase):\n def test_one(self): pass\n", encoding="utf-8"
    )
    (case.testing / "support.py").write_text("VALUE = 1\n", encoding="utf-8")
    from runner_platform import InventoryError, build_inventory, plan_native, validate_policy, validate_schema
    case.build_inventory = build_inventory
    case.plan_native = plan_native
    case.validate_policy = validate_policy
    case.validate_schema = validate_schema
    case.InventoryError = InventoryError
    case.json = json
    case.copy = copy
    case.hashlib = hashlib
    from runner_platform.inventory import _json
    case.json_loader = _json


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


def run_builds_deterministic_diagnostic_inventory(case):
    first = case.build_inventory(case.root)
    case.assertEqual(first, case.build_inventory(case.root))
    case.assertEqual(len(first["source_manifest"]), 2)
    plan = case.plan_native(first, case.policy(first), "macos")
    case.assertFalse(plan["cross_os_complete"])
    case.assertEqual(plan["kind"], "native_plan")
    case.validate_schema(plan, "native_plan")


def run_current_repository_policy_covers_every_static_body(case):
    import re

    repo = case.repo
    inventory = case.build_inventory(repo)
    policy = case.json.loads((repo / "scripts/testing/runner_platform/policy.json").read_text(encoding="utf-8"))
    required = case.validate_policy(inventory, policy)
    case.assertTrue(required)
    case.assertTrue(all(required.values()))
    current = None
    documented = {}
    for line in (repo / "docs/v0-1-0-runner-test-platform-design.md").read_text().splitlines():
        heading = re.fullmatch(r"### (scripts/testing/[^:]+)::([A-Za-z_][A-Za-z0-9_]*)", line)
        if heading:
            current = "::".join(heading.groups())
        entry = re.fullmatch(r"\| (test_[A-Za-z0-9_]+) \([0-9]+\) \| (P|LW|X|G|M) \| [LMW,]+ \|", line)
        if entry and current:
            documented[f"{current}.{entry[1]}"] = entry[2]
    case.assertTrue(documented)
    own_modules = {"scripts/testing/test_runner_platform_inventory.py",
                   "scripts/testing/test_runner_platform_collection.py",
                   "scripts/testing/test_runner_platform_collection_entry.py",
                   "scripts/testing/test_runner_platform_collection_process.py"}
    case.assertEqual(documented_policy_errors(documented, required, own_modules), [])
    for source, entry in required.items():
        if source.split("::")[0] in own_modules:
            case.assertEqual(entry["classification"], "P")
            case.assertEqual(entry["positive_os"], ["linux", "macos", "windows"])
            case.assertEqual(entry["negative_os"], [])


def run_rejects_same_count_replacement_and_new_method(case):
    inv = case.build_inventory(case.root)
    method = case.testing / "test_sample.py"
    method.write_text("import unittest\nclass Sample(unittest.TestCase):\n def test_two(self): pass\n", encoding="utf-8")
    changed = case.build_inventory(case.root)
    with case.assertRaises(case.InventoryError):
        case.validate_policy(changed, case.policy(inv))
    method.write_text("import unittest\nclass Sample(unittest.TestCase):\n def test_two(self): pass\n def test_three(self): pass\n", encoding="utf-8")
    with case.assertRaises(case.InventoryError):
        case.validate_policy(case.build_inventory(case.root), case.policy(inv))


def run_rejects_source_add_remove_and_bytes_drift_via_manifest(case):
    original = case.build_inventory(case.root)
    (case.testing / "added.sh").write_text("true\n", encoding="utf-8")
    added = case.build_inventory(case.root)
    case.assertNotEqual(original["source_digest"], added["source_digest"])
    (case.testing / "added.sh").unlink()
    (case.testing / "support.py").write_text("VALUE = 2\n", encoding="utf-8")
    case.assertNotEqual(original["source_digest"], case.build_inventory(case.root)["source_digest"])
    (case.testing / "support.py").unlink()
    case.assertNotEqual(original["source_digest"], case.build_inventory(case.root)["source_digest"])


def run_manifest_covers_workflow_justfile_and_nonpython_bytes(case):
    first = case.build_inventory(case.root)
    inputs = [case.root / "Justfile", case.root / ".github/workflows/runner.yml",
              case.root / "scripts/extra/fixture.bin"]
    for path in inputs:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b"original\x00")
        added = case.build_inventory(case.root)
        case.assertNotEqual(first["source_digest"], added["source_digest"])
        path.write_bytes(b"changed\x00")
        changed = case.build_inventory(case.root)
        case.assertNotEqual(added["source_digest"], changed["source_digest"])
        path.unlink()
        case.assertEqual(first["source_digest"], case.build_inventory(case.root)["source_digest"])


def run_rejects_intermediate_directory_and_broken_symlinks(case):
    scripts = case.root / "scripts"
    saved = case.root / "saved"
    scripts.rename(saved)
    scripts.symlink_to(saved, target_is_directory=True)
    with case.assertRaisesRegex(case.InventoryError, "symlink"):
        case.build_inventory(case.root)
    scripts.unlink()
    saved.rename(scripts)
    (case.testing / "broken").symlink_to(case.root / "absent")
    with case.assertRaisesRegex(case.InventoryError, "symlink"):
        case.build_inventory(case.root)


def run_prunes_generated_directories_and_rejects_symlinks(case):
    generated = case.testing / "target"
    generated.mkdir()
    (generated / "ignored.py").write_text("not valid python !!!", encoding="utf-8")
    case.assertEqual(len(case.build_inventory(case.root)["rows"]), 1)
    (generated / "ignored.py").unlink()
    generated.rmdir()
    target = case.root / "outside.py"
    target.write_text("VALUE = 2\n", encoding="utf-8")
    (case.testing / "linked.py").symlink_to(target)
    with case.assertRaises(case.InventoryError):
        case.build_inventory(case.root)


def run_rejects_dynamic_and_unresolved_inheritance(case):
    path = case.testing / "test_sample.py"
    path.write_text("class Sample(Base):\n def test_one(self): pass\n", encoding="utf-8")
    with case.assertRaises(case.InventoryError):
        case.build_inventory(case.root)
    path.write_text("def load_tests(*args): return args\n", encoding="utf-8")
    with case.assertRaises(case.InventoryError):
        case.build_inventory(case.root)


def run_main_alias_requires_exact_wrapper_and_entry(case):
    path = case.testing / "test_workspace_content_oracle_controller_ipc.py"
    path.write_text("import unittest\nclass ControllerIPC:\n def test_one(self): pass\nif __name__ == '__main__':\n from workspace_content_oracle_producer.platforms import require_controller_platform\n require_controller_platform()\n class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n unittest.main()\n", encoding="utf-8")
    row = next(row for row in case.build_inventory(case.root)["rows"] if row["source_id"].endswith("ControllerIPC.test_one"))
    case.assertEqual(row["collection_mode"], "main_only")
    path.write_text("class ControllerIPC:\n def test_one(self): pass\n", encoding="utf-8")
    with case.assertRaises(case.InventoryError):
        case.build_inventory(case.root)
