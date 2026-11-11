"""Typed helper-unit retention fixtures, not real OS unreap-failure evidence."""

import unittest

from workspace_content_oracle_process import LeafCleanupError
from runner_platform.collection_contract import exclusive_json
from runner_platform.collection_test_support import CollectionFixture


def raise_fixture(error):
    raise error


class CollectionOwnershipHelperTests(CollectionFixture, unittest.TestCase):
    def typed_failure(self, complete=False):
        return LeafCleanupError(TimeoutError("typed helper fixture"),
                                ["manual helper-unit; no OS process or worker"], None, {}, complete)

    def record_helper(self, error):
        directory = self.root / "tmp/acceptance"
        directory.mkdir(parents=True, exist_ok=True)
        exclusive_json(directory / "retention-helper-unit.json", dict(
            kind="typed_helper_unit_only", real_os_unreap_failure=False,
            cleanup_complete=error.cleanup_complete, owned_process=None,
            root=str(self.root), retained_workspace=str(error.retained_workspace)))

    def assert_retained(self, error):
        self.record_helper(error)
        self.assertIs(self.retained_error, error)
        self.assertEqual(error.retained_workspace, self.root)
        self.assertFalse(error.cleanup_complete)
        self.assertTrue(self.doCleanups())
        self.assertTrue(self.root.is_dir())

    def test_shared_collect_guard_keeps_workspace_after_explicit_cleanups_helper_unit(self):
        error = self.typed_failure()
        try:
            with self.assertRaises(LeafCleanupError) as caught:
                self.protect_workspace(lambda: raise_fixture(error))
            self.assertIs(caught.exception, error)
            self.assert_retained(error)
        finally:
            # 実OS所有物のない型fixtureだけを、保持検証後に明示解放する。
            self.temp.cleanup()

    def test_observed_guard_keeps_incomplete_error_and_workspace_helper_unit(self):
        error = self.typed_failure()
        try:
            with self.assertRaises(LeafCleanupError) as caught:
                self.observed_process(lambda: raise_fixture(error), TimeoutError)
            self.assertIs(caught.exception, error)
            self.assertEqual(self.last_observation.records, [])
            self.assert_retained(error)
        finally:
            # 実OS未回収を注入した証明ではなく、条件付きcleanupのunitである。
            self.temp.cleanup()

    def test_complete_typed_failure_does_not_retain_workspace_helper_unit(self):
        error = self.typed_failure(complete=True)
        with self.assertRaises(LeafCleanupError) as caught:
            self.protect_workspace(lambda: raise_fixture(error))
        self.assertIs(caught.exception, error)
        self.assertIsNone(self.retained_error)
        self.record_helper(error)
        self.assertTrue(self.doCleanups())
        self.assertFalse(self.root.exists())
