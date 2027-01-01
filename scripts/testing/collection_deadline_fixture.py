from contextlib import ExitStack
import os
import signal
import subprocess
import sys
import threading
import unittest

from workspace_content_oracle_process import LeafProcessError, run_leaf
from runner_platform.collection_contract import exclusive_json
from runner_platform.collection_prepared import _revalidate
from runner_platform.collection_readiness_observation import ProcessObservation
from runner_platform.collection_test_support import DeadlineCollectionFixture, SAMPLE
from runner_platform.collection_readiness import CollectionReadiness
from runner_platform.native import _launch_prepared


def profile_probe():
    return len(())


def monitor_local(stack, monitoring, tool, event, callback, codes):
    monitoring.use_tool_id(tool, "kle-collection-regression")
    stack.callback(monitoring.free_tool_id, tool)
    stack.callback(monitoring.register_callback, tool, event, None)
    monitoring.register_callback(tool, event, callback)
    for code in codes:
        stack.callback(monitoring.set_local_events, tool, code, 0)
        monitoring.set_local_events(tool, code, event)


class DeadlineObservation:
    def deadline_context(self, faults=False, before=""):
        ready = CollectionReadiness()
        self.addCleanup(ready.close)
        before = ("import sys\n"
                  "Path(__file__).with_name('late-source-link').symlink_to(MARKER.parent / 'unused')\n"
                  "(Path(sys.argv[1].split('=', 1)[1]).parent / 'transport-error.json').mkdir()") if faults else before
        self.write("test_sample.py", SAMPLE + ready.source(before))
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        return path, ready

    def assert_ready_before_deadline(self, ready):
        self.assertEqual(ready.deadline, self.last_launch["deadline"])
        self.assertEqual(ready.deadline - self.last_launch["started"], 0.5)
        self.assertLess(ready.ready_at, ready.deadline)


    def assert_expired_launch_restores_observation(self, monitoring):
        tool = next(tool for tool in (3, 4) if monitoring.get_tool(tool) is None)
        inventory, _ = self.reviewed()
        owner, foreign = (self.prepare_launch(self.context(inventory)[0]) for _ in range(2))
        listener = CollectionReadiness()
        self.addCleanup(listener.close)
        observation = ProcessObservation(self, listener)
        phases, foreign_errors = [], []

        def inspect_profile(code, offset):
            phases.append(sys.getprofile())

        def launch_foreign():
            try:
                _launch_prepared(foreign, 0.0)
            except BaseException as error:
                foreign_errors.append(error)

        def launch():
            thread = threading.Thread(target=launch_foreign)
            thread.start()
            thread.join()
            _launch_prepared(owner, 0.0)

        with ExitStack() as stack:
            monitor_local(stack, monitoring, 0, monitoring.events.PY_START,
                          inspect_profile, (run_leaf.__code__,))
            observation.execute(launch)
        observation.capture()
        self.assertEqual(phases, [None, observation.profile])
        self.assertEqual(len(foreign_errors), 1)
        self.assertIs(type(foreign_errors[0]), TimeoutError)
        self.assertEqual(str(foreign_errors[0]), "leaf deadline expired before launch")
        self.assertIs(type(observation.primary), TimeoutError)
        self.assertEqual(str(observation.primary), "leaf deadline expired before launch")
        self.assertEqual(observation.processes, [])
        self.assertEqual(observation.errors, [])
        self.assertIsNone(sys.getprofile())
        self.assertEqual(listener.record()["sockets_closed"], [True])
        self.assertIsNone(monitoring.get_tool(tool))
        with ExitStack() as stack:
            monitoring.use_tool_id(tool, "kle-collection-reclaim")
            stack.callback(monitoring.free_tool_id, tool)
            stack.callback(monitoring.set_local_events, tool, _launch_prepared.__code__, 0)
            self.assertEqual(monitoring.get_local_events(tool, _launch_prepared.__code__), 0)
            self.assertIsNone(monitoring.register_callback(tool, monitoring.events.CALL, None))

    def assert_previous_profile_receives_all_events_during_real_timeout(self):
        path, ready = self.deadline_context()
        prepared = self.prepare_launch(path)
        previous, events, probe_events = sys.getprofile(), {}, []
        active = False
        probe_globals, probe_code = profile_probe.__globals__, profile_probe.__code__

        def observe_previous(frame, event, value):
            if active:
                events[event] = events.get(event, 0) + 1
                # 全イベントを数え、コード参照の監査はプローブと同じ名前空間だけに限る。
                if frame.f_globals is probe_globals and frame.f_code is probe_code:
                    probe_events.append((event, value))
            if previous is not None:
                previous(frame, event, value)

        def launch():
            nonlocal active
            active = True
            try:
                profile_probe()
                return self.launch_prepared(prepared, seconds=0.5)
            finally:
                active = False

        sys.setprofile(observe_previous)
        try:
            self.observed_process(launch, TimeoutError, ready)
            self.assertIs(sys.getprofile(), observe_previous)
        finally:
            sys.setprofile(previous)
        exclusive_json(path.parent / "previous-profile.json", dict(events=events, restored=True))
        self.assertTrue(all(events.get(event, 0) > 0 for event in ("call", "return", "c_call", "c_return")))
        self.assertEqual(probe_events, [("call", None), ("c_call", len), ("c_return", len), ("return", 0)])
        self.assert_ready_before_deadline(ready)
