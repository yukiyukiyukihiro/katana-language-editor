from dataclasses import replace
import json
from pathlib import Path
import sys
import unittest
from runner_platform.common import InventoryError
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform.native_callback_test_support import plain
from callback_assertions import CallbackFixture


class CallbackTests(CallbackFixture, unittest.TestCase):
    def test_18_unreviewed_inner_source_refused_before_outer_body(self):
        source = catalog.sample("        with open(__file__ + '.body-marker', 'x') as stream:\n            stream.write('ran')\n")
        inner = self.fixture("plain", sources={"test_inner": source})
        outer = self.fixture("outer_inner")
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        output = []
        outer.inject(inner_bridge=catalog.inner_bridge, INNER_BUNDLE=bundle, INNER_OUTPUT=output)
        observed = outer.observe()
        self.before_body(observed)
        self.assertEqual(observed["run_error"]["message"], "v2_inner_unreviewed_manifest")
        self.assertEqual(output, [])
        self.assertFalse(Path(inner.loaded[0].filename + ".body-marker").exists())

    def test_19_foreign_initial_cleanup_refused_before_body(self):
        for scope in ("instance", "class", "module"):
            with self.subTest(scope=scope):
                fixture = self.fixture()
                marker = fixture.root / "foreign-cleanup-ran"
                def foreign():
                    marker.write_text("ran")
                if scope == "instance":
                    fixture.cases[0].addCleanup(foreign)
                    stack = fixture.cases[0]._cleanups
                elif scope == "class":
                    fixture.loaded[0].module.Sample.addClassCleanup(foreign)
                    stack = fixture.loaded[0].module.Sample._class_cleanups
                else:
                    unittest.addModuleCleanup(foreign)
                    stack = unittest.case._module_cleanups
                try:
                    observed = fixture.observe()
                    self.before_body(observed)
                    expected = {"instance": "v2_instance_initial_or_helper_shadow",
                                "class": "v2_class_cleanup_initial", "module": "v2_module_cleanup_initial"}
                    self.assertEqual(observed["run_error"]["message"], expected[scope])
                    self.assertFalse(marker.exists())
                    self.assertEqual(len(stack), 1)
                    self.assertIs(stack[0][0], foreign)
                finally:
                    stack.clear()

    def test_20_instance_helper_shadow_refused_before_body(self):
        fixture = self.fixture("cleanup_skip")
        marker = fixture.root / "shadow-helper-ran"
        def foreign():
            marker.write_text("ran")
        fixture.cases[0].boom = foreign
        observed = fixture.observe()
        self.before_body(observed)
        self.assertEqual(observed["run_error"]["message"], "v2_instance_initial_or_helper_shadow")
        self.assertFalse(marker.exists())
        self.assertIs(fixture.cases[0].boom, foreign)

    def test_21_inner_initial_state_import_and_helpers_refused(self):
        for change in ("instance_cleanup", "class_cleanup", "instance_helper", "import", "builtins"):
            with self.subTest(change=change):
                inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
                outer = self.fixture("outer_inner")
                module = inner.loaded[0].module
                marker = inner.root / "foreign-ran"
                def foreign():
                    marker.write_text("ran")
                if change == "instance_cleanup":
                    inner.cases[0].addCleanup(foreign)
                elif change == "class_cleanup":
                    module.Sample.addClassCleanup(foreign)
                elif change == "instance_helper":
                    inner.cases[0].helper = foreign
                elif change == "import":
                    module.sys = object()
                else:
                    module.__dict__["__builtins__"] = dict(module.__dict__["__builtins__"])
                bundle = inner.kwargs()
                bundle.pop("closure_review")
                output = []
                outer.inject(inner_bridge=catalog.inner_bridge, INNER_BUNDLE=bundle, INNER_OUTPUT=output)
                self.before_body(outer.observe())
                self.assertEqual(output, [])
                self.assertFalse(marker.exists())

    def test_22_sealed_bundle_mutation_refused_at_bridge(self):
        for change in ("unit", "inventory", "policy", "plan", "limits", "suite", "binding", "loader", "helper"):
            with self.subTest(change=change):
                inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
                bundle = inner.kwargs()
                bundle.pop("closure_review")
                def probe(approved, observed):
                    if change == "unit":
                        bundle["unit"]["source_ids"].append("foreign")
                    elif change == "inventory":
                        bundle["inventory"]["schema_version"] = 999
                    elif change == "policy":
                        bundle["policy"]["sources"].clear()
                    elif change == "plan":
                        bundle["plan"]["required_pairs"].clear()
                    elif change == "limits":
                        bundle["limits"]["events"] = 2
                    elif change == "suite":
                        bundle["suite"] = unittest.TestSuite(inner.cases)
                    elif change == "binding":
                        bundle["bindings"][0] = replace(bundle["bindings"][0])
                    elif change == "loader":
                        bundle["bindings"][0] = replace(bundle["bindings"][0], loader=replace(bundle["bindings"][0].loader))
                    else:
                        inner.cases[0].helper = object()
                    with self.assertRaises(InventoryError) as caught:
                        catalog.inner_bridge(bundle)
                    self.assertEqual(bundle["suite"]._tests, inner.cases)
                    self.assertEqual(bundle["suite"]._removed_tests, 0)
                    self.assertIsNone(sys.getprofile())
                    (inner.root / "bridge-refusal.json").write_text(json.dumps(dict(
                        change=change, error=str(caught.exception), suite_unconsumed=True,
                        seal=approved.evidence), indent=2) + "\n")
                self.owned_probe(inner, bundle, probe, event="call")
