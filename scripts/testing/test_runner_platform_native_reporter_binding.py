import copy
from dataclasses import replace
from pathlib import Path
import unittest
from runner_platform.inventory import plan_native
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from runner_platform.collection_contract import host_os
from native_reporter_test_fixture import sample
from native_reporter_assertions import ReporterFixture


class NativeReporterTests(ReporterFixture, unittest.TestCase):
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


    def test_dynamic_setup_descriptor_and_case_iterator_refused(self):
        descriptor = self.fixture(sample(after=" @property\n def setUp(self): raise AssertionError('descriptor must not run')\n")).observe()
        self.rejected(descriptor)
        self.assertEqual(descriptor["counts"]["testsRun"], 0)
        iterator = self.fixture(sample(after=" def __iter__(self): raise AssertionError('iterator must not run')\n")).observe()
        self.rejected(iterator)
        self.assertEqual(iterator["counts"]["testsRun"], 0)


    def test_plan_bool_integer_equality_is_not_canonical_equality(self):
        fixture = self.fixture()
        plan = copy.deepcopy(fixture.plan)
        plan["cross_os_complete"] = 0
        observed = fixture.observe(plan=plan)
        self.rejected(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)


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
