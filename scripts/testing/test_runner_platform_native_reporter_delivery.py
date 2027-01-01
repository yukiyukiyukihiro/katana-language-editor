import sys
import unittest
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from native_reporter_test_fixture import sample
from native_reporter_assertions import ReporterFixture


class NativeReporterTests(ReporterFixture, unittest.TestCase):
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
