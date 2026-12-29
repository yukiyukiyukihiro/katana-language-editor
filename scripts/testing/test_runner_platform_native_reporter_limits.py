import sys
import unittest
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from native_reporter_test_fixture import sample
from native_reporter_assertions import ReporterFixture


class NativeReporterTests(ReporterFixture, unittest.TestCase):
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


    def test_json_integer_limit_is_applied_to_real_event_sequence(self):
        observed = self.fixture(sample("  for value in range(12):\n   with self.subTest(value=value): pass\n")).observe(limits=dict(DEFAULT_LIMITS, json_int_digits=1))
        self.rejected(observed)
        self.assertEqual(len(observed["events"]), 10)
