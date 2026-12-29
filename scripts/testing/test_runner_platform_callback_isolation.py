from dataclasses import replace
import json
import sys
import unittest
from runner_platform import native_reporter as legacy
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform import native_callback_test_support as support
from runner_platform.native_callback_test_support import plain, legacy_inner_bridge
from callback_assertions import CallbackFixture


class CallbackTests(CallbackFixture, unittest.TestCase):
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
