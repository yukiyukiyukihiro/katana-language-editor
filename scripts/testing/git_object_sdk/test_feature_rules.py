"""Small feature-rule fixtures, not a Cargo replacement or SDK acceptance."""

import unittest

from . import generation as G, graph
from . import test_v2_repairs as fixtures


class FeatureRuleTests(unittest.TestCase):
    def setUp(self):
        self.declaration = {"name": "child-package", "rename": "alias", "kind": None, "target": None,
                            "optional": True, "features": [], "uses_default_features": False}
        self.parent = {"name": "parent", "dependencies": [self.declaration], "features": {"selected": []}}
        self.child = {"name": "child-package", "dependencies": [], "features": {"std": [], "default": ["std"]}}
        self.edge = {"name": "alias", "pkg": "child", "dep_kinds": [{"kind": None, "target": None}]}
        self.packages = {"parent": self.parent, "child": self.child}
        self.nodes = {"parent": {"features": ["selected"], "deps": []}, "child": {"features": [], "deps": []}}

    def validate(self):
        graph.feature_requirements(self.parent, self.nodes["parent"], self.packages, self.nodes, fixtures.MAC,
                                   G.cfg_facts(fixtures.MAC_TEXT))

    def test_v2_weak_forward_does_not_activate_absent_optional_dependency(self):
        self.parent["features"]["selected"] = ["alias?/std"]
        self.validate()

    def test_v2_strong_forward_requires_optional_edge(self):
        self.parent["features"]["selected"] = ["alias/std"]
        with self.assertRaisesRegex(ValueError, "feature-activated"):
            self.validate()

    def test_v2_dep_activation_requires_optional_edge(self):
        self.parent["features"]["selected"] = ["dep:alias"]
        with self.assertRaisesRegex(ValueError, "feature-activated"):
            self.validate()

    def test_v2_renamed_optional_dependency_forwards_feature(self):
        self.parent["features"]["selected"] = ["alias/std"]
        self.nodes["parent"]["deps"] = [self.edge]
        with self.assertRaisesRegex(ValueError, "required declaration/default/forwarded"):
            self.validate()
        self.nodes["child"]["features"] = ["std"]
        self.validate()

    def test_v2_default_features_false_does_not_force_child_default(self):
        self.declaration["optional"] = False
        self.nodes["parent"]["deps"] = [self.edge]
        self.validate()

    def test_v2_inactive_declaration_does_not_force_features(self):
        self.declaration.update(optional=False, target="cfg(windows)", features=["std"])
        self.validate()

    def test_v2_unknown_feature_rule_is_rejected(self):
        self.parent["features"]["selected"] = ["unknown/std"]
        with self.assertRaisesRegex(ValueError, "unknown dependency feature forwarding"):
            self.validate()

    def test_v2_unknown_local_feature_not_hidden_in_enabled_union(self):
        self.nodes["parent"]["features"].append("unknown")
        with self.assertRaisesRegex(ValueError, "missing/invalid enabled feature definition"):
            self.validate()
