import unittest
from runner_platform.common import digest, packed
from runner_platform.event_lifecycle import lifecycle_violations
from runner_platform.event_obligations import obligation_violations
from native_reporter_test_fixture import sample, plain
from native_reporter_assertions import ReporterFixture


class NativeReporterTests(ReporterFixture, unittest.TestCase):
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
