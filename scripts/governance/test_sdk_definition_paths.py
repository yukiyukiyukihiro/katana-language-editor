"""分割前の検査IDを実行元の偽装に利用できないことを検査する。"""

import ast
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/testing"))

from runner_platform.collection_join import candidate_source
from runner_platform.common import InventoryError
from runner_platform.definition_paths import PARTITIONS, definition_path, index, source_id
from runner_platform.event_lifecycle import inventory_owners


class DefinitionTests(unittest.TestCase):
    def test_all_moved_classes_have_one_real_owner(self):
        seen = set()
        for file, (original, owners) in PARTITIONS.items():
            tree = ast.parse((ROOT / file).read_bytes())
            classes = [n for n in tree.body if isinstance(n, ast.ClassDef)]
            actual = [c.name for c in classes if any(isinstance(n, ast.FunctionDef)
                      and n.name.startswith("test_") for n in c.body)]
            self.assertCountEqual(actual, owners)
            for owner in owners:
                name = owner + ".test_case"
                source = source_id(file, name)
                self.assertEqual(source, original + "::" + name)
                self.assertEqual(definition_path(source), file)
                self.assertNotIn(source, seen)
                seen.add(source)
                with self.assertRaises(InventoryError):
                    source_id(original, name)
                with self.assertRaises(InventoryError):
                    definition_path(file + "::" + name)
            with self.assertRaises(InventoryError):
                source_id(file, "Unknown.test_case")

    def test_duplicate_owner_is_rejected_before_collection(self):
        with self.assertRaises(InventoryError):
            index({"a": ("original", ("Case",)), "b": ("original", ("Case",))})

    def test_runtime_and_fixture_bind_the_physical_module(self):
        file, (original, classes) = next(iter(PARTITIONS.items()))
        name = classes[0] + ".test_case"
        source = original + "::" + name
        runtime = "git_object_sdk." + Path(file).stem + "." + name
        row = dict(source_id=source, definition_hash="abc", collection_mode="discover", runtime_aliases=[])
        observed = dict(definition_file=file, definition_qualname=name, definition_hash="abc",
                        runtime_id=runtime, method="test_case")
        child = dict(mode="discover")
        self.assertEqual(candidate_source({source: row}, child, observed), source)
        owners = inventory_owners({"rows": [row]})
        self.assertEqual(owners["module"], {file})
        self.assertEqual(owners["class"], {original + "::" + classes[0]})
        for change in (dict(definition_file=original), dict(definition_hash="other"),
                       dict(runtime_id=runtime.replace(Path(file).stem, Path(original).stem))):
            with self.assertRaises(InventoryError):
                candidate_source({source: row}, child, dict(observed, **change))
