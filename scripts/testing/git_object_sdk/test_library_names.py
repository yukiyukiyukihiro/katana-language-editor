"""Cargo library-name regression units, not a fresh metadata acceptance run."""

import copy
import unittest

from . import graph, test_feature_rules as features


class LibraryNameTests(unittest.TestCase):
    def setUp(self):
        self.declaration = {"name": "xml-rs", "kind": None, "target": None}
        self.destination = {"name": "xml-rs", "targets": [
            {"name": "xml", "kind": ["lib"], "crate_types": ["lib"]},
            {"name": "xml-analyze", "kind": ["bin"], "crate_types": ["bin"]},
            {"name": "build-script-build", "kind": ["custom-build"], "crate_types": ["bin"]}]}
        self.edge = {"name": "xml", "pkg": "child", "dep_kinds": [{"kind": None, "target": None}]}

    def matches(self):
        return graph.matches_declaration(self.declaration, self.edge, self.edge["dep_kinds"][0], self.destination)

    def test_package_and_library_name_can_differ(self):
        self.assertTrue(self.matches())
        self.assertEqual(graph.declaration_edges(self.declaration, {"deps": [self.edge]}, {"child": self.destination}), [self.edge])

    def test_package_name_is_not_a_library_alias(self):
        self.edge["name"] = "xml_rs"
        self.assertFalse(self.matches())

    def test_rename_overrides_library_name(self):
        self.declaration["rename"] = "renamed-xml"
        self.assertFalse(self.matches())
        self.edge["name"] = "renamed_xml"
        self.assertTrue(self.matches())

    def test_binary_target_cannot_supply_dependency_name(self):
        self.edge["name"] = "xml_analyze"
        self.assertFalse(self.matches())

    def test_custom_build_target_cannot_supply_dependency_name(self):
        self.destination["targets"] = self.destination["targets"][2:]
        with self.assertRaisesRegex(ValueError, "library target"):
            self.matches()

    def test_missing_targets_do_not_fall_back_to_package_name(self):
        del self.destination["targets"]
        with self.assertRaisesRegex(ValueError, "library targets"):
            self.matches()

    def test_ambiguous_libraries_are_rejected(self):
        self.destination["targets"].append(copy.deepcopy(self.destination["targets"][0]))
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            self.matches()

    def test_proc_macro_is_a_library_dependency(self):
        self.destination["targets"][0]["kind"] = ["proc-macro"]
        self.assertTrue(self.matches())

    def test_library_alias_does_not_hide_wrong_package(self):
        self.destination["name"] = "rogue"
        self.assertFalse(self.matches())

    def test_library_alias_does_not_hide_wrong_kind(self):
        self.declaration["kind"] = "build"
        self.assertFalse(self.matches())

    def test_library_alias_does_not_hide_wrong_target_condition(self):
        self.declaration["target"] = "cfg(windows)"
        self.assertFalse(self.matches())

    def test_feature_forwarding_uses_package_alias_and_library_edge(self):
        fixture = features.FeatureRuleTests()
        fixture.setUp()
        fixture.declaration.pop("rename")
        fixture.parent["features"]["selected"] = ["child-package/std"]
        fixture.child["targets"] = [{"name": "child_library", "kind": ["lib"], "crate_types": ["lib"]}]
        fixture.edge["name"] = "child_library"
        fixture.nodes["parent"]["deps"] = [fixture.edge]
        with self.assertRaisesRegex(ValueError, "required declaration/default/forwarded"):
            fixture.validate()
        fixture.nodes["child"]["features"] = ["std"]
        fixture.validate()

    def test_mixed_library_binary_kinds_are_rejected(self):
        self.destination["targets"][0]["kind"] = ["lib", "bin"]
        with self.assertRaisesRegex(ValueError, "mixed library"):
            self.matches()

    def test_non_string_kind_is_rejected(self):
        self.destination["targets"][0]["kind"] = ["lib", None]
        with self.assertRaisesRegex(ValueError, "kind shape"):
            self.matches()

    def test_invalid_other_target_is_not_silently_ignored(self):
        self.destination["targets"][1]["kind"] = None
        with self.assertRaisesRegex(ValueError, "kind shape"):
            self.matches()

    def test_library_name_is_not_normalized_to_rescue_invalid_metadata(self):
        self.destination["targets"][0]["name"] = "xml-core"
        self.edge["name"] = "xml_core"
        with self.assertRaisesRegex(ValueError, "library target name"):
            self.matches()

    def test_multiple_library_crate_types_are_supported(self):
        self.destination["targets"][0].update(kind=["rlib", "cdylib"], crate_types=["rlib", "cdylib"])
        self.assertTrue(self.matches())
