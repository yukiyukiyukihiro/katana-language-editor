"""承認済み原本と分割後の実ファイルの独立照合。"""

import ast
from collections import Counter
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/testing"))

from git_object_sdk.prefixedsupport import fixture_partitions as parts
from git_object_sdk.prefixedsupport import fixture_source_repairs as repairs
from git_object_sdk.prefixedsupport import retained_controls as controls
from git_object_sdk.prefixedsupport.reviewed_sources import verified_sources


def methods(tree, owner):
    cls, = [node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == owner]
    return {node.name: node for node in cls.body
            if isinstance(node, ast.FunctionDef) and node.name.startswith("test_")}


def cases(tree):
    for cls in tree.body:
        if isinstance(cls, ast.ClassDef):
            for name, method in methods(tree, cls.name).items():
                calls = tuple(ast.dump(n) for n in ast.walk(method) if isinstance(n, ast.Call)
                              and isinstance(n.func, ast.Attribute) and n.func.attr == "subTest")
                yield cls.name, name, calls


def assertions(tree):
    return Counter(n.func.attr for n in ast.walk(tree) if isinstance(n, ast.Call)
                   and isinstance(n.func, ast.Attribute) and
                   (n.func.attr.startswith("assert") or n.func.attr == "fail"))


class PartitionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        manifest, raw = repairs.load_manifest(ROOT)
        cls.original = repairs.baseline_rows(raw)
        cls.repairs = {row["path"]: row for row in manifest["entries"]}

    def test_historical_domain_and_canonical_repairs(self):
        # 現行 checkout の承認一覧に従う9件は、別途 admission を通す。
        current = {str(parts.SDK / name) for name in (
            "README.md", "acceptance.py", "msrv_capture.py", "msrv_capture_context.py",
            "msrv_git_collect.py", "msrv_git_verify.py", "msrv_join.py", "msrv_state.py",
            "test_lock_sources.py",
        )}
        historical = self.original.keys() - current
        self.assertEqual(len(historical), 155)
        self.assertEqual(self.repairs.keys(), repairs.PATHS)
        self.assertLessEqual({str(parts.SDK / name) for name in parts.PINS}, historical)
        self.assertEqual({p.name for p in (ROOT / parts.MAPS).glob("*.json")},
                         {Path(name).name + ".json" for name in parts.PINS})
        for path in sorted(historical):
            with self.subTest(path=path):
                if path in self.repairs:
                    repairs.load_transition(ROOT, self.repairs[path])
                else:
                    repairs.check_source(ROOT, path, self.original[path]["sha256"])

    def test_changed_member_is_rejected_even_outside_selected_lines(self):
        with tempfile.TemporaryDirectory() as folder:
            sdk = Path(folder).resolve()
            for name in parts.PINS:
                table = parts.read_map(ROOT, name)
                path = str(parts.SDK / name)
                expected = self.repairs.get(path, {}).get("after", self.original[path])["sha256"]
                for relative, _ in table["sources"]:
                    member = sdk / relative
                    member.parent.mkdir(parents=True, exist_ok=True)
                    member.write_bytes((ROOT / parts.SDK / relative).read_bytes())
                parts.reconstruct(sdk, table, expected)
                for relative, _ in table["sources"]:
                    with self.subTest(entry=name, member=relative):
                        member = sdk / relative
                        original = member.read_bytes()
                        member.write_bytes(original + b"\n")
                        with self.assertRaisesRegex(ValueError, "controller changed"):
                            parts.reconstruct(sdk, table, expected)
                        member.write_bytes(original)

    def test_modified_map_and_wrong_original_digest_fail(self):
        name = "test_frame_builder.py"
        table = parts.read_map(ROOT, name)
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder).resolve()
            relative = parts.MAPS / (name + ".json")
            (root / relative).parent.mkdir(parents=True)
            (root / relative).write_bytes((ROOT / relative).read_bytes() + b" ")
            with self.assertRaisesRegex(ValueError, "controller changed"):
                parts.read_map(root, name)
        with self.assertRaisesRegex(ValueError, "differs from original"):
            parts.reconstruct(ROOT / parts.SDK, table, "0" * 64)

    def test_invalid_coordinates_are_not_silently_sliced(self):
        table = parts.read_map(ROOT, "test_frame_builder.py")
        for region in ([-1, 1, 1, 0], [False, 1, 1, 0], [0, 0, 1, 0], [0, 2, 1, 0],
                       [0, 1, 9999, 0], [0, 1, 2, 3]):
            with self.subTest(region=region):
                with self.assertRaisesRegex(ValueError, "invalid fixture partition range"):
                    parts.reconstruct(ROOT / parts.SDK, dict(table, ranges=[region]), "0" * 64)

    def test_split_test_modules_retain_cases_subtests_and_assertions(self):
        for name in parts.PINS:
            if not name.startswith("test_"):
                continue
            with self.subTest(entry=name):
                relative = str(parts.SDK / name)
                expected = self.repairs.get(relative, {}).get("after", self.original[relative])
                table = parts.read_map(ROOT, name)
                original = ast.parse(parts.reconstruct(ROOT / parts.SDK, table, expected["sha256"]))
                members = [ast.parse((ROOT / parts.SDK / path).read_bytes())
                           for path, _ in table["sources"] if path.endswith(".py")]
                self.assertCountEqual(cases(original), [case for module in members for case in cases(module)])
                observed = sum((assertions(module) for module in members), Counter())
                self.assertFalse(assertions(original) - observed)

    def test_delegated_cases_keep_their_original_bodies_and_callers(self):
        for entry, owners in (
            ("test_git_v2.py", ("GitV2",)), ("test_git_v3.py", ("GitV3",)),
            ("test_msrv_repairs.py", ("RepairTests", "CatalogDerivationTests")),
        ):
            path = parts.SDK / entry
            expected = self.repairs.get(str(path), {}).get("after", self.original[str(path)])
            raw = parts.historical_source(ROOT, path, expected["sha256"])
            tree = ast.parse((ROOT / path).read_bytes())
            helpers = {}
            for node in tree.body:
                if isinstance(node, ast.ImportFrom) and node.module == "prefixedsupport":
                    for alias in node.names:
                        source = ROOT / parts.SDK / "prefixedsupport" / (alias.name + ".py")
                        helpers[alias.asname] = {fn.name: fn for fn in ast.parse(source.read_bytes()).body
                                                 if isinstance(fn, ast.FunctionDef)}
            for owner in owners:
                self.compare_cases(owner, methods(ast.parse(raw), owner), methods(tree, owner), helpers)

    def compare_cases(self, owner, old, actual, helpers):
        self.assertEqual(actual.keys(), old.keys())
        for name, original in old.items():
            with self.subTest(owner=owner, method=name):
                current = actual[name]
                if ast.dump(current) == ast.dump(original):
                    continue
                statement, = current.body
                self.assertIsInstance(statement, ast.Expr)
                call = statement.value
                self.assertEqual(ast.unparse(call), f"{call.func.value.id}.{name[5:]}(self)")
                scenario = helpers[call.func.value.id][call.func.attr]
                scenario.name = name
                # 旧版と同じ参照先なら、補助モジュールへの移動で増えた階層だけを戻す。
                for node in ast.walk(scenario):
                    if isinstance(node, ast.ImportFrom):
                        self.assertEqual(node.level, 2)
                        node.level = 1
                self.assertEqual(ast.dump(scenario), ast.dump(original))

    def test_audit_adds_only_the_required_companion(self):
        relative = parts.SDK / "audit.py"
        path = ROOT / relative
        expected = self.original[str(relative)]["sha256"]
        original, sources = verified_sources(path, expected)
        self.assertEqual(original, parts.historical_source(ROOT, relative, expected))
        current = path.read_bytes()
        self.assertEqual(sources, {path: current})
        with self.assertRaisesRegex(ValueError, "differ from original"):
            verified_sources(path, "0" * 64)
        with tempfile.TemporaryDirectory() as directory:
            copy = Path(directory) / path.name
            for raw in (original, current.replace(b"generation.py", b"absent.py"), current + b"\n"):
                copy.write_bytes(raw)
                with self.assertRaises(ValueError):
                    verified_sources(copy, expected)

    def test_negative_control_requires_both_authenticated_members(self):
        source = ROOT / parts.SDK / "test_resources/v2-negative-control/generation.py"
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder).resolve() / source.name
            second = path.with_name("generation-receipts.inc")
            path.write_bytes(source.read_bytes())
            with self.assertRaisesRegex(ValueError, "missing retained"):
                controls.load_generation(path)
            second.write_bytes(source.with_name(second.name).read_bytes())
            self.assertEqual(controls.generation_bytes(path), controls.generation_bytes(source))
            for member in (path, second):
                original = member.read_bytes()
                member.write_bytes(original + b"\n")
                with self.assertRaisesRegex(ValueError, "differs from original"):
                    controls.load_generation(path)
                member.write_bytes(original)
