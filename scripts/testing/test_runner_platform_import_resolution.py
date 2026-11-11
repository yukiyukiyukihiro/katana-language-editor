"""Dedicated static-only parser regressions: no fixture import or execution."""

import ast
from pathlib import Path
import unittest

from runner_platform.ast_inventory import resolve
from runner_platform.common import InventoryError
from runner_platform.import_resolution_test_support import ImportResolutionFixture, SAMPLE


class ImportResolutionTests(ImportResolutionFixture, unittest.TestCase):
    def test_relative_chain_and_explicit_import_alias(self):
        self.assert_one()

    def test_package_init_symbol(self):
        self.write("pkg/__init__.py", "class Fixture: pass\n")
        self.write("test_sample.py", SAMPLE.replace("pkg.middle", "pkg"))
        self.assert_one()

    def test_two_level_relative_import(self):
        self.write("pkg/deep/middle.py", "from ..base import Fixture as Base\nclass Fixture(Base): pass\n")
        self.write("test_sample.py", SAMPLE.replace("pkg.middle", "pkg.deep.middle"))
        self.assert_one()

    def test_relative_import_in_package_init(self):
        self.write("pkg/deep/__init__.py", "from ..base import Fixture as Base\nclass Fixture(Base): pass\n")
        self.write("test_sample.py", SAMPLE.replace("pkg.middle", "pkg.deep"))
        self.assert_one()

    def test_relative_known_exception(self):
        self.write("pkg/base.py", "class Fixture(ValueError): pass\n")
        self.assert_one()

    def test_plain_dataclass_both_forms(self):
        for decorator in ("@dataclass", "@dataclass(frozen=True, slots=True)"):
            self.passive_dataclass(decorator)
            self.assertEqual(len(self.inventory()["rows"]), 1)
        self.assert_unsafe("decorated")

    def test_nonrunnable_dataclass_is_passive(self):
        self.passive_dataclass("@dataclass(frozen=True)")
        self.write("test_sample.py", "from pkg.base import Fixture\n")
        self.assertEqual(self.inventory()["rows"], [])
        self.boundaries()

    def test_root_escape_and_empty_package(self):
        for module in ("...base", "....pkg.base"):
            self.write("pkg/middle.py", f"from {module} import Fixture as Base\nclass Fixture(Base): pass\n")
            self.assert_rejected("relative import")
        self.write("test_sample.py", "from .pkg.base import Fixture\n")
        self.assert_rejected("relative import")

    def test_module_package_precedence(self):
        self.dual_source("class Fixture: pass\n",
                         "import unittest\nclass Fixture(unittest.TestCase): pass\n")
        self.assert_package_origin()
        self.assert_one()

    def test_package_testcase_wins_over_plain_module(self):
        self.dual_source("import unittest\nclass Fixture(unittest.TestCase): pass\n",
                         "class Fixture: pass\n")
        self.assert_package_origin()
        self.assert_rejected("imported test classes")

    def test_unknown_package_base_never_falls_back_to_module(self):
        self.dual_source("class Fixture(Unknown): pass\n", "class Fixture: pass\n")
        self.assert_package_origin()
        self.assert_rejected("unresolved class inheritance")

    def test_package_constructor_wins_over_plain_module(self):
        self.dual_source("class Fixture:\n def __init__(self): MARKER.touch()\n", "class Fixture: pass\n")
        self.assert_package_origin()
        self.assert_unsafe("constructor/magic")

    def test_unknown_base_without_methods(self):
        self.write("pkg/base.py", "class Fixture(Unknown): pass\n")
        self.assert_rejected("unresolved class inheritance")

    def test_missing_module_and_missing_symbol(self):
        for source in ("from .missing import Fixture as Base\nclass Fixture(Base): pass\n",
                       "from .base import Missing\nclass Fixture(Missing): pass\n"):
            self.write("pkg/middle.py", source)
            self.assert_rejected("unresolved class inheritance")

    def test_cycles_fail_closed(self):
        self.write("pkg/base.py", "from .middle import Fixture as Base\nclass Fixture(Base): pass\n")
        self.assert_rejected("cyclic/dynamic")

    def test_imported_zero_method_testcase(self):
        self.write("pkg/base.py", "import unittest\nclass Fixture(unittest.TestCase): pass\n")
        self.assert_rejected("imported test classes")

    def test_relative_imported_zero_method_testcase(self):
        self.write("pkg/base.py", "from unittest import TestCase\nclass Fixture(TestCase): pass\n")
        self.write("pkg/test_empty.py", "from .base import Fixture as Empty\n")
        self.assert_rejected("imported test classes")

    def test_inherited_test_requires_mapping(self):
        self.write("pkg/base.py", "class Fixture:\n def test_inherited(self): pass\n")
        self.assert_rejected("inherited tests require explicit runtime mapping")

    def test_unshadowed_bytes_is_not_testcase(self):
        self.bytes_source("")
        self.assert_one()
        self.write("test_sample.py", "class Sample(bytes):\n def test_one(self): pass\n")
        self.assert_rejected("not a runnable TestCase")

    def test_nested_bytes_is_passive(self):
        self.nested_test("  class Bytes(bytes): pass\n")
        self.assert_one()

    def test_builtin_local_class_shadow_is_resolved(self):
        self.bytes_source("class bytes(Unknown): pass")
        self.assert_rejected("unresolved class inheritance")

    def test_builtin_import_shadow_is_resolved(self):
        self.bytes_source("from .unknown import bytes")
        self.assert_rejected("unresolved class inheritance")

    def test_builtin_assignment_and_function_shadows(self):
        for prefix in ("bytes = UnknownBase", "bytes: object", "bytes += UnknownBase",
                       "del bytes", "def bytes(): pass"):
            self.bytes_source(prefix)
            self.assert_rejected("unresolved class inheritance")

    def test_function_local_name_does_not_shadow_builtin(self):
        self.bytes_source("def local():\n bytes = UnknownBase\n return bytes")
        self.assert_one()

    def test_known_imported_builtin_shadow_keeps_mro_checks(self):
        self.write("pkg/shadow.py", "class bytes:\n def __init__(self): MARKER.touch()\n")
        self.bytes_source("from .shadow import bytes")
        self.assertEqual(len(self.inventory()["rows"]), 1)
        self.assert_unsafe("constructor/magic")

    def test_helper_duplicate_class_symbol(self):
        self.write("pkg/base.py", "class Fixture: pass\nclass Fixture: pass\n")
        self.assert_rejected("ambiguous class binding")
        self.assert_unsafe("ambiguous class binding")

    def test_local_helper_duplicate_class_symbol(self):
        self.write("pkg/base.py", "class Base: pass\nclass Base: pass\nclass Fixture(Base): pass\n")
        self.assert_rejected("ambiguous class binding")

    def test_unsupported_reexport_assignment_and_attribute(self):
        for source in ("from .base import Fixture\n", "from .base import Fixture as Original\nFixture = Original\n",
                       "import pkg.base\nclass Fixture(pkg.base.Fixture): pass\n"):
            self.write("pkg/middle.py", source)
            self.assert_rejected("unresolved class inheritance")

    def test_relative_mro_constructor_and_magic(self):
        for name in ("__init__", "__new__", "__getattribute__", "run", "id"):
            self.write("pkg/base.py", f"class Fixture:\n def {name}(self): MARKER.touch()\n")
            self.assertEqual(len(self.inventory()["rows"]), 1)
            self.assert_unsafe("constructor/magic")

    def test_decorated_runnable_mro_rejected_before_launch(self):
        self.passive_dataclass("@dataclass(frozen=True)")
        self.assertEqual(len(self.inventory()["rows"]), 1)
        self.assert_unsafe("decorated")

    def test_dynamic_decorator_and_metaclass(self):
        for source in ("class Fixture(metaclass=Unknown): pass\n", "@unknown\nclass Fixture: pass\n"):
            self.write("pkg/base.py", source)
            self.assert_rejected("cyclic/dynamic")

    def test_unknown_nested_class_is_not_plain_fallback(self):
        self.nested_test("  class Hidden(Unknown): pass\n")
        self.assert_rejected("unresolved class inheritance")

    def test_preparsed_trees_are_the_only_resolution_input(self):
        trees = self.trees()
        rel = "scripts/testing/pkg/middle.py"
        cls = next(node for node in trees[rel].body if isinstance(node, ast.ClassDef))
        self.write("pkg/base.py", "class Fixture(Unknown): pass\n")
        self.assertEqual(resolve(cls, trees[rel], trees, rel), (False, []))
        with self.assertRaises(InventoryError):
            resolve(cls, trees[rel], {rel: trees[rel]}, rel)

    def test_current_event_class_declarations_without_importing_them(self):
        source = Path(__file__).parent / "runner_platform"
        for name in ("common.py", "collection_test_support.py", "event_test_support.py", "event_records.py"):
            self.write("runner_platform/" + name, (source / name).read_text(encoding="utf-8"))
        self.write("test_sample.py", "import unittest\n"
                   "from runner_platform.event_records import EventClaimRejected\n"
                   "from runner_platform.event_test_support import EventFixture\n"
                   "class Sample(EventFixture, unittest.TestCase):\n def test_one(self): pass\n")
        self.assert_one()
