"""Real Bash trap/lock/launcher boundaries; existing six legacy tests stay intact."""
import json
import signal
import subprocess
import sys
import unittest
from pathlib import Path
from test_owned_process import until
from owned_shell_fixture import OwnedShellFixture, SUPPORT


class OwnedShellTests(OwnedShellFixture, unittest.TestCase):
    def test_parent_pid_only_int_and_term_during_registered_wait(self):
        for number, code in (("INT", 130), ("TERM", 143)):
            with self.subTest(signal=number):
                self.new_root()
                process = self.launch("""
acquire_runner_lock
run_owned_phase materialize "$3" -B "$4" graph command "$2" stubborn
""")
                until(lambda: (self.root / "command.json").exists() or process.poll() is not None)
                if sys.platform == "darwin":
                    self.rejected(process, lock=True, phase="materialize")
                    continue
                self.send(number, process)
                record_lines = self.collected(process, code)
                self.assertIn('"cleanup_complete": true', record_lines)
                self.assertIn('"direct_child_waited": true', record_lines)

    def test_signal_pending_before_launch_registration_and_repeated_signal(self):
        process = self.launch("""
acquire_runner_lock
critical_section=1
kill -INT "$$"
kill -TERM "$$"
run_owned_phase validate "$3" -c 'raise SystemExit("must not start")'
""")
        if sys.platform == "darwin":
            self.rejected(process, lock=True, pending=130)
            return
        records = self.collected(process, 130)
        self.assertIn('"command_pid": null', records)

    def test_pending_signal_at_lock_acquisition_boundary(self):
        for number, code in (("INT", 130), ("TERM", 143)):
            with self.subTest(signal=number):
                self.new_root()
                process = self.launch("""
critical_section=1
lock_state=acquiring
kill -"$5" "$$"
acquire_runner_lock
""", number)
                self.collected(process, code)

    def test_signal_after_lock_ownership_before_next_phase(self):
        process = self.launch("""
acquire_runner_lock
kill -TERM "$$"
""")
        self.collected(process, 143)

    def test_conflicting_lock_plus_pending_signal_preserves_foreign_owner(self):
        lock = self.root / "runner.lock"
        lock.mkdir()
        marker = lock / "foreign-owner"
        marker.touch()
        process = self.launch("""
critical_section=1
kill -TERM "$$"
acquire_runner_lock
""")
        self.collected(process, 143, foreign=True)
        self.assertTrue(marker.exists())

    def test_validation_failure_precedes_seed_cache_and_lock(self):
        # manifest 読取失敗の 1 と argparse の 2 を、実コマンドと launcher の両方で守る。
        for source_argument, code, diagnostic in (
            (True, 1, "reference_seed: cannot read manifest:"),
            (False, 2, "the following arguments are required: --source"),
        ):
            with self.subTest(source_argument=source_argument):
                self.new_root()
                command = [sys.executable, "-B", str(SUPPORT.parent / "reference_seed.py"),
                           "validate", "--manifest", str(self.root / "missing-manifest")]
                if source_argument:
                    command.extend(["--source", str(self.root / "missing-source")])
                direct = subprocess.run(command, capture_output=True, text=True, timeout=20)
                self.assertEqual(direct.returncode, code, direct.stdout + direct.stderr)
                self.assertEqual(direct.stdout, "")
                self.assertIn(diagnostic, direct.stderr)
                process = self.launch("""
run_owned_phase validate "${@:5}"
mkdir "$2/seed" "$2/cache"
acquire_runner_lock
""", *command)
                if sys.platform == "darwin":
                    self.rejected(process)
                    self.assertFalse((self.root / "seed").exists())
                    self.assertFalse((self.root / "cache").exists())
                    continue
                records = self.collected(process, code)
                self.assertIn(direct.stderr, records)
                prefix = "isolated-linux owned phase: "
                phases = [json.loads(line[len(prefix):]) for line in records.splitlines()
                          if line.startswith(prefix)]
                self.assertEqual(len(phases), 1, records)
                record = phases[0]
                self.assertEqual(record["phase"], "validate")
                self.assertEqual(record["returncode"], direct.returncode)
                self.assertEqual(record["registration"], "complete")
                self.assertIs(record["cleanup_complete"], True)
                self.assertIs(record["direct_child_waited"], True)
                self.assertEqual(record["pending_signal"], 0)
                self.assertEqual(record["errors"], [])
                self.assertFalse((self.root / "seed").exists())
                self.assertFalse((self.root / "cache").exists())

    def test_uncertain_phase_retains_lock_and_ipc(self):
        process = self.launch("""
acquire_runner_lock
phase_id=1
owned_ipc prepare "$phase_id"
ownership_uncertain=1
exit 7
""")
        stdout, stderr = process.communicate(timeout=20)
        self.assertEqual(process.returncode, 7, stdout + stderr)
        self.assertTrue((self.root / "runner.lock").exists())
        self.assertTrue(Path((self.root / "ipc.path").read_text()).exists())
        self.assertIn("ownership diagnostics retained", stderr)


if __name__ == "__main__":
    unittest.main()
