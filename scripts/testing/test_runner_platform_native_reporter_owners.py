import sys
import unittest
from native_reporter_test_fixture import sample
from native_reporter_assertions import ReporterFixture


class NativeReporterTests(ReporterFixture, unittest.TestCase):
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
