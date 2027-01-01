"""Real childless deadline/cancellation/stream failures reuse run_leaf ownership."""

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
from collection_deadline_fixture import DeadlineObservation, monitor_local, profile_probe


class CollectionProcessTests(DeadlineObservation, DeadlineCollectionFixture, unittest.TestCase):
    def test_real_import_deadline_reaps_actual_child_and_closes_all_pipes(self):
        path, ready = self.deadline_context(before=(
            "import sys\nassert 'typing' not in sys.modules\n"
            "assert 'runner_platform.collection_record' not in sys.modules"))
        prepared = self.prepare_launch(path)
        monitoring = getattr(sys, "monitoring", None)
        previous = sys.getprofile()
        tools = None if monitoring is None else tuple(monitoring.get_tool(tool) for tool in (3, 4))
        codes = (_revalidate.__code__, run_leaf.__code__, subprocess.Popen.__init__.__code__)
        phases = []

        def inspect_profile(code, offset):
            phases.append((code, sys.getprofile()))

        with ExitStack() as stack:
            eligible = (monitoring is not None and previous is None
                        and any(monitoring.get_tool(tool) is None for tool in (3, 4)))
            if eligible:
                self.assertIsNone(monitoring.get_tool(0),
                                  "fast-arm structural evidence requires a free observation ID; "
                                  "an occupied debugger ID must not silently skip verification")
                monitor_local(stack, monitoring, 0, monitoring.events.PY_START, inspect_profile, codes)
            process = self.observed_process(
                lambda: self.launch_prepared(prepared, seconds=0.5), TimeoutError, ready)
        self.assertIs(sys.getprofile(), previous)
        if monitoring is not None:
            self.assertEqual(tuple(monitoring.get_tool(tool) for tool in (3, 4)), tools)
        if eligible:
            self.assertEqual(phases, [(codes[0], None), (codes[0], None),
                                      (codes[1], self.last_observation.profile),
                                      (codes[2], self.last_observation.profile)])
            self.assert_expired_launch_restores_observation(monitoring)
        self.assert_ready_before_deadline(ready)
        self.assertTrue((self.root / "tmp/acceptance/import-entered").is_file())
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(process.pid, os.WNOHANG)
        self.assertFalse((self.root / "body-marker").exists())
        self.assertEqual([t.name for t in threading.enumerate() if t.name.startswith("oracle-leaf-")], [])


    def test_real_launch_cancellation_reaps_owned_child_without_group_signals(self):
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        previous, processes = sys.getprofile(), []
        original = signal.signal(signal.SIGINT, signal.default_int_handler)
        def observe(frame, event, value):
            if event == "return" and frame.f_code is subprocess.Popen.__init__.__code__:
                processes.append(frame.f_locals["self"])
                signal.raise_signal(signal.SIGINT)
        sys.setprofile(observe)
        try:
            with self.assertRaises(KeyboardInterrupt):
                self.launch(path)
        finally:
            sys.setprofile(previous)
            signal.signal(signal.SIGINT, original)
        self.assertEqual(len(processes), 1)
        process = processes[0]
        self.assertIsNotNone(process.returncode)
        self.assertEqual(process.wait(timeout=0), process.returncode)
        self.assertTrue(all(getattr(process, name).closed for name in ("stdin", "stdout", "stderr")))
        self.record_wait(process)
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(process.pid, os.WNOHANG)
        self.assertEqual([t.name for t in threading.enumerate() if t.name.startswith("oracle-leaf-")], [])
        self.assertFalse((self.root / "body-marker").exists())

    def test_previous_profile_receives_all_events_during_real_timeout(self):
        self.assert_previous_profile_receives_all_events_during_real_timeout()

    def test_previous_profile_cancellation_preserves_constructor_return_ownership(self):
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        previous, processes, owned_before_callback = sys.getprofile(), [], []
        original = signal.signal(signal.SIGINT, signal.default_int_handler)

        def cancel_previous(frame, event, value):
            if event == "return" and frame.f_code is subprocess.Popen.__init__.__code__:
                processes.append(frame.f_locals["self"])
                owned_before_callback.append(tuple(self.last_observation.processes))
                signal.raise_signal(signal.SIGINT)
            if previous is not None:
                previous(frame, event, value)

        sys.setprofile(cancel_previous)
        try:
            process = self.observed_process(lambda: self.launch(path), KeyboardInterrupt)
            self.assertIs(sys.getprofile(), cancel_previous)
        finally:
            sys.setprofile(previous)
            signal.signal(signal.SIGINT, original)
        self.assertEqual(processes, [process])
        self.assertEqual(owned_before_callback, [(process,)])
        self.assertEqual(self.last_observation.errors, [])
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(process.pid, os.WNOHANG)

    def test_real_stream_overflow_reaps_child_without_execution_receipt(self):
        self.write("test_sample.py", SAMPLE + "\nimport os, threading\nos.write(2, b'x' * 70000)\nthreading.Event().wait()\n")
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        monitoring = getattr(sys, "monitoring", None)
        previous = sys.getprofile()
        code, hits = _launch_prepared.__code__, []

        def inspect_call(code, offset, callee, arg0):
            if callee is _revalidate or callee is run_leaf:
                hits.append((callee, sys.getprofile()))

        with ExitStack() as stack:
            occupied = []
            if monitoring is not None:
                event = monitoring.events.CALL
                for tool in (3, 4):
                    if monitoring.get_tool(tool) is None:
                        monitor_local(stack, monitoring, tool, event, inspect_call, (code,))
                        occupied.append(tool)
            process = self.observed_process(lambda: self.launch(path), LeafProcessError)
            self.assertIs(sys.getprofile(), previous)
            profile = self.last_observation.profile
            self.assertEqual(hits, [(_revalidate, profile)] * (2 * len(occupied))
                             + [(run_leaf, profile)] * len(occupied))
            for tool in occupied:
                self.assertEqual(monitoring.get_tool(tool), "kle-collection-regression")
                self.assertEqual(monitoring.get_local_events(tool, code), event)
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(process.pid, os.WNOHANG)
        self.assertFalse((path.parent / "observation.json").exists())
        self.assertFalse((self.root / "body-marker").exists())

    def test_timeout_type_and_notes_survive_evidence_and_manifest_failures(self):
        from runner_platform.common import packed
        path, ready = self.deadline_context(faults=True)
        prepared = self.prepare_launch(path)
        caught = []
        def invoke():
            try:
                self.launch_prepared(prepared, seconds=0.5)
            except TimeoutError as error:
                caught.append(error)
                raise
        try:
            process = self.observed_process(invoke, TimeoutError, ready)
        finally:
            (self.testing / "late-source-link").unlink(missing_ok=True)
        self.assert_ready_before_deadline(ready)
        self.assertTrue((self.root / "tmp/acceptance/import-entered").is_file())
        self.assertEqual(len(caught), 1)
        self.assertIs(type(caught[0]), TimeoutError)
        self.assertIs(self.last_observation.primary, caught[0])
        notes = caught[0].__notes__
        self.assertEqual(len(notes), 2)
        self.assertTrue(any("transport-error evidence" in note and "FileExistsError" in note for note in notes))
        self.assertTrue(any("source-after evidence" in note and "symlink" in note for note in notes))
        (path.parent / "exception-notes.json").write_bytes(packed(dict(type=type(caught[0]).__name__, notes=notes)))
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(process.pid, os.WNOHANG)
        self.assertFalse((self.root / "body-marker").exists())
        self.assertFalse((path.parent / "source-after.json").exists())
        self.assertEqual([t.name for t in threading.enumerate() if t.name.startswith("oracle-leaf-")], [])
