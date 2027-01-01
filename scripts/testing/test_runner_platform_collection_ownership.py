"""Typed helper-unit retention fixtures, not real OS unreap-failure evidence."""

import inspect
import json
import sys
import unittest

from workspace_content_oracle_process import LeafCleanupError
from runner_platform.collection_contract import exclusive_json
from runner_platform.collection_test_support import CollectionFixture
from runner_platform.collection_readiness import CollectionReadiness
from runner_platform.collection_readiness_observation import ProcessObservation
from runner_platform.collection_profile_arm import CollectionProfileArm


def raise_fixture(error):
    raise error


class CollectionOwnershipHelperTests(CollectionFixture, unittest.TestCase):
    def test_parent_record_preserves_direct_import_and_runtime_annotations_helper_unit(self):
        from typing import Literal, get_type_hints
        from runner_platform import collection_contract, native
        from runner_platform.collection_contract import CollectionRecord as compatible
        from runner_platform.collection_record import CollectionRecord
        expected = dict(schema_version=int, kind=Literal["collection"],
                        collection_only=Literal[True], cross_os_complete=Literal[False],
                        host_os=str, python=str, inventory_digest=str, policy_digest=str,
                        plan_digest=str, source_before=str, source_after=str,
                        candidates=list[dict[str, object]], collected_source_ids=list[str],
                        foreign_assignments=list[list[str]], children=list[dict[str, object]])
        self.assertIs(compatible, CollectionRecord)
        self.assertIs(native.CollectionRecord, CollectionRecord)
        self.assertIs(get_type_hints(native.collect_native)["return"], CollectionRecord)
        self.assertEqual(get_type_hints(CollectionRecord), expected)
        self.assertEqual(CollectionRecord.__required_keys__, set(expected))
        self.assertEqual(CollectionRecord.__optional_keys__, set())
        with self.assertRaisesRegex(AttributeError, "unknown_collection_attribute"):
            getattr(collection_contract, "unknown_collection_attribute")

    def test_profile_arm_acquisition_cancellation_reclaims_only_owned_id_helper_unit(self):
        arm = CollectionProfileArm(lambda frame, event, value: None)
        monitoring = getattr(sys, "monitoring", None)
        if monitoring is None:
            self.assertFalse(arm.start())
            self.assertIsNone(arm.tool_id)
            return
        tool = next((tool for tool in (3, 4) if monitoring.get_tool(tool) is None), None)
        self.assertIsNotNone(tool, "ownership cancellation evidence requires an available arm ID")
        baseline = tuple(monitoring.get_tool(index) for index in range(6))
        source, start = inspect.getsourcelines(CollectionProfileArm.start)
        boundary = start + next(index for index, line in enumerate(source)
                                if line.strip() == "self.tool_id = tool_id")
        cancellation, errors = KeyboardInterrupt("owned ID acquired before cancellation"), []
        previous = sys.gettrace()

        def cancel(frame, event, value):
            if (event == "line" and frame.f_code is CollectionProfileArm.start.__code__
                    and frame.f_lineno == boundary):
                raise cancellation
            return cancel

        sys.settrace(cancel)
        try:
            with self.assertRaises(KeyboardInterrupt) as caught:
                arm.start()
            self.assertIs(caught.exception, cancellation)
            self.assertEqual(arm.tool_id, tool)
        finally:
            sys.settrace(previous)
            arm.close(errors)
        self.assertEqual(errors, [])
        self.assertEqual(tuple(monitoring.get_tool(index) for index in range(6)), baseline)
        monitoring.use_tool_id(tool, "kle-collection-reclaim-regression")
        try:
            self.assertEqual(monitoring.get_local_events(tool, arm.code), 0)
            self.assertIsNone(monitoring.register_callback(tool, monitoring.events.CALL, None))
        finally:
            monitoring.free_tool_id(tool)

    def test_restore_entry_callback_failure_preserves_primary_and_closes_listener_helper_unit(self):
        primary = RuntimeError("original helper failure")
        primary.add_note("original helper note")
        secondary = RuntimeError("restore entry callback failure")
        listener = CollectionReadiness()
        self.addCleanup(listener.close)
        observation = ProcessObservation(self, listener)
        previous = sys.getprofile()

        def callback(frame, event, value):
            if event == "call" and frame.f_code is ProcessObservation.restore_profile.__code__:
                raise secondary

        sys.setprofile(callback)
        try:
            observation.execute(lambda: raise_fixture(primary))
            self.assertIs(observation.primary, primary)
            self.assertEqual(primary.__notes__, ["original helper note"])
            self.assertEqual(observation.errors, [secondary])
            self.assertIs(sys.getprofile(), callback)
            self.assertEqual(listener.record()["sockets_closed"], [True])
            self.assertEqual(observation.processes, [])
        finally:
            sys.setprofile(previous)
        observation.capture()
        [archive] = (self.root / "tmp/acceptance").glob("ownership-*.json")
        record = json.loads(archive.read_bytes())
        self.assertIs(record["import_marker_present"], False)
        self.assertIsNone(record["readiness"]["connected_at"])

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
