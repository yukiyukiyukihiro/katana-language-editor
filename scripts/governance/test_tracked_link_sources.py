"""分割後の Git リンク検査を、通常ランナーが使う入口から検証する。"""

import ast
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/testing"))

from git_object_sdk.prefixedsupport import fixture_partitions as parts
from runner_platform import tracked_link_unit as tracked
from runner_platform.common import InventoryError, read_json


def definitions(source):
    return sorted(f"{cls.name}.{method.name}" for cls in ast.parse(source).body
                  if isinstance(cls, ast.ClassDef) for method in cls.body
                  if isinstance(method, ast.FunctionDef) and method.name.startswith("test_"))


class TrackedLinkSources(unittest.TestCase):
    def test_current_entry_and_historical_image_match_sealed_dispatch(self):
        doc = read_json(ROOT / tracked.DOMAIN)
        original = parts.historical_source(ROOT, tracked.FILE, doc["source_sha256"])
        expected = sorted(tracked.domain(ROOT))
        self.assertEqual(definitions(original), expected)
        self.assertEqual(definitions((ROOT / tracked.FILE).read_bytes()), expected)
        self.assertEqual(len(doc["original23"]), 23)
        self.assertEqual(sorted(doc["original23"] + doc["added_definitions"]), expected)

    def test_actual_entry_partition_map_and_delegates_are_all_required(self):
        entry = Path(tracked.FILE).name
        table = parts.read_map(ROOT, entry)
        members = [parts.SDK / path for path, _ in table["sources"]]
        inputs = [parts.MAPS / (entry + ".json"), *members]
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder).resolve()
            for relative in [Path(tracked.DOMAIN), *inputs]:
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes((ROOT / relative).read_bytes())
            expected = tracked.domain(ROOT)
            self.assertEqual(tracked.domain(root), expected)
            for relative in inputs:
                with self.subTest(member=str(relative)):
                    path = root / relative
                    raw = path.read_bytes()
                    path.write_bytes(raw[:-1] + bytes([raw[-1] ^ 1]))
                    with self.assertRaisesRegex(InventoryError, "sealed source differs"):
                        tracked.domain(root)
                    path.write_bytes(raw)
                    self.assertEqual(tracked.domain(root), expected)
