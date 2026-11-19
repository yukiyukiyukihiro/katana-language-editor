"""Real childless deadline/cancellation/stream failures reuse run_leaf ownership."""

import os
import signal
import subprocess
import sys
import threading
import unittest

from workspace_content_oracle_process import LeafProcessError
from runner_platform.collection_contract import exclusive_json
from runner_platform.collection_test_support import DeadlineCollectionFixture, SAMPLE
from runner_platform.collection_readiness import CollectionReadiness


class CollectionProcessTests(DeadlineCollectionFixture, unittest.TestCase):
    def deadline_context(self, faults=False):
        ready = CollectionReadiness()
        self.addCleanup(ready.close)
        before = ("import sys\n"
                  "Path(__file__).with_name('late-source-link').symlink_to(MARKER.parent / 'unused')\n"
                  "(Path(sys.argv[1].split('=', 1)[1]).parent / 'transport-error.json').mkdir()") if faults else ""
        self.write("test_sample.py", SAMPLE + ready.source(before))
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        return path, ready

    def assert_ready_before_deadline(self, ready):
        self.assertEqual(ready.deadline, self.last_launch["deadline"])
        self.assertEqual(ready.deadline - self.last_launch["started"], 0.5)
        self.assertLess(ready.ready_at, ready.deadline)

    def test_real_import_deadline_reaps_actual_child_and_closes_all_pipes(self):
        path, ready = self.deadline_context()
        prepared = self.prepare_launch(path)
        process = self.observed_process(lambda: self.launch_prepared(prepared, seconds=0.5), TimeoutError, ready)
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
        path, ready = self.deadline_context()
        prepared = self.prepare_launch(path)
        previous, events = sys.getprofile(), {}
        active = False

        def observe_previous(frame, event, value):
            if active:
                events[event] = events.get(event, 0) + 1
            if previous is not None:
                previous(frame, event, value)

        def launch():
            nonlocal active
            active = True
            try:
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
        self.assert_ready_before_deadline(ready)

    def test_previous_profile_cancellation_preserves_constructor_return_ownership(self):
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        previous, processes = sys.getprofile(), []
        original = signal.signal(signal.SIGINT, signal.default_int_handler)

        def cancel_previous(frame, event, value):
            if event == "return" and frame.f_code is subprocess.Popen.__init__.__code__:
                processes.append(frame.f_locals["self"])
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
        self.assertEqual(self.last_observation.errors, [])
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(process.pid, os.WNOHANG)

    def test_real_stream_overflow_reaps_child_without_execution_receipt(self):
        self.write("test_sample.py", SAMPLE + "\nimport os, threading\nos.write(2, b'x' * 70000)\nthreading.Event().wait()\n")
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        process = self.observed_process(lambda: self.launch(path), LeafProcessError)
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
