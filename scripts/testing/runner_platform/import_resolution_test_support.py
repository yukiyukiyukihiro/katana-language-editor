"""Real filesystem inputs for static resolution tests; never imported as fixtures."""

import ast
from importlib.machinery import PathFinder
from pathlib import Path
import sys
import tempfile

from .collection_safety import case_boundaries
from .inventory import build_inventory
from .import_resolution import module_path

SAMPLE = ("import unittest\nfrom pkg.middle import Fixture as Alias\n"
          "class Sample(Alias, unittest.TestCase):\n def test_one(self): pass\n")


class ImportResolutionFixture:
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="kle-static-resolution-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.testing = self.root / "scripts/testing"
        self.testing.mkdir(parents=True)
        self.marker = self.root / "import-or-constructor-marker"
        self.addCleanup(self.assert_no_marker)
        self.write("pkg/__init__.py", "")
        self.write("pkg/base.py", "class Fixture: pass\n")
        self.write("pkg/middle.py", "from .base import Fixture as Base\nclass Fixture(Base): pass\n")
        self.write("test_sample.py", SAMPLE)

    def write(self, name, source):
        path = self.testing / name
        path.parent.mkdir(parents=True, exist_ok=True)
        marker = f"from pathlib import Path\nPath({str(self.marker)!r}).touch()\n"
        path.write_text(marker + source, encoding="utf-8")

    def assert_no_marker(self):
        self.assertFalse(self.marker.exists())

    def sources(self):
        return {path.relative_to(self.root).as_posix(): path.read_bytes()
                for path in self.testing.rglob("*.py")}

    def trees(self):
        return {name: ast.parse(raw) for name, raw in self.sources().items()}

    def inventory(self):
        return build_inventory(self.root)

    def boundaries(self):
        case_boundaries(self.sources())

    def assert_one(self):
        rows = self.inventory()["rows"]
        self.assertEqual([row["source_id"] for row in rows],
                         ["scripts/testing/test_sample.py::Sample.test_one"])
        self.boundaries()
        self.assertFalse(self.marker.exists())

    def assert_rejected(self, pattern):
        from .common import InventoryError
        with self.assertRaisesRegex(InventoryError, pattern):
            self.inventory()
        self.assertFalse(self.marker.exists())

    def assert_unsafe(self, pattern):
        from .common import InventoryError
        with self.assertRaisesRegex(InventoryError, pattern):
            self.boundaries()
        self.assertFalse(self.marker.exists())

    def bytes_source(self, prefix, body=" pass"):
        self.write("pkg/base.py", prefix + "\nclass Fixture(bytes):\n" + body + "\n")

    def passive_dataclass(self, decorator):
        self.write("pkg/base.py", "from dataclasses import dataclass\n" + decorator
                   + "\nclass Fixture:\n value: int = 0\n")

    def nested_test(self, source):
        self.write("test_sample.py", "import unittest\nclass Sample(unittest.TestCase):\n"
                   " def test_one(self):\n" + source)

    def dual_source(self, package, module):
        self.write("dual/__init__.py", package)
        self.write("dual.py", module)
        self.write("test_sample.py", SAMPLE.replace("pkg.middle", "dual"))

    def assert_package_origin(self):
        self.assertNotIn("dual", sys.modules)
        spec = PathFinder.find_spec("dual", [str(self.testing)])
        self.assertIsNotNone(spec)
        self.assertEqual(Path(spec.origin), self.testing / "dual/__init__.py")
        target = module_path("dual", "scripts/testing/test_sample.py", self.trees())
        self.assertEqual(self.root / target, Path(spec.origin))
        self.assertNotIn("dual", sys.modules)
        self.assert_no_marker()
