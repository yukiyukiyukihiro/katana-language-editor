"""Sequential real finite tempFS regressions. No checkout tests are imported."""

import ast
import copy
from dataclasses import replace
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
from types import MappingProxyType, ModuleType
import unittest


from runner_platform import native_reporter as legacy
from runner_platform.collection_contract import host_os
from runner_platform.inventory import build_inventory, plan_native
from runner_platform.native_reporter_binding import LoadedModule
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from runner_platform.common import InventoryError, digest

from runner_platform import native_callback_callers as callback_callers
from runner_platform import native_callback_unit as callback_unit
from runner_platform.native_callback_binding import bind_case
from runner_platform.native_callback_unit import observe_callback_unit
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform import native_callback_closure_contract as contract

from runner_platform import native_callback_paths as paths
from runner_platform.sources import source_files

OBSERVATIONS = []


from runner_platform import native_callback_test_support as support
from runner_platform.native_callback_test_support import Fixture, plain, legacy_inner_bridge


class CallbackTests(unittest.TestCase):
    def fixture(self, review="plain", **changes):
        fixture = Fixture(review, **changes)
        self.addCleanup(fixture.close)
        return fixture

    def complete(self, observation):
        self.assertEqual(observation["producer_errors"], ())
        self.assertIsNone(observation["run_error"])
        self.assertTrue(observation["finished"])
        self.assertTrue(observation["events_complete"])
        self.assertTrue(observation["postflight_complete"])
        self.assertTrue(observation["counts_complete"])
        self.assertTrue(observation["result_retention_complete"])
        self.assertTrue(observation["restored_identity"])
        self.assertFalse(observation["restore_attempted"])
        self.assertIsNone(observation["owned_before_restore"])
        self.assertIsNone(observation["restore_error"])
        self.assertEqual(observation["events"][-1]["reason"], "finished")
        self.assertEqual(observation["super_callback_counts"], observation["super_completed_counts"])
        expected = dict(observation["callback_counts"])
        expected.pop("suite_exit")
        self.assertEqual(expected, dict(observation["super_callback_counts"]))
        self.assertTrue(all(row["is_none"] for row in observation["profile_none_checks"]))
        self.assertEqual(observation["source_before"], observation["source_after"])
        self.assertEqual(observation["input_digests"], observation["input_digests_after"])
        self.assertFalse(observation["native_receipt_eligible"])

    def refused(self, observation):
        self.assertFalse(observation["finished"])
        self.assertTrue(observation["producer_errors"])
        self.assertFalse(observation["execution_success"])
        self.assertFalse(any(event["kind"] == "end" for event in observation["events"]))

    def test_01_outer_callback_inner_existing_observer(self):
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        outer = self.fixture("outer_inner")
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        output = []
        outer.inject(inner_bridge=catalog.inner_bridge, INNER_BUNDLE=bundle, INNER_OUTPUT=output)
        old_active = legacy._active
        observed = outer.observe()
        self.complete(observed)
        self.assertEqual(len(output), 1)
        self.assertTrue(output[0]["events_complete"])
        self.assertTrue(output[0]["owned_before_restore"])
        self.assertIsNone(output[0]["restore_error"])
        self.assertTrue(output[0]["restored_identity"])
        self.assertIs(legacy._active, old_active)
        self.assertIsNone(sys.getprofile())
        (outer.root / "inner-full-payload.json").write_text(json.dumps(plain(output[0]), indent=2) + "\n")
        with self.assertRaises(TypeError):
            observed["counts"]["testsRun"] = 7

    def test_00_fixture_source_bytes_are_utf8_lf(self):
        catalog_source = catalog.CATALOG["plain"]["test_tiny"]
        catalog_fixture = self.fixture("plain")
        catalog_raw = (catalog_fixture.root / "scripts/testing/test_tiny.py").read_bytes()
        self.assertEqual(catalog_raw, catalog_source.encode("utf-8"))
        self.assertEqual(catalog_raw.decode("utf-8"), catalog_source)
        self.assertNotIn(b"\r\n", catalog_raw)
        self.assertEqual(catalog.hashes("plain")["scripts/testing/test_tiny.py"],
                         "a05b1059fd2b0f0e289cc70602a606b4ccf77f8ebbec99df7b664c37cb3eae46")
        self.assertEqual(hashlib.sha256(catalog_raw).hexdigest(),
                         "a05b1059fd2b0f0e289cc70602a606b4ccf77f8ebbec99df7b664c37cb3eae46")

        source = 'import unittest\nclass Sample(unittest.TestCase):\n    text = "日本語"\n    def test_ok(self):\n        pass\n'
        fixture = self.fixture(sources={"test_non_ascii": source})
        raw = (fixture.root / "scripts/testing/test_non_ascii.py").read_bytes()
        self.assertEqual(raw, source.encode("utf-8"))
        self.assertEqual(raw.decode("utf-8"), source)
        self.assertNotIn(b"\r\n", raw)
        self.assertEqual(
            hashlib.sha256(raw).hexdigest(),
            "73cdaff92588e001186bf1c3d94e98fb0241442180e38f33a077291a0051b5a2",
        )

    def test_02_forged_callbacks_helper_and_clone(self):
        for review in ("forged", "forged_start", "forged_skip", "clone_skip", "unknown_helper"):
            with self.subTest(review=review):
                observed = self.fixture(review).observe()
                self.refused(observed)
                self.assertTrue(any("caller_" in error for error in observed["producer_errors"]))
                self.assertEqual(observed["super_callback_counts"], observed["super_completed_counts"])

    def test_03_standard_skip_columns(self):
        for review in ("class_skip", "method_skip", "setup_skip", "body_skip", "teardown_skip", "cleanup_skip"):
            with self.subTest(review=review):
                observed = self.fixture(review).observe()
                self.complete(observed)
                self.assertFalse(observed["execution_success"])
                self.assertEqual(observed["counts"]["skipped"], 1)
                row = next(row for row in observed["caller_evidence"] if row["callback"] == "addSkip")
                expected = "decorator_skip_run_addSkip" if review in ("class_skip", "method_skip") else "outcome_skip"
                self.assertEqual(row["route"], expected)

    def test_04_outcomes_and_all_six_retention_channels(self):
        mapping = {"failure": "failures", "error": "errors", "expected": "expectedFailures", "unexpected": "unexpectedSuccesses"}
        for review, channel in mapping.items():
            with self.subTest(review=review):
                observed = self.fixture(review).observe()
                self.complete(observed)
                self.assertEqual(observed["result_counts"][channel]["attempted"], 1)
                self.assertEqual(observed["result_counts"][channel]["retained"], 1)
                self.assertEqual(observed["result_counts"]["collectedDurations"]["attempted"], 1)
                self.assertFalse(observed["execution_success"])

    def test_05_all_holder_error_skip_owner_columns(self):
        for review in sorted(key for key in catalog.CATALOG if key.startswith("holder_")):
            with self.subTest(review=review):
                observed = self.fixture(review).observe()
                self.assertTrue(observed["counts_complete"])
                self.assertTrue(observed["postflight_complete"])
                self.assertTrue(observed["result_retention_complete"])
                harness = [event for event in observed["events"] if event["kind"] == "harness"]
                self.assertTrue(harness)
                scope = "class" if "_class_" in review else "module"
                outcome = "skip" if "_skip_" in review else "error"
                self.assertTrue(all(event["scope"] == scope and event["outcome"] == outcome for event in harness))
                owner = "scripts/testing/test_holder_a.py" + ("::Sample" if scope == "class" else "")
                self.assertTrue(all(event["owner"] == owner for event in harness))
                expected = 1
                if "cleanup1" in review:
                    expected = 3 if scope == "class" and "_setup_" in review else 2 if scope == "class" else 2 if "_setup_" in review else 1
                self.assertEqual(len(harness), expected)
                self.assertEqual(observed["super_callback_counts"], observed["super_completed_counts"])
                self.assertFalse(any("caller" in error for error in observed["producer_errors"]))
                self.assertFalse(observed["execution_success"])
                if "_setup_" in review:
                    self.refused(observed)
                    self.assertTrue(observed["unobserved_native_source_ids"])
                else:
                    self.complete(observed)

    def test_06_unknown_profile_before_and_during_preserved(self):
        def unrelated_profile(frame, event, arg):
            return None
        fixture = self.fixture()
        try:
            sys.setprofile(unrelated_profile)
            observed = fixture.observe()
            self.refused(observed)
            self.assertIs(sys.getprofile(), unrelated_profile)
            self.assertTrue(observed["restored_identity"])
            self.assertFalse(observed["restore_attempted"])
        finally:
            sys.setprofile(None)
        fixture = self.fixture("profile")
        try:
            observed = fixture.observe()
            self.refused(observed)
            self.assertIs(sys.getprofile(), fixture.loaded[0].module.profile_hook)
            self.assertFalse(observed["restored_identity"])
            self.assertTrue(any(not row["is_none"] for row in observed["profile_none_checks"]))
        finally:
            sys.setprofile(None)

    def test_07_retention_overflow_and_each_buffer_replacement(self):
        limits = dict(DEFAULT_LIMITS, events=2)
        observed = self.fixture("retention").observe(limits=limits)
        self.refused(observed)
        self.assertFalse(observed["result_retention_complete"])
        self.assertEqual(observed["counts"]["errors"], 2)
        self.assertEqual(observed["counts"]["failures"], 1)
        self.assertGreater(sum(row["attempted"] for row in observed["result_counts"].values()),
                           sum(row["retained"] for row in observed["result_counts"].values()))
        self.assertLessEqual(len(observed["result_retained_prefix"]), 2)
        for channel in legacy.CHANNELS:
            with self.subTest(channel=channel):
                fixture = self.fixture("buffer_replace")
                fixture.inject(CHANNEL=channel)
                observed = fixture.observe()
                self.refused(observed)
                self.assertFalse(observed["counts_complete"])
                self.assertFalse(observed["result_counts"][channel]["intact"])

    def test_08_unknown_closure_subtest_and_alias_refused_before_body(self):
        for review in ("subtest", "unused_subtest_alias"):
            observed = self.fixture(review).observe()
            self.refused(observed)
            self.assertEqual(observed["counts"]["testsRun"], 0)
        observed = self.fixture("unexpected_subtest").observe()
        self.refused(observed)
        self.assertIn("outer_subtest_forbidden", " ".join(observed["producer_errors"]))
        fixture = self.fixture(sources={"test_tiny": catalog.sample("        raise AssertionError('unreviewed')\n")})
        observed = fixture.observe()
        self.refused(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)
        self.assertIn("closure_source", observed["run_error"]["message"])

    def test_09_distinct_result_reentry_refused(self):
        child = self.fixture()
        outer = self.fixture("reentry")
        output = []
        outer.inject(reentry_bridge=catalog.reentry_bridge, REENTRY_BUNDLE=child.kwargs(), REENTRY_OUTPUT=output)
        observed = outer.observe()
        self.complete(observed)
        self.assertEqual(len(output), 1)
        self.refused(output[0])
        self.assertIn("distinct_result", output[0]["run_error"]["message"])
        self.assertEqual(output[0]["counts"]["testsRun"], 0)
        (outer.root / "reentry-full-payload.json").write_text(json.dumps(plain(output[0]), indent=2) + "\n")

    def test_10_placeholder_plan_is_not_shrunk(self):
        fixture = self.fixture("placeholder")
        index = next(index for index, binding in enumerate(fixture.bindings) if "::Sample." in binding.source_id)
        binding = fixture.bindings[index]
        before = copy.deepcopy(fixture.plan)
        observed = fixture.observe(suite=unittest.TestSuite([binding.case]), bindings=[binding],
            unit=dict(mode="discover", script="", source_ids=[binding.source_id]))
        self.complete(observed)
        self.assertEqual(fixture.plan, before)
        self.assertEqual(len(observed["unobserved_native_source_ids"]), 1)
        self.assertFalse(observed["plan_complete"])
        self.assertFalse(observed["execution_success"])
        self.assertFalse(observed["native_receipt_eligible"])

    def test_11_recomputed_policy_plan_source_and_binding(self):
        fixture = self.fixture()
        plan = copy.deepcopy(fixture.plan)
        plan["required_pairs"].clear()
        self.refused(fixture.observe(plan=plan))
        policy = copy.deepcopy(fixture.policy)
        policy["sources"].clear()
        self.refused(fixture.observe(policy=policy))
        fixture = self.fixture()
        binding = fixture.bindings[0]
        binding.function.__code__ = binding.code.replace()
        self.refused(fixture.observe())

    def test_12_input_mutation_and_missing_notifications(self):
        fixture = self.fixture("input_change")
        fixture.inject(MUTABLE_POLICY=fixture.policy)
        observed = fixture.observe()
        self.refused(observed)
        self.assertFalse(observed["postflight_complete"])
        observed = self.fixture("stop").observe()
        self.refused(observed)
        self.assertTrue(observed["unobserved_native_source_ids"])


    def test_13_inner_profile_removal_and_restore_refusal(self):
        for review in ("inner_remove_profile", "inner_restore_refusal"):
            with self.subTest(review=review):
                # 外側moduleの登録で内側loaderのsys.modules identityを隠さない。
                inner = self.fixture(review, sources={"test_inner": catalog.CATALOG[review]["test_tiny"]})
                state = {"armed": False, "refused": False}
                if review == "inner_restore_refusal":
                    def audit(event, args, state=state):
                        if event == "sys.setprofile" and state["armed"]:
                            state["armed"] = False
                            state["refused"] = True
                            raise RuntimeError("real one-shot audit restore refusal")
                    sys.addaudithook(audit)
                    inner.inject(STATE=state)
                outer = self.fixture("outer_inner")
                bundle = inner.kwargs()
                bundle.pop("closure_review")
                output = []
                outer.inject(inner_bridge=catalog.inner_bridge, INNER_BUNDLE=bundle, INNER_OUTPUT=output)
                original_setprofile = sys.setprofile
                try:
                    observed = outer.observe()
                    self.assertEqual(len(output), 1)
                    (outer.root / "inner-negative-full-payload.json").write_text(json.dumps(plain(output[0]), indent=2) + "\n")
                    (outer.root / "restore-probe.json").write_text(json.dumps(dict(
                        armed=state["armed"], refused=state["refused"],
                        profile_is_none=sys.getprofile() is None), indent=2) + "\n")
                    self.assertFalse(output[0]["events_complete"])
                    self.assertEqual(output[0]["counts"]["testsRun"], 1)
                    self.assertIsNone(output[0]["run_error"])
                    if review == "inner_remove_profile":
                        self.complete(observed)
                        self.assertFalse(output[0]["owned_before_restore"])
                        self.assertIsNone(output[0]["restore_error"])
                        self.assertTrue(output[0]["restored_identity"])
                    else:
                        self.refused(observed)
                        self.assertTrue(output[0]["owned_before_restore"])
                        self.assertEqual(output[0]["restore_error"], "RuntimeError")
                        self.assertFalse(output[0]["restored_identity"])
                        self.assertIsNotNone(sys.getprofile())
                        self.assertFalse(observed["restored_identity"])
                        self.assertTrue(state["refused"])
                finally:
                    state["armed"] = False
                    sys.setprofile = original_setprofile
                    original_setprofile(None)

    def test_14_existing_nested_refusal_unchanged(self):
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        outer = self.fixture("outer_inner")
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        output = []
        outer.inject(inner_bridge=catalog.inner_bridge, INNER_BUNDLE=bundle, INNER_OUTPUT=output)
        kwargs = outer.kwargs()
        # 旧APIのnested拒否をv2 leaseなしでそのまま検査する専用負例。
        outer.inject(inner_bridge=legacy_inner_bridge)
        kwargs.pop("closure_review")
        observation = legacy.observe_suite(**kwargs)
        self.assertEqual(len(output), 1)
        self.assertFalse(output[0]["events_complete"])
        self.assertEqual(output[0]["counts"]["testsRun"], 0)
        self.assertTrue(observation["owned_before_restore"])
        self.assertTrue(observation["restored_identity"])
        (outer.root / "legacy-nested-full-payload.json").write_text(json.dumps(plain(output[0]), indent=2) + "\n")

    def test_15_unknown_thread_super_exception_and_cpython_shape(self):
        observed = self.fixture("thread").observe()
        self.refused(observed)
        self.assertIn("callback_thread", observed["producer_errors"])
        observed = self.fixture("super_exception").observe()
        self.refused(observed)
        self.assertEqual(observed["super_callback_counts"]["addError"], 1)
        self.assertNotIn("addError", observed["super_completed_counts"])
        self.assertFalse(observed["counts_complete"])
        function = unittest.TestCase._addDuration
        code = function.__code__
        fixture = self.fixture()
        try:
            function.__code__ = code.replace()
            observed = fixture.observe()
            self.refused(observed)
            self.assertFalse(observed["stdlib_identity_before"])
            self.assertEqual(observed["counts"]["testsRun"], 0)
        finally:
            function.__code__ = code

    def test_16_unknown_helper_binding_and_import_rejected(self):
        fixture = self.fixture("cleanup_skip")
        fixture.loaded[0].module.Sample.boom.__code__ = fixture.loaded[0].module.Sample.boom.__code__.replace()
        observed = fixture.observe()
        self.refused(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)
        fixture = self.fixture()
        fixture.loaded[0].module.unittest = object()
        observed = fixture.observe()
        self.refused(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_17_unknown_profile_api_bindings_refused(self):
        for name in ("getprofile", "setprofile"):
            with self.subTest(binding=name):
                fixture = self.fixture()
                original = getattr(sys, name)
                foreign = object()
                try:
                    # 呼べないforeign identityを置き、observerが代替APIへ逃げないことを検査する。
                    support.set_sys_binding(name, foreign)
                    observed = fixture.observe()
                    self.refused(observed)
                    self.assertFalse(observed["stdlib_identity_before"])
                    self.assertEqual(observed["counts"]["testsRun"], 0)
                    self.assertFalse(observed["restore_attempted"])
                    self.assertIs(getattr(sys, name), foreign)
                finally:
                    support.set_sys_binding(name, original)

    def before_body(self, observed):
        self.refused(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)
        self.assertFalse(any(event["kind"] in ("start", "outcome", "end") for event in observed["events"]))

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

    def owned_probe(self, inner, bundle, probe, *, event, body_marker=None):
        # traceは実bridge境界で負例を注入するharness限定。suite/observerを代替しない。
        outer = self.fixture("outer_inner")
        output = []
        outer.inject(inner_bridge=catalog.inner_bridge, INNER_BUNDLE=bundle, INNER_OUTPUT=output)
        fired, errors = [], []
        previous = sys.gettrace()
        self.assertIsNone(previous)
        def trace(frame, kind, value):
            if body_marker is not None and kind == "call" and frame.f_code is inner.bindings[0].code:
                body_marker.write_text("ran")
            if (not fired and kind == event and frame.f_code is contract.invoke.__code__
                    and frame.f_locals.get("bundle") is bundle):
                fired.append(True)
                approved = contract._INNER_LEASES[0][1][0]
                try:
                    probe(approved, value)
                except BaseException as error:
                    errors.append(error)
            return trace
        try:
            sys.settrace(trace)
            observed = outer.observe()
        finally:
            sys.settrace(previous)
        if errors:
            raise errors[0]
        self.assertEqual(fired, [True])
        return observed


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

    def test_31_delegate_and_code_swap_at_bridge_refused_before_inner_body(self):
        for change in ("delegate", "code"):
            with self.subTest(change=change):
                inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
                bundle = inner.kwargs()
                bundle.pop("closure_review")
                helper_marker = inner.root / "foreign-helper-marker"
                body_marker = inner.root / "inner-body-marker"
                original = unittest.addModuleCleanup
                code = original.__code__
                def delegate(*args, **kwargs):
                    helper_marker.write_text("ran")
                    return original(*args, **kwargs)
                def probe(approved, observed):
                    if change == "delegate":
                        support.replace_add_module_cleanup(delegate)
                    else:
                        original.__code__ = code.replace()
                try:
                    outer = self.owned_probe(inner, bundle, probe, event="call", body_marker=body_marker)
                    self.refused(outer)
                    self.assertFalse(helper_marker.exists())
                    self.assertFalse(body_marker.exists())
                    self.assertEqual(bundle["suite"]._tests, inner.cases)
                    self.assertEqual(bundle["suite"]._removed_tests, 0)
                finally:
                    original.__code__ = code
                    support.replace_add_module_cleanup(original)

    def test_32_owner_current_nonce_and_expiry_are_required(self):
        saved = []
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        def probe(approved, observed):
            saved.append(approved)
            owner = callback_unit._OWNER
            self.assertIs(approved.owner, owner)
            self.assertTrue(owner.active)
            self.assertIs(approved.nonce, owner.nonce)
            try:
                callback_unit._OWNER = object()
                with self.assertRaisesRegex(InventoryError, "owner"):
                    catalog.inner_bridge(bundle)
            finally:
                callback_unit._OWNER = owner
            nonce = owner.nonce
            try:
                owner.nonce = object()
                with self.assertRaisesRegex(InventoryError, "nonce"):
                    catalog.inner_bridge(bundle)
            finally:
                owner.nonce = nonce
            self.assertEqual(bundle["suite"]._tests, inner.cases)
        outer = self.owned_probe(inner, bundle, probe, event="call")
        self.complete(outer)
        self.assertIsNone(callback_unit._OWNER)
        self.assertFalse(saved[0].owner.active)
        self.assertIsNone(saved[0].owner.frame)
        with self.assertRaisesRegex(InventoryError, "owner"):
            contract.verify_seal(saved[0], initial=False)
        with self.assertRaisesRegex(InventoryError, "owner"):
            contract.enter(saved)
        with self.assertRaisesRegex(InventoryError, "owner"):
            contract._begin_outer(saved[0].owner)
        with self.assertRaises(InventoryError):
            catalog.inner_bridge(bundle)
        self.assertEqual(contract._INNER_LEASES, [])

    def test_33_regular_outer_inner_after_rejections_and_lifecycle_teardown(self):
        for review in ("plain", "inner_remove_profile"):
            with self.subTest(review=review):
                inner = self.fixture(review, sources={"test_inner": catalog.CATALOG[review]["test_tiny"]})
                bundle = inner.kwargs()
                bundle.pop("closure_review")
                captured = []
                def probe(approved, observed):
                    captured.append(approved)
                outer = self.owned_probe(inner, bundle, probe, event="call")
                self.complete(outer)
                self.assertIsNone(callback_unit._OWNER)
                self.assertFalse(captured[0].owner.active)
                self.assertEqual(contract._INNER_LEASES, [])
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        def invalid(approved, observed):
            bundle["policy"]["sources"].clear()
        self.refused(self.owned_probe(inner, bundle, invalid, event="call"))
        self.assertIsNone(callback_unit._OWNER)
        self.assertEqual(contract._INNER_LEASES, [])

    def test_34_finite_module_callable_literal_inventory(self):
        roots = dict(unittest=unittest, sys=sys, threading=contract.threading)
        referenced = set()
        covered = {(module.__name__, name) for module, name, value, code in contract.MODULE_CALLABLES}
        for sources in catalog.CATALOG.values():
            for raw in sources.values():
                for node in ast.walk(ast.parse(raw)):
                    if type(node) is not ast.Attribute:
                        continue
                    chain, cursor = [], node
                    while type(cursor) is ast.Attribute:
                        chain.append(cursor.attr)
                        cursor = cursor.value
                    if type(cursor) is not ast.Name or cursor.id not in roots:
                        continue
                    value = roots[cursor.id]
                    for name in reversed(chain):
                        if type(value) is not ModuleType or name not in vars(value):
                            break
                        module, value = value, vars(value)[name]
                        if callable(value):
                            referenced.add((module.__name__, name))
        self.assertTrue(referenced)
        self.assertLessEqual(referenced, covered)
        for module, name, value, code in contract.MODULE_CALLABLES:
            self.assertIs(vars(module)[name], value)
            if code is not None:
                self.assertIs(value.__code__, code)

    def test_35_spoofed_current_without_real_outer_invocation_refused(self):
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        owner = contract._OuterOwner(sys._getframe(), object(), contract.threading.get_ident(), active=True)
        self.assertIsNone(callback_unit._OWNER)
        try:
            callback_unit._OWNER = owner
            with self.assertRaisesRegex(InventoryError, "invocation"):
                contract.seal(bundle)
            with self.assertRaisesRegex(InventoryError, "invocation"):
                contract.enter([])
            with self.assertRaisesRegex(InventoryError, "issue"):
                contract._begin_outer(owner)
        finally:
            callback_unit._OWNER = None
        self.assertEqual(bundle["suite"]._tests, inner.cases)
        self.assertEqual(bundle["suite"]._removed_tests, 0)
        self.assertEqual(contract._INNER_LEASES, [])


class CallbackPortabilityTests(unittest.TestCase):
    def test_module_derived_root_is_cwd_independent(self):
        expected = Path(__file__).resolve().parent.parent.parent
        before = Path.cwd()
        temporary = paths.new_fixture_root("cwd-")
        try:
            os.chdir(temporary)
            self.assertEqual(paths.repo_root(), expected)
            self.assertEqual(paths.fixture_parent(), expected / "tmp/acceptance/native-callback-unit")
        finally:
            os.chdir(before)

    def test_fixture_generation_does_not_change_source_inventory(self):
        root = paths.repo_root()
        before_files = [(str(path.relative_to(root)), digest(path.read_bytes())) for path in source_files(root)]
        before_inventory = build_inventory(root)
        fixture = Fixture()
        self.addCleanup(fixture.close)
        self.assertTrue(fixture.observe()["finished"])
        self.assertEqual(before_files, [(str(path.relative_to(root)), digest(path.read_bytes()))
                                        for path in source_files(root)])
        self.assertEqual(before_inventory, build_inventory(root))
        self.assertEqual(fixture.root.parent, root / "tmp/acceptance/native-callback-unit")

    def test_exclusive_roots_and_invalid_prefix_refusal(self):
        first = paths.new_fixture_root("exclusive-")
        second = paths.new_fixture_root("exclusive-")
        self.assertNotEqual(first, second)
        self.assertTrue(paths.is_fixture_root(first))
        self.assertTrue(paths.is_fixture_root(second))
        with self.assertRaises(InventoryError):
            paths.new_fixture_root("../outside")
        with self.assertRaises(InventoryError):
            paths.new_fixture_root("/outside")

    def test_external_and_symlink_roots_refused(self):
        root = paths.new_fixture_root("symlink-")
        link = root / "alias"
        link.symlink_to(root, target_is_directory=True)
        self.assertFalse(paths.is_fixture_root(link))
        self.assertFalse(paths.is_fixture_root(paths.repo_root()))
        self.assertFalse(paths.is_fixture_root(root / ".."))

    def test_no_generic_imports_or_package_fixture_output(self):
        self.assertFalse((Path(callback_unit.__file__).parent / "fixtures").exists())
        self.assertNotIn("callback_unit", sys.modules)
        self.assertNotIn("callback_binding", sys.modules)
        self.assertNotIn("callback_callers", sys.modules)
        self.assertNotIn("closure_contract", sys.modules)
        self.assertNotIn("fixture_catalog", sys.modules)
        self.assertEqual(callback_unit.__package__, "runner_platform")
        self.assertTrue(sys.dont_write_bytecode)


if __name__ == "__main__":
    unittest.main()
