import copy
from dataclasses import replace
import json
from pathlib import Path
import sys
import unittest
from runner_platform.common import InventoryError
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform import native_callback_closure_contract as contract
from runner_platform import native_callback_test_support as support
from runner_platform.native_callback_test_support import plain
from callback_assertions import CallbackFixture


class CallbackTests(CallbackFixture, unittest.TestCase):
    def test_23_class_module_helpers_and_initial_flags_refused(self):
        for change in ("class_helper", "module_helper", "class_flag", "class_exceptions", "module_stack_identity"):
            with self.subTest(change=change):
                review = "holder_module_teardown_error_cleanup1_transition0" if change == "module_helper" else "cleanup_skip"
                fixture = self.fixture(review)
                module = fixture.loaded[0].module
                marker = fixture.root / "foreign-helper-ran"
                def foreign(*args):
                    marker.write_text("ran")
                saved = unittest.case._module_cleanups
                try:
                    if change == "class_helper":
                        module.Sample.boom = foreign
                    elif change == "module_helper":
                        module.boom = foreign
                    elif change == "class_flag":
                        module.Sample._classSetupFailed = True
                    elif change == "class_exceptions":
                        module.Sample.tearDown_exceptions = []
                    else:
                        support.replace_module_cleanups([])
                    self.before_body(fixture.observe())
                    self.assertFalse(marker.exists())
                finally:
                    support.replace_module_cleanups(saved)

    def test_24_loader_compiled_source_mismatch_refused(self):
        fixture = self.fixture()
        binding = fixture.bindings[0]
        compiled = binding.loader.compiled
        changed = compiled.replace(co_names=compiled.co_names + ("unreviewed_unused_name",))
        loader = replace(binding.loader, compiled=changed)
        observed = fixture.observe(bindings=[replace(binding, loader=loader)])
        self.before_body(observed)
        self.assertEqual(observed["run_error"]["message"], "v2_loader_compiled_source_digest")

    def test_25_inner_bridge_requires_single_use_seal(self):
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        with self.assertRaisesRegex(InventoryError, "without_outer_lease"):
            catalog.inner_bridge(bundle)
        self.assertEqual(bundle["suite"]._tests, inner.cases)
        def probe(approved, observed):
            self.assertEqual(observed["counts"]["testsRun"], 1)
            self.assertTrue(observed["events_complete"])
            self.assertTrue(observed["restored_identity"])
            with self.assertRaisesRegex(InventoryError, "unsealed_or_repeated"):
                catalog.inner_bridge(bundle)
            (inner.root / "single-use-bridge.json").write_text(json.dumps(dict(
                no_lease_refused=True, repeated_refused=True, inner=plain(observed)), indent=2) + "\n")
        outer = self.owned_probe(inner, bundle, probe, event="return")
        self.complete(outer)


    def test_26_delegate_wrapper_refused_before_helper_and_body(self):
        fixture = self.fixture("module_callable_marker")
        marker = fixture.root / "foreign-helper-marker"
        original = unittest.addModuleCleanup
        def delegate(*args, **kwargs):
            marker.write_text("ran")
            return original(*args, **kwargs)
        try:
            support.replace_add_module_cleanup(delegate)
            self.before_body(fixture.observe())
            self.assertFalse(marker.exists())
            self.assertFalse(Path(fixture.loaded[0].filename + ".body-marker").exists())
            self.assertIs(unittest.addModuleCleanup, delegate)
        finally:
            support.replace_add_module_cleanup(original)

    def test_27_evil_channel_never_calls_meta_eq_hash(self):
        calls = []
        Meta, Evil, Substr = support.channel_types(calls)
        for channel in (Evil, Evil(), Substr("errors"), "unknown-channel", None):
            with self.subTest(type_name=type(channel).__name__):
                fixture = self.fixture("buffer_replace")
                fixture.inject(CHANNEL=channel)
                self.before_body(fixture.observe())
                self.assertEqual(calls, [])

    def test_28_other_policy_refused_before_body(self):
        fixture = self.fixture("input_change")
        other = copy.deepcopy(fixture.policy)
        original = copy.deepcopy(other)
        fixture.inject(MUTABLE_POLICY=other)
        self.before_body(fixture.observe())
        self.assertEqual(other, original)
        fixture = self.fixture("input_change")
        foreign = object()
        fixture.inject(MUTABLE_POLICY=foreign)
        self.before_body(fixture.observe())
        self.assertIs(fixture.loaded[0].module.MUTABLE_POLICY, foreign)

    def test_29_manual_no_outer_owner_cannot_issue_or_register(self):
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        with self.assertRaisesRegex(InventoryError, "owner"):
            contract.seal(bundle)
        with self.assertRaisesRegex(InventoryError, "owner"):
            contract.enter([])
        with self.assertRaises(InventoryError):
            catalog.inner_bridge(bundle)
        self.assertEqual(bundle["suite"]._tests, inner.cases)
        self.assertEqual(bundle["suite"]._removed_tests, 0)
        self.assertIsNone(sys.getprofile())

    def test_30_module_callable_same_identity_code_refused(self):
        fixture = self.fixture("module_callable_marker")
        function = unittest.addModuleCleanup
        code = function.__code__
        try:
            function.__code__ = code.replace()
            observed = fixture.observe()
            self.before_body(observed)
            self.assertEqual(observed["run_error"]["message"], "v2_stdlib_module_callable_code")
            self.assertFalse(Path(fixture.loaded[0].filename + ".body-marker").exists())
        finally:
            function.__code__ = code
