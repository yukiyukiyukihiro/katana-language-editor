import sys
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform import native_callback_closure_contract as contract
from runner_platform.native_callback_test_support import Fixture, plain


class CallbackFixture:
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


    def before_body(self, observed):
        self.refused(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)
        self.assertFalse(any(event["kind"] in ("start", "outcome", "end") for event in observed["events"]))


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
