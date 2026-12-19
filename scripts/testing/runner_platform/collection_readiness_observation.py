"""Test-only ownership observations, including unexpected primary failures."""

import secrets
import subprocess
import sys
import threading
import time

from workspace_content_oracle_process import LeafCleanupError, run_leaf

from .collection_contract import exclusive_json
from .collection_profile_arm import CollectionProfileArm


def process_record(process, threads):
    errors, repeated = [], None
    try:
        repeated = process.wait(timeout=0)
    except BaseException as error:
        errors.append(repr(error))
    pipes = {name: bool(getattr(process, name, None) is not None
                       and getattr(process, name).closed)
             for name in ("stdin", "stdout", "stderr")}
    workers = {name: thread.is_alive() for name, thread in threads.items()}
    complete = process.returncode is not None and all(pipes.values()) and not any(workers.values())
    return dict(kind="dedicated_unit_wait_observation", pid=process.pid,
                returncode=process.returncode, repeated_wait=repeated,
                pipes_closed=pipes, workers_alive=workers, wait_errors=errors,
                complete=complete and not errors)


class ProcessObservation:
    def __init__(self, fixture, readiness):
        self.fixture, self.readiness = fixture, readiness
        self.processes, self.threads, self.errors, self.records = [], {}, [], []
        self.primary = self.exception_at = self.recovered_at = self.deadline = None
        self.checkpoint_seen = False
        self.previous_profile = None
        self.popen_entered_at = self.popen_returned_at = None

    def profile(self, frame, event, value):
        try:
            if event not in ("call", "return"):
                return
            caller = frame.f_back
            if caller is None or caller.f_code is not run_leaf.__code__:
                return
            if event == "return" and frame.f_code is not subprocess.Popen.__init__.__code__:
                return
            self.observe(frame, event)
        except BaseException as error:
            self.errors.append(error)
        finally:
            if self.previous_profile is not None:
                self.previous_profile(frame, event, value)

    def observe(self, frame, event):
        caller = frame.f_back
        if caller is None or caller.f_code is not run_leaf.__code__:
            return
        if event == "return" and frame.f_code is subprocess.Popen.__init__.__code__:
            self.processes.append(frame.f_locals["self"])
            self.popen_returned_at = time.monotonic()
            return
        if event != "call":
            return
        if frame.f_code is subprocess.Popen.__init__.__code__:
            self.popen_entered_at = time.monotonic()
        self.threads.update(caller.f_locals.get("threads", {}))
        checkpoint = caller.f_locals.get("checkpoint")
        if frame.f_code is getattr(checkpoint, "__code__", None):
            self.checkpoint(caller)

    def checkpoint(self, caller):
        local = caller.f_locals
        if (self.checkpoint_seen or local.get("primary") is not None
                or len(self.processes) != 1 or local.get("process") is not self.processes[0]
                or set(self.threads) != {"stdout", "stderr", "stdin", "wait"}
                or not all(thread.ident is not None for thread in self.threads.values())):
            return
        self.checkpoint_seen = True
        self.deadline = local["absolute_monotonic_deadline"]
        if self.readiness is not None:
            self.readiness.wait(self.processes[0], self.deadline)

    def execute(self, action):
        previous = sys.getprofile()
        self.previous_profile = previous
        profile = self.profile
        arm = CollectionProfileArm(profile) if previous is None else None
        eager = False
        try:
            if previous is not None and not callable(previous):
                raise TypeError("ownership observation requires a callable previous profile")
            if arm is None or not arm.start():
                eager = True
                sys.setprofile(profile)
            self.fixture.protect_workspace(action)
        except BaseException as error:
            self.primary, self.exception_at = error, time.monotonic()
        finally:
            try:
                self.restore_profile(previous, profile, eager)
            except BaseException as error:
                # 関数入口の既存profileが失敗しても、元の例外と後続の解放を守る。
                self.errors.append(error)
                try:
                    sys.setprofile(previous)
                except BaseException as restore_error:
                    self.errors.append(restore_error)
            if arm is not None:
                try:
                    arm.close(self.errors)
                except BaseException as error:
                    self.errors.append(error)
            try:
                if self.readiness is not None:
                    self.readiness.close()
            except BaseException as error:
                self.errors.append(error)

    def restore_profile(self, previous, profile, eager):
        try:
            current = sys.getprofile()
            # 前 callback が例外を送出すると CPython が profile を解除する。
            if current is profile or (eager and previous is not None and current is None):
                sys.setprofile(previous)
        except BaseException as error:
            self.errors.append(error)

    def capture(self):
        self.records = [process_record(process, self.threads) for process in self.processes]
        self.recovered_at = time.monotonic()
        directory = self.fixture.root / "tmp/acceptance"
        directory.mkdir(parents=True, exist_ok=True)
        document = dict(processes=self.records, checkpoint_seen=self.checkpoint_seen,
                        popen_entered_at=self.popen_entered_at, popen_returned_at=self.popen_returned_at,
                        deadline=self.deadline, exception_at=self.exception_at,
                        ownership_observed_at=self.recovered_at,
                        launch=getattr(self.fixture, "last_launch", None) if self.processes else None,
                        primary=None if self.primary is None else repr(self.primary),
                        callback_errors=[repr(error) for error in self.errors],
                        import_marker_present=(directory / "import-entered").is_file() if self.readiness else None,
                        readiness=None if self.readiness is None else self.readiness.record())
        exclusive_json(directory / ("ownership-" + secrets.token_hex(8) + ".json"), document)

    def finish(self, expected):
        try:
            self.capture()
        except BaseException as error:
            self.errors.append(error)
        if isinstance(self.primary, LeafCleanupError) and not self.primary.cleanup_complete:
            raise self.primary
        with self.fixture.assertRaises(expected):
            if self.primary is not None:
                raise self.primary
        self.fixture.assertEqual(
            len(self.processes), 1,
            f"primary={self.primary!r}; callback_errors={self.errors!r}; "
            f"checkpoint={self.checkpoint_seen}; exception_at={self.exception_at}; "
            f"launch={getattr(self.fixture, 'last_launch', None)!r}",
        )
        process = self.processes[0]
        self.fixture.assertIsNotNone(process.returncode)
        self.fixture.assertEqual(process.wait(timeout=0), process.returncode)
        self.fixture.assertTrue(all(getattr(process, name).closed for name in ("stdin", "stdout", "stderr")))
        self.fixture.assertTrue(all(record["complete"] for record in self.records))
        self.fixture.record_wait(process)
        self.fixture.assertEqual(self.errors, [])
        self.check_readiness()
        return process

    def check_readiness(self):
        if self.readiness is None:
            return
        state = self.readiness.record()
        self.fixture.assertTrue(state["attempted"], "readiness checkpoint not observed")
        if self.readiness.error is not None:
            self.fixture.assertIsNone(self.readiness.error, self.readiness_failure(state))
        self.fixture.assertTrue(state["valid"], "readiness frame not accepted")
        self.fixture.assertEqual(state["close_errors"], [])
        self.fixture.assertTrue(all(state["sockets_closed"]))
        self.fixture.assertIs(type(self.primary), TimeoutError)
        self.fixture.assertEqual(str(self.primary), "leaf deadline exceeded (stdin/stdout/stderr/wait)")
        self.fixture.assertEqual([t.name for t in threading.enumerate()
                                 if t.name.startswith("oracle-leaf-")], [])

    def readiness_failure(self, state):
        marker = self.fixture.root / "tmp/acceptance/import-entered"
        return "readiness failed: " + str(dict(
            readiness=state, launch=getattr(self.fixture, "last_launch", None),
            popen_entered_at=self.popen_entered_at, popen_returned_at=self.popen_returned_at,
            import_marker_present=marker.is_file(), ownership_observed_at=self.recovered_at))


def observed_process(fixture, action, expected, readiness):
    observation = ProcessObservation(fixture, readiness)
    fixture.last_observation = observation
    observation.execute(action)
    return observation.finish(expected)
