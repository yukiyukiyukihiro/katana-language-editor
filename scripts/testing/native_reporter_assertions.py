from native_reporter_test_fixture import Fixture, sample


class ReporterFixture:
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
