"""Reviewed tiny real tempFS fixtures, exclusively same-process observer units."""

import ast
import copy
from dataclasses import replace
import json
import os
from pathlib import Path
import sys
import tempfile
from types import CodeType, MappingProxyType, ModuleType
import unittest

from runner_platform.common import digest, packed
from runner_platform.inventory import build_inventory, plan_native
from runner_platform.native_reporter import observe_suite
from runner_platform.native_reporter_binding import LoadedModule, bind_case
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from runner_platform.event_lifecycle import lifecycle_violations
from runner_platform.event_obligations import obligation_violations
from runner_platform.collection_contract import host_os
from runner_platform.native_reporter_test_support import main_alias


ARTIFACT = (
    Path(__file__).resolve().parents[2]
    / "tmp" / "acceptance" / "native-reporter-unit-20261023"
)


def plain(value):
    if type(value) in (dict, MappingProxyType):
        return {key: plain(item) for key, item in value.items()}
    if type(value) in (tuple, list):
        return [plain(item) for item in value]
    return value


class Fixture:
    def __init__(self, sources):
        parent = ARTIFACT / "fixtures"
        parent.mkdir(parents=True, exist_ok=True)
        self.root = Path(tempfile.mkdtemp(prefix="reviewed-", dir=parent)).resolve()
        testing = self.root / "scripts/testing"
        testing.mkdir(parents=True)
        for name, source in sources.items():
            (testing / (name + ".py")).write_text(source, encoding="utf-8")
        self.inventory = build_inventory(self.root)
        self.policy = dict(schema_version=1, sources={})
        for row in self.inventory["rows"]:
            obligations = copy.deepcopy(row["subtest_obligations"])
            for item in obligations:
                if item["resolution"] == "unresolved":
                    item.update(resolution="explicit", cases=["reviewed finite fixture branch; not a success claim"])
            self.policy["sources"][row["source_id"]] = dict(classification="P", required_os=["linux", "macos", "windows"],
                positive_os=["linux", "macos", "windows"], negative_os=[], subtest_obligations=obligations)
        self.plan = plan_native(self.inventory, self.policy, host_os())
        self.loaded = []
        self.bindings = []
        self.cases = []
        self.modules = []
        for name in sources:
            filename = str(testing / (name + ".py"))
            raw = Path(filename).read_bytes()
            compiled = compile(raw, filename, "exec")
            module = ModuleType(name)
            module.__file__ = filename
            self.modules.append((name, sys.modules.get(name)))
            sys.modules[name] = module
            exec(compiled, module.__dict__)
            main_rows = [row for row in self.inventory["rows"] if row["source_id"].split("::")[0] == "scripts/testing/" + name + ".py"
                         and row["collection_mode"] == "main_only"]
            alias_cls = None
            if main_rows:
                mixin = main_rows[0]["source_id"].split("::")[1].split(".")[0]
                wrapper = main_rows[0]["runtime_aliases"][0].split(".")[1]
                self.modules.append(("__main__", sys.modules.get("__main__")))
                alias_cls = main_alias(module, compiled, mixin, wrapper)
                sys.modules["__main__"] = module
            loaded = LoadedModule(module, filename, raw, compiled, "main_only" if main_rows else "discover")
            self.loaded.append(loaded)
            for row in self.inventory["rows"]:
                if row["source_id"].split("::")[0] != "scripts/testing/" + name + ".py":
                    continue
                cls, method = row["source_id"].split("::")[1].split(".")
                case = (alias_cls or module.__dict__[cls])(method)
                self.cases.append(case)
                self.bindings.append(bind_case(case, loaded, self.root))
        mode = self.loaded[0].mode
        self.unit = dict(mode=mode, script=self.bindings[0].definition_file if mode == "main_only" else "",
                         source_ids=[binding.source_id for binding in self.bindings])

    def close(self):
        for name, previous in self.modules:
            if previous is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = previous

    def observe(self, **changes):
        kwargs = dict(inventory=self.inventory, policy=self.policy, plan=self.plan,
                      suite=unittest.TestSuite(self.cases), bindings=self.bindings,
                      root=self.root, unit=self.unit, limits=dict(DEFAULT_LIMITS))
        kwargs.update(changes)
        observed = observe_suite(**kwargs)
        target = self.root / ("observation-" + str(len(list(self.root.glob("observation-*.json")))) + ".json")
        target.write_text(json.dumps(plain(observed), ensure_ascii=True, indent=2) + "\n")
        return observed


def sample(body="  pass\n", before="", after="", decorators=""):
    return "import unittest\n" + before + "class Sample(unittest.TestCase):\n" + decorators + " def test_one(self):\n" + body + after


class NativeReporterTests(unittest.TestCase):
    def fixture(self, source=None, sources=None):
        fixture = Fixture(sources or {"test_sample": source or sample()})
        self.addCleanup(fixture.close)
        return fixture

    def complete(self, observation):
        self.assertEqual(observation["producer_errors"], ())
        self.assertIsNone(observation["run_error"])
        self.assertTrue(observation["events_complete"])
        self.assertTrue(observation["counts_complete"])
        self.assertTrue(observation["restored_identity"])
        self.assertTrue(observation["owned_before_restore"])
        self.assertEqual(observation["events"][-1]["reason"], "finished")

    def rejected(self, observation):
        self.assertFalse(observation["events_complete"])
        self.assertTrue(observation["producer_errors"])
        self.assertFalse(any(event["kind"] == "end" and event["reason"] == "finished" for event in observation["events"]))

    def test_actual_success_deep_immutable_and_source_identity(self):
        fixture = self.fixture()
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual([item["kind"] for item in observed["events"]], ["start", "outcome", "stop", "end"])
        self.assertEqual(observed["counts"]["testsRun"], 1)
        self.assertEqual(observed["source_before"], observed["source_after"])
        self.assertEqual(observed["method_identity_before"], (True,))
        self.assertEqual(observed["method_identity_after"], (True,))
        with self.assertRaises(TypeError):
            observed["counts"]["testsRun"] = 9
        with self.assertRaises(TypeError):
            observed["events"][0]["kind"] = "forged"
        self.assertNotIn("native_execution_receipt", observed)
        self.assertNotIn("collection_digest", observed)
        fixture.unit["source_ids"].clear()
        self.assertEqual(len(observed["unit"]["source_ids"]), 1)

    def test_body_failure_teardown_and_lifo_duplicate_cleanup(self):
        fixture = self.fixture(sample("  self.addCleanup(self.boom, 'same')\n  self.addCleanup(self.boom, 'same')\n  self.fail('body')\n",
            after=" def boom(self, message): raise RuntimeError(message)\n def tearDown(self): raise RuntimeError('teardown')\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual([item.get("outcome", item["kind"]) for item in observed["events"]],
                         ["start", "failure", "error", "error", "error", "stop", "end"])
        self.assertEqual(observed["counts"]["failures"], 1)
        self.assertEqual(observed["counts"]["errors"], 3)
        events = plain(observed["events"])
        codes = {item.code for item in lifecycle_violations(fixture.inventory, fixture.plan, events)}
        self.assertTrue(codes)

    def test_setup_error_does_not_run_body_or_teardown(self):
        fixture = self.fixture(sample("  raise AssertionError('body must not run')\n",
            after=" def setUp(self): raise RuntimeError('setup')\n def tearDown(self): raise AssertionError('teardown must not run')\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["errors"], 1)
        self.assertEqual(observed["counts"]["failures"], 0)
        self.assertEqual(observed["events"][1]["detail"]["message"], "setup")

    def test_nested_same_line_nonascii_typed_order(self):
        fixture = self.fixture(sample("  shared = [1]\n  with self.subTest(outer=1, shadow=0):\n   with self.subTest(shadow=2, inner=(True, 1, [1], b'\\x00\\xff', 1.5, float('nan'), float('inf'), -float('inf'), shared, shared)):\n    pass\n  label = '日本語'; a = self.subTest(same=1); b = self.subTest(same=1)\n  with b: pass\n  with a: pass\n"))
        observed = fixture.observe()
        self.complete(observed)
        subs = [item for item in observed["events"] if item["kind"] == "subtest"]
        self.assertEqual(len(subs), 4)
        self.assertEqual(list(subs[0]["params"]), ["shadow", "inner", "outer"])
        self.assertEqual(subs[0]["params"]["shadow"]["value"], "2")
        types = [item["type"] for item in subs[0]["params"]["inner"]["items"]]
        self.assertEqual(types[:6], ["bool", "int", "list", "bytes", "float", "float"])
        self.assertEqual([item["value"] for item in subs[0]["params"]["inner"]["items"][5:8]], ["nan", "+inf", "-inf"])
        self.assertNotEqual(subs[2]["callsite"], subs[3]["callsite"])
        self.assertEqual(observed["usage"]["helpers"], 4)
        self.assertEqual(observed["usage"]["constructors"], 4)
        codes = {item.code for item in obligation_violations(fixture.inventory, fixture.policy, fixture.plan, plain(observed["events"]))}
        self.assertIn("obligation_binding_pending", codes)

    def test_unused_helper_is_not_a_missing_callback(self):
        fixture = self.fixture(sample("  unused = self.subTest(value=1)\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(observed["contexts"][0]["entered"], False)
        self.assertEqual(observed["contexts"][0]["constructed"], False)
        self.assertFalse(any(item["kind"] == "subtest" for item in observed["events"]))

    def test_nested_failure_does_not_synthesize_parent_outcome(self):
        fixture = self.fixture(sample("  with self.subTest(outer=1):\n   with self.subTest(inner=2):\n    self.fail('inside')\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual([item["kind"] for item in observed["events"]], ["start", "subtest", "stop", "end"])
        self.assertEqual(observed["counts"]["failures"], 1)
        self.assertEqual([item["notified"] for item in observed["contexts"]], [False, True])

    def test_subtest_skip_and_outer_absence(self):
        fixture = self.fixture(sample("  with self.subTest(outer=1):\n   with self.subTest(inner=2):\n    self.skipTest('inside')\n"))
        observed = fixture.observe()
        self.complete(observed)
        subs = [item for item in observed["events"] if item["kind"] == "subtest"]
        self.assertEqual(len(subs), 1)
        self.assertEqual(subs[0]["outcome"], "skip")
        self.assertEqual(observed["counts"]["skipped"], 1)

    def test_expected_failure_subtest_has_no_invented_notification(self):
        fixture = self.fixture(sample("  with self.subTest(value=1):\n   self.fail('expected')\n", decorators=" @unittest.expectedFailure\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["expectedFailures"], 1)
        self.assertEqual(observed["events"][1]["outcome"], "expected_failure")
        self.assertFalse(observed["contexts"][0]["notified"])

    def test_unexpected_success_is_not_pass(self):
        observed = self.fixture(sample(decorators=" @unittest.expectedFailure\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["unexpectedSuccesses"], 1)
        self.assertEqual(observed["events"][1]["outcome"], "unexpected_success")

    def test_regular_skip_is_not_subtest_or_pass(self):
        observed = self.fixture(sample("  self.skipTest('regular')\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["events"][1]["outcome"], "skip")
        self.assertEqual(observed["events"][1]["kind"], "outcome")

    def test_class_setup_error_has_no_fake_start(self):
        observed = self.fixture(sample(after=" @classmethod\n def setUpClass(cls): raise RuntimeError('class setup')\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)
        self.assertEqual([event["kind"] for event in observed["events"]], ["harness", "end"])
        self.assertEqual(observed["events"][0]["owner"], "scripts/testing/test_sample.py::Sample")
        self.assertEqual(len(observed["unobserved_native_source_ids"]), 1)

    def test_module_setup_error_has_module_owner(self):
        observed = self.fixture(sample(before="def setUpModule(): raise RuntimeError('module setup')\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["events"][0]["scope"], "module")
        self.assertEqual(observed["events"][0]["owner"], "scripts/testing/test_sample.py")
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_class_setup_skip_is_harness_only(self):
        observed = self.fixture(sample(after=" @classmethod\n def setUpClass(cls): raise unittest.SkipTest('class skip')\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["events"][0]["outcome"], "skip")
        self.assertEqual(observed["events"][0]["kind"], "harness")

    def test_module_setup_skip_is_harness_only(self):
        observed = self.fixture(sample(before="def setUpModule(): raise unittest.SkipTest('module skip')\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["events"][0]["outcome"], "skip")
        self.assertEqual(observed["events"][0]["scope"], "module")

    def test_same_named_classes_old_module_and_final_cleanup_owner(self):
        one = sample(before="def tearDownModule(): raise RuntimeError('old module')\n",
                     after=" @classmethod\n def setUpClass(cls):\n  cls.addClassCleanup(cls.boom, 'first')\n  cls.addClassCleanup(cls.boom, 'second')\n @staticmethod\n def boom(message): raise RuntimeError(message)\n")
        fixture = self.fixture(sources={"test_alpha": one, "test_beta": one})
        observed = fixture.observe()
        self.complete(observed)
        harness = [event for event in observed["events"] if event["kind"] == "harness"]
        self.assertEqual([event["owner"] for event in harness], [
            "scripts/testing/test_alpha.py::Sample", "scripts/testing/test_alpha.py::Sample", "scripts/testing/test_alpha.py",
            "scripts/testing/test_beta.py::Sample", "scripts/testing/test_beta.py::Sample", "scripts/testing/test_beta.py"])
        self.assertEqual([event["detail"]["message"] for event in harness], ["second", "first", "old module"] * 2)
        self.assertEqual(observed["events"][-2]["kind"], "harness")

    def test_module_cleanup_runs_all_but_notifies_first_only(self):
        fixture = self.fixture(sample(before="seen = []\ndef boom(message):\n seen.append(message)\n raise RuntimeError(message)\ndef setUpModule():\n unittest.addModuleCleanup(boom, 'first')\n unittest.addModuleCleanup(boom, 'second')\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(fixture.loaded[0].module.seen, ["second", "first"])
        harness = [event for event in observed["events"] if event["kind"] == "harness"]
        self.assertEqual(len(harness), 1)
        self.assertEqual(harness[0]["detail"]["message"], "second")

    def test_keyboard_interrupt_keeps_real_stop_without_finished(self):
        observed = self.fixture(sample("  raise KeyboardInterrupt()\n")).observe()
        self.rejected(observed)
        self.assertFalse(observed["counts_complete"])
        self.assertEqual([event["kind"] for event in observed["events"]], ["start", "stop"])
        self.assertTrue(observed["restored_identity"])

    def test_existing_profile_rejected_without_replacement(self):
        profile = lambda frame, event, arg: None
        sys.setprofile(profile)
        try:
            observed = self.fixture().observe()
            self.assertIs(sys.getprofile(), profile)
        finally:
            sys.setprofile(None)
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_profile_removed_mid_body_stays_incomplete_after_restore(self):
        observed = self.fixture(sample("  sys.setprofile(None)\n", before="import sys\n")).observe()
        self.rejected(observed)
        self.assertTrue(observed["restored_identity"])
        self.assertFalse(observed["owned_before_restore"])
        self.assertIn("profile_ownership", observed["producer_errors"])

    def test_unknown_value_does_not_call_repr_str_iter_or_bytes(self):
        source = sample("  with self.subTest(value=Bad()): pass\n", before="calls = []\nclass Bad:\n def __repr__(self): calls.append('repr'); raise AssertionError()\n def __str__(self): calls.append('str'); raise AssertionError()\n def __iter__(self): calls.append('iter'); raise AssertionError()\n def __bytes__(self): calls.append('bytes'); raise AssertionError()\n")
        fixture = self.fixture(source)
        observed = fixture.observe()
        self.rejected(observed)
        self.assertEqual(fixture.loaded[0].module.calls, [])

    def test_cycle_rejected_shared_values_accepted(self):
        observed = self.fixture(sample("  value = []; value.append(value)\n  with self.subTest(value=value): pass\n")).observe()
        self.rejected(observed)

    def test_param_mutation_at_callback_is_rejected(self):
        observed = self.fixture(sample("  value = [1]\n  with self.subTest(value=value): value.append(2)\n")).observe()
        self.rejected(observed)

    def test_detail_unsupported_exception_does_not_call_str(self):
        fixture = self.fixture(sample("  raise Bad()\n", before="calls = []\nclass Bad(Exception):\n def __str__(self): calls.append('str'); raise AssertionError()\n"))
        observed = fixture.observe()
        self.rejected(observed)
        self.assertEqual(fixture.loaded[0].module.calls, [])
        self.assertEqual(observed["counts"]["errors"], 1)
        self.assertTrue(observed["counts_complete"])

    def test_detail_exact_and_one_over_text_boundary(self):
        limits = dict(DEFAULT_LIMITS, text_bytes=2048)
        exact = self.fixture(sample("  raise RuntimeError('x' * 2048)\n")).observe(limits=limits)
        self.complete(exact)
        overflow = self.fixture(sample("  raise RuntimeError('x' * 2049)\n")).observe(limits=limits)
        self.rejected(overflow)
        self.assertEqual(overflow["counts"]["errors"], 1)

    def test_event_prefix_budget_does_not_finish_from_counts(self):
        observed = self.fixture().observe(limits=dict(DEFAULT_LIMITS, events=2))
        self.rejected(observed)
        self.assertEqual(len(observed["events"]), 2)
        self.assertEqual(observed["counts"]["testsRun"], 1)
        self.assertTrue(observed["counts_complete"])

    def test_helper_and_pending_context_bounds(self):
        source = sample("  a = self.subTest(value=1); b = self.subTest(value=2)\n  with a: pass\n  with b: pass\n")
        first = self.fixture(source).observe(limits=dict(DEFAULT_LIMITS, helpers=1))
        self.rejected(first)
        second = self.fixture(source).observe(limits=dict(DEFAULT_LIMITS, pending_contexts=1))
        self.rejected(second)
        self.assertEqual(second["usage"]["pending_peak"], 1)

    def test_constructor_bound(self):
        observed = self.fixture(sample("  with self.subTest(value=1): pass\n  with self.subTest(value=2): pass\n")).observe(limits=dict(DEFAULT_LIMITS, constructors=1))
        self.rejected(observed)
        self.assertEqual(observed["usage"]["constructors"], 2)

    def test_diagnostic_overflow_is_explicit(self):
        observed = self.fixture(sample("  sys.setprofile(None)\n", before="import sys\n")).observe(limits=dict(DEFAULT_LIMITS, diagnostics=1))
        self.rejected(observed)
        self.assertTrue(observed["diagnostic_overflow"])
        self.assertEqual(len(observed["producer_errors"]), 1)

    def test_bytes_hex_exact_and_one_over(self):
        limits = dict(DEFAULT_LIMITS, text_bytes=2048)
        exact = self.fixture(sample("  with self.subTest(value=b'x' * 1024): pass\n")).observe(limits=limits)
        self.complete(exact)
        over = self.fixture(sample("  with self.subTest(value=b'x' * 1025): pass\n")).observe(limits=limits)
        self.rejected(over)

    def test_typed_depth_and_items_bounds(self):
        first = self.fixture(sample("  with self.subTest(value=[[[1]]]): pass\n")).observe(limits=dict(DEFAULT_LIMITS, typed_depth=2))
        self.rejected(first)
        second = self.fixture(sample("  with self.subTest(value=[1, 2]): pass\n")).observe(limits=dict(DEFAULT_LIMITS, typed_items=1))
        self.rejected(second)

    def test_integer_snapshot_uses_no_safety_limit_override(self):
        before = sys.get_int_max_str_digits()
        observed = self.fixture(sample("  with self.subTest(value=10 ** 4096): pass\n")).observe()
        self.rejected(observed)
        self.assertEqual(sys.get_int_max_str_digits(), before)

    def test_unknown_alias_and_different_case_instance_rejected(self):
        fixture = self.fixture()
        binding = fixture.bindings[0]
        wrong = replace(binding, runtime_id="foreign.Sample.test_one")
        observed = fixture.observe(bindings=[wrong])
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)
        other = binding.cls("test_one")
        observed = fixture.observe(suite=unittest.TestSuite([other]))
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_duplicate_leaf_missing_extra_binding_rejected_before_body(self):
        fixture = self.fixture()
        a = fixture.observe(suite=unittest.TestSuite(fixture.cases * 2))
        b = fixture.observe(bindings=[])
        c = fixture.observe(bindings=fixture.bindings * 2)
        for observed in (a, b, c):
            self.rejected(observed)
            self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_foreign_and_plan_tampering_rejected(self):
        fixture = self.fixture()
        plan = copy.deepcopy(fixture.plan)
        plan["required_pairs"] = []
        observed = fixture.observe(plan=plan)
        self.rejected(observed)
        unknown = dict(fixture.unit, source_ids=["scripts/testing/foreign.py::Sample.test_one"])
        self.rejected(fixture.observe(unit=unknown))

    def test_unknown_suite_override_rejected(self):
        fixture = self.fixture()
        self.rejected(fixture.observe(suite=unittest.BaseTestSuite(fixture.cases)))

    def test_run_override_rejected_before_body(self):
        fixture = self.fixture(sample(after=" def run(self, result=None): raise AssertionError('not called')\n"))
        observed = fixture.observe()
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_method_code_mutation_rejected(self):
        fixture = self.fixture()
        binding = fixture.bindings[0]
        original = binding.function.__code__
        binding.function.__code__ = original.replace(co_name="changed")
        try:
            observed = fixture.observe()
        finally:
            binding.function.__code__ = original
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_source_hash_mutation_rejected_before_body(self):
        fixture = self.fixture()
        Path(fixture.loaded[0].filename).write_bytes(fixture.loaded[0].raw + b"\n")
        observed = fixture.observe()
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_subset_keeps_full_plan_and_returns_unobserved_native(self):
        fixture = self.fixture(sources={"test_alpha": sample(), "test_beta": sample()})
        binding = fixture.bindings[0]
        observed = fixture.observe(suite=unittest.TestSuite([binding.case]), bindings=[binding],
                                   unit=dict(fixture.unit, source_ids=[binding.source_id]))
        self.complete(observed)
        self.assertEqual(len(observed["unobserved_native_source_ids"]), 1)
        self.assertEqual(len(fixture.plan["required_pairs"]), 2)

    def test_limits_cannot_relax_existing_bounds(self):
        fixture = self.fixture()
        with self.assertRaises(ValueError):
            fixture.observe(limits=dict(DEFAULT_LIMITS, events=100001))

    def test_real_audit_refusal_of_profile_restore_is_not_hidden(self):
        state = {"armed": False, "refused": False}
        def audit(event, args):
            if event == "sys.setprofile" and state["armed"]:
                state["armed"] = False
                state["refused"] = True
                raise RuntimeError("reviewed one-shot restore refusal")
        sys.addaudithook(audit)
        fixture = self.fixture(sample("  state['armed'] = True\n"))
        fixture.loaded[0].module.state = state
        try:
            observed = fixture.observe()
            self.assertTrue(state["refused"])
            self.assertEqual(observed["restore_error"], "RuntimeError")
            self.assertFalse(observed["restored_identity"])
            self.rejected(observed)
        finally:
            state["armed"] = False
            sys.setprofile(None)

    def test_real_super_callback_exception_preserves_incomplete_counts(self):
        fixture = self.fixture(sample("  self._outcome.result.errors = Sink()\n  raise RuntimeError('body')\n",
            before="class Sink:\n def append(self, item): raise RuntimeError('super append refused')\n def __len__(self): return 0\n"))
        observed = fixture.observe()
        self.rejected(observed)
        self.assertFalse(observed["counts_complete"])
        self.assertIn("RuntimeError", observed["run_error"])
        self.assertEqual(observed["callback_counts"]["addError"], 1)
        self.assertEqual([item["kind"] for item in observed["events"]], ["start", "outcome", "stop"])

    def test_nested_observer_refuses_without_replacing_outer_profile(self):
        fixture = self.fixture(sample("  nested_results.append(nested_call())\n"))
        nested_results = []
        fixture.loaded[0].module.nested_results = nested_results
        fixture.loaded[0].module.nested_call = fixture.observe
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(len(nested_results), 1)
        self.rejected(nested_results[0])
        self.assertEqual(nested_results[0]["counts"]["testsRun"], 0)

    def test_actual_helper_from_another_method_is_not_guessed(self):
        fixture = self.fixture(sample("  with self.other(): pass\n",
            after=" def other(self): return self.subTest(value=1)\n"))
        observed = fixture.observe()
        self.rejected(observed)
        self.assertFalse(any(item["kind"] == "subtest" for item in observed["events"]))

    def test_missing_exact_offset_map_rejects_actual_callback(self):
        observed = self.fixture(sample("  self._outcome.result.recorder.positions[id(self)].clear()\n  with self.subTest(value=1): pass\n")).observe()
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 1)

    def test_ambiguous_ast_span_rejects_actual_callback(self):
        observed = self.fixture(sample("  record = self._outcome.result.recorder\n  record.callsites[id(self)] *= 2\n  with self.subTest(value=1): pass\n")).observe()
        self.rejected(observed)

    def test_duplicate_real_callback_rejected_without_second_event(self):
        observed = self.fixture(sample("  with self.subTest(value=1):\n   sub = self._subtest\n  self._outcome.result.addSubTest(self, sub, None)\n")).observe()
        self.rejected(observed)
        self.assertEqual(sum(item["kind"] == "subtest" for item in observed["events"]), 1)

    def test_unknown_chainmap_subclass_callback_is_rejected_no_items_hook(self):
        fixture = self.fixture(sample("  with self.subTest(value=1):\n   self._subtest.params = Foreign()\n",
            before="calls = []\nclass Foreign:\n def items(self): calls.append('items'); raise AssertionError()\n"))
        observed = fixture.observe()
        self.rejected(observed)
        self.assertEqual(fixture.loaded[0].module.calls, [])

    def test_utf8_exact_and_one_over_before_encoding(self):
        limits = dict(DEFAULT_LIMITS, text_bytes=2048)
        exact = self.fixture(sample("  with self.subTest(value='日' * 682 + 'ab'): pass\n")).observe(limits=limits)
        self.complete(exact)
        over = self.fixture(sample("  with self.subTest(value='日' * 683): pass\n")).observe(limits=limits)
        self.rejected(over)

    def test_json_bytes_nodes_and_depth_budgets_preserve_prefix(self):
        for limits in (dict(DEFAULT_LIMITS, raw_bytes=128), dict(DEFAULT_LIMITS, json_nodes=8),
                       dict(DEFAULT_LIMITS, json_depth=1), dict(DEFAULT_LIMITS, object_keys=2)):
            observed = self.fixture().observe(limits=limits)
            self.rejected(observed)
            self.assertEqual(observed["counts"]["testsRun"], 1)

    def test_owner_frame_bound_rejects_without_runner_fallback(self):
        observed = self.fixture(sample(after=" @classmethod\n def setUpClass(cls): raise RuntimeError('setup')\n")).observe(limits=dict(DEFAULT_LIMITS, owner_frames=1))
        self.rejected(observed)
        self.assertFalse(any(item["kind"] == "harness" for item in observed["events"]))

    def test_dynamic_method_descriptor_is_rejected_before_suite(self):
        fixture = self.fixture()
        binding = fixture.bindings[0]
        original = binding.function
        from runner_platform.native_reporter_test_support import replace_method
        replace_method(binding, property(lambda self: (_ for _ in ()).throw(AssertionError("descriptor called"))))
        try:
            observed = fixture.observe()
        finally:
            replace_method(binding, original)
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_cross_source_mutation_at_start_does_not_run_new_body(self):
        source = "import unittest\nclass Sample(unittest.TestCase):\n def test_a(self):\n  mutate()\n def test_b(self): pass\ndef replacement(self):\n marker.append('forbidden body')\n"
        fixture = self.fixture(source)
        marker = []
        fixture.loaded[0].module.marker = marker
        from runner_platform.native_reporter_test_support import replace_method
        binding = fixture.bindings[1]
        fixture.loaded[0].module.mutate = lambda: replace_method(binding, fixture.loaded[0].module.replacement)
        observed = fixture.observe()
        self.rejected(observed)
        self.assertFalse(observed["counts_complete"])
        self.assertEqual(marker, [])

    def test_body_source_change_is_retained_as_non_success(self):
        fixture = self.fixture(sample("  source_path.write_bytes(source_path.read_bytes() + b'\\n')\n"))
        fixture.loaded[0].module.source_path = Path(fixture.loaded[0].filename)
        observed = fixture.observe()
        self.rejected(observed)
        self.assertNotEqual(observed["source_before"], observed["source_after"])

    def test_main_only_alias_preserves_definition_owner_and_exact_runtime(self):
        source = "import unittest\nclass ControllerIPC:\n def test_one(self):\n  with self.subTest(value=1): pass\n @classmethod\n def tearDownClass(cls): raise RuntimeError('final alias cleanup')\nif __name__ == '__main__':\n from workspace_content_oracle_producer.platforms import require_controller_platform\n require_controller_platform()\n class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass\n unittest.main()\n"
        fixture = self.fixture(sources={"test_workspace_content_oracle_controller_ipc": source})
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(fixture.bindings[0].runtime_id, "__main__.LocalControllerIPC.test_one")
        source_id = "scripts/testing/test_workspace_content_oracle_controller_ipc.py::ControllerIPC.test_one"
        self.assertEqual(observed["events"][0]["source_id"], source_id)
        self.assertEqual(observed["events"][-2]["owner"], source_id.rsplit(".", 1)[0])
        self.assertEqual(observed["counts"]["errors"], 1)
        wrong = dict(fixture.unit, script="scripts/testing/foreign.py")
        self.rejected(fixture.observe(unit=wrong))

    def test_existing_collection_gate_still_rejects_declared_expected_failure(self):
        from runner_platform.collection_join import join_candidates
        from runner_platform.reporter import candidates
        fixture = self.fixture(sample(decorators=" @unittest.expectedFailure\n"))
        actual = candidates(unittest.TestSuite(fixture.cases), fixture.root)
        self.assertTrue(actual[0]["expected_failure"])
        with self.assertRaises(ValueError):
            join_candidates(fixture.inventory, fixture.plan, [(fixture.unit, actual)])
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["unexpectedSuccesses"], 1)

    def test_complete_actual_events_remain_audit_inputs_not_receipts(self):
        fixture = self.fixture(sample("  with self.subTest(value=1): pass\n"))
        observed = fixture.observe()
        self.complete(observed)
        events = plain(observed["events"])
        self.assertEqual(lifecycle_violations(fixture.inventory, fixture.plan, events), [])
        self.assertEqual(obligation_violations(fixture.inventory, fixture.policy, fixture.plan, events), [])
        self.assertNotIn("passed", observed)

    def test_event_bytes_cost_matches_canonical_codec_encoding(self):
        observed = self.fixture(sample("  with self.subTest(value='\\x7f日\\n😀'): pass\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["usage"]["bytes"], len(packed(plain(observed["events"]))))

    def test_input_policy_mutation_is_not_rehashed_as_original_input(self):
        fixture = self.fixture(sample("  policy['sources'][source]['negative_os'].append('linux')\n"))
        module = fixture.loaded[0].module
        module.policy, module.source = fixture.policy, fixture.bindings[0].source_id
        before = digest(packed(fixture.policy))
        observed = fixture.observe()
        self.rejected(observed)
        self.assertEqual(observed["input_digests"]["policy"], before)
        self.assertNotEqual(observed["input_digests"]["policy"], observed["input_digests_after"]["policy"])

    def test_class_setup_failure_still_records_lifo_class_cleanup(self):
        fixture = self.fixture(sample(after=" @classmethod\n def setUpClass(cls):\n  cls.addClassCleanup(cls.boom, 'first')\n  cls.addClassCleanup(cls.boom, 'second')\n  raise RuntimeError('setup')\n @staticmethod\n def boom(message): raise RuntimeError(message)\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)
        self.assertEqual(observed["counts"]["errors"], 3)
        harness = [event for event in observed["events"] if event["kind"] == "harness"]
        self.assertEqual([event["detail"]["message"] for event in harness], ["setup", "second", "first"])

    def test_forged_holder_callback_is_not_given_a_runner_owner(self):
        source = sample("  try: raise RuntimeError('not suite')\n  except RuntimeError:\n   self._outcome.result.addError(unittest.suite._ErrorHolder('fake'), sys.exc_info())\n", before="import sys\n")
        observed = self.fixture(source).observe()
        self.rejected(observed)
        self.assertEqual(observed["counts"]["errors"], 1)
        self.assertFalse(any(event["kind"] == "harness" for event in observed["events"]))

    def test_ordered_dict_payload_and_none_snapshot(self):
        observed = self.fixture(sample("  with self.subTest(value={'b': (None, True), 'a': [1]}): pass\n")).observe()
        self.complete(observed)
        params = next(event["params"] for event in observed["events"] if event["kind"] == "subtest")
        items = params["value"]["items"]
        self.assertEqual([item["key"]["value"] for item in items], ["b", "a"])
        self.assertEqual(items[0]["value"]["type"], "tuple")
        self.assertEqual(items[0]["value"]["items"][0]["type"], "none")

    def test_unrelated_contextmanager_is_not_a_subtest_helper(self):
        source = sample("  with other(): pass\n  with self.subTest(value=1): pass\n",
            before="import contextlib\n@contextlib.contextmanager\ndef other(): yield\n")
        observed = self.fixture(source).observe()
        self.complete(observed)
        self.assertEqual(observed["usage"]["helpers"], 1)

    def test_exact_event_limit_allows_finish_only_with_space_for_end(self):
        exact = self.fixture().observe(limits=dict(DEFAULT_LIMITS, events=4))
        self.complete(exact)
        over = self.fixture().observe(limits=dict(DEFAULT_LIMITS, events=3))
        self.rejected(over)
        self.assertEqual(len(over["events"]), 3)

    def test_actual_duration_avoids_test_display_hook(self):
        fixture = self.fixture(sample(after=" def __str__(self): raise AssertionError('display hook')\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(len(observed["durations"]), 1)

    def test_source_manifest_addition_is_not_missed_by_postflight(self):
        fixture = self.fixture(sample("  new_source.write_text('import unittest\\n')\n"))
        fixture.loaded[0].module.new_source = fixture.root / "scripts/testing/new_source.py"
        observed = fixture.observe()
        self.rejected(observed)
        self.assertIn("scripts/testing/new_source.py", observed["source_after"])
        self.assertNotIn("scripts/testing/new_source.py", observed["source_before"])

    def test_dynamic_setup_descriptor_and_case_iterator_refused(self):
        descriptor = self.fixture(sample(after=" @property\n def setUp(self): raise AssertionError('descriptor must not run')\n")).observe()
        self.rejected(descriptor)
        self.assertEqual(descriptor["counts"]["testsRun"], 0)
        iterator = self.fixture(sample(after=" def __iter__(self): raise AssertionError('iterator must not run')\n")).observe()
        self.rejected(iterator)
        self.assertEqual(iterator["counts"]["testsRun"], 0)

    def test_byte_and_node_budget_exact_then_one_under(self):
        fixture = self.fixture()
        baseline = fixture.observe()
        for key, usage in (("raw_bytes", "bytes"), ("json_nodes", "nodes")):
            size = baseline["usage"][usage]
            self.complete(fixture.observe(limits=dict(DEFAULT_LIMITS, **{key: size})))
            self.rejected(fixture.observe(limits=dict(DEFAULT_LIMITS, **{key: size - 1})))

    def test_params_key_count_and_typed_items_exact_then_one_over(self):
        exact = self.fixture(sample("  with self.subTest(a=[1, 2], b=2): pass\n")).observe(limits=dict(DEFAULT_LIMITS, params=2, typed_items=2))
        self.complete(exact)
        over = self.fixture(sample("  with self.subTest(a=1, b=2, c=3): pass\n")).observe(limits=dict(DEFAULT_LIMITS, params=2))
        self.rejected(over)

    def test_plan_bool_integer_equality_is_not_canonical_equality(self):
        fixture = self.fixture()
        plan = copy.deepcopy(fixture.plan)
        plan["cross_os_complete"] = 0
        observed = fixture.observe(plan=plan)
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_json_integer_limit_is_applied_to_real_event_sequence(self):
        observed = self.fixture(sample("  for value in range(12):\n   with self.subTest(value=value): pass\n")).observe(limits=dict(DEFAULT_LIMITS, json_int_digits=1))
        self.rejected(observed)
        self.assertEqual(len(observed["events"]), 10)

    def test_actual_foreign_policy_source_cannot_enter_current_unit(self):
        fixture = self.fixture(sources={"test_alpha": sample(), "test_beta": sample()})
        foreign = fixture.bindings[1].source_id
        system = "windows" if host_os() != "windows" else "linux"
        fixture.policy["sources"][foreign].update(required_os=[system], positive_os=[system])
        fixture.plan = plan_native(fixture.inventory, fixture.policy, host_os())
        observed = fixture.observe()
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)

    def test_equal_but_not_identical_owner_handler_code_is_rejected(self):
        from runner_platform.native_reporter_test_support import cloned_teardown
        fixture = self.fixture(sample("  cloned_teardown(self._outcome.result)\n",
            after=" @classmethod\n def tearDownClass(cls): raise RuntimeError('teardown')\n"))
        fixture.loaded[0].module.cloned_teardown = cloned_teardown
        original = unittest.TestSuite._tearDownPreviousClass.__code__
        clone = original.replace()
        self.assertEqual(clone, original)
        self.assertIsNot(clone, original)
        observed = fixture.observe()
        self.rejected(observed)
        self.assertEqual(observed["counts"]["errors"], 2)
