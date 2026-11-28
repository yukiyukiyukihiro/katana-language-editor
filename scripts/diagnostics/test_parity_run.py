from contextlib import redirect_stderr
from io import StringIO
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import parity_run
from parity_run_state import digest, exclusive, source_identity, write_json


UNIT = "unittests src/main.rs"
INTEGRATION = "tests/egui_reference_delete.rs"
KNOWN = "module::known"
OBSERVED = "module::observed"
PARTIAL = "module::partial"


def exact_log(name=KNOWN, filtered=2):
    return (
        f"running 1 test\ntest {name} ... ok\n\n"
        f"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; "
        f"{filtered} filtered out; finished in 0.01s\n"
    ).encode()


def interrupted_log(binary):
    return (
        f"     Running {UNIT} ({binary})\n\nrunning 2 tests\n"
        f"test {OBSERVED} ... FAILED\ntest {PARTIAL} ... FAILED"
    ).encode()


class ParityRunTests(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.scratch = Path(directory.name).resolve()
        self.root = self.scratch / "checkout"
        self.root.mkdir()
        self.state = self.scratch / "state"
        self.state.mkdir()

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)

    def create_checkout(self):
        source = self.root / "main.rs"
        lock = self.root / "Cargo.lock"
        source.write_text("fn main() {}\n", encoding="utf-8")
        lock.write_text("version = 4\n", encoding="utf-8")
        self.git("init", "--quiet")
        self.git("add", "main.rs", "Cargo.lock")
        self.git("-c", "user.name=Parity Unit", "-c", "user.email=parity@example.invalid",
                 "-c", "commit.gpgsign=false", "-c", "core.hooksPath=" + str(self.scratch / "no-hooks"),
                 "commit", "--quiet", "-m", "fixture")
        return source, lock

    def previous(self, known, phase="failed"):
        run = "a" * 32
        directory = self.state / run
        directory.mkdir()
        write_json(self.state / "latest.json", dict(run=run, phase=phase, known_failures=known))
        return directory

    def binaries(self):
        target = self.scratch / "private-target"
        target.mkdir()
        paths = {UNIT: target / "parity-harness", INTEGRATION: target / "reference-harness"}
        for harness, binary in paths.items():
            binary.write_bytes(harness.encode())
        return target, paths

    def test_valid_exact_checks_single_id_filtered_population_and_exit(self):
        raw = exact_log()
        self.assertTrue(parity_run.valid_exact(raw, KNOWN, 3, 0))
        for label, log, name, population, status in (
            ("wrong ID", raw, OBSERVED, 3, 0),
            ("wrong filtered count", raw, KNOWN, 4, 0),
            ("nonzero exit", raw, KNOWN, 3, 101),
            ("no executed row", raw.replace(f"test {KNOWN} ... ok\n".encode(), b""), KNOWN, 3, 0),
            ("second executed row", raw.replace(b"\n\ntest result:", b"\ntest extra ... ok\n\ntest result:"),
             KNOWN, 3, 0),
            ("duplicate summary", raw + raw.splitlines()[-1] + b"\n", KNOWN, 3, 0),
            ("wrong run count", raw.replace(b"running 1 test", b"running 2 tests"), KNOWN, 3, 0),
        ):
            with self.subTest(label=label):
                self.assertFalse(parity_run.valid_exact(log, name, population, status))

    def test_source_and_lock_changes_independently_change_identity(self):
        source, lock = self.create_checkout()
        original = source_identity(self.root)
        for path, changed in ((source, b"fn main() { let _ = 1; }\n"), (lock, b"version = 3\n")):
            with self.subTest(path=path.name):
                old = path.read_bytes()
                path.write_bytes(changed)
                actual = source_identity(self.root)
                self.assertEqual(actual["head"], original["head"])
                self.assertEqual(actual["files"], dict(original["files"], **{path.name: digest(path)}))
                self.assertNotEqual(actual, original)
                path.write_bytes(old)
                self.assertEqual(source_identity(self.root), original)

    @unittest.skipUnless(os.name == "posix", "flock contention requires POSIX fcntl")
    def test_exclusive_rejects_second_open_and_keeps_the_lock_inode(self):
        path = self.state / "run.lock"
        with exclusive(self.state) as first:
            inode = os.fstat(first).st_ino
            with self.assertRaisesRegex(ValueError, "already owns"), exclusive(self.state):
                self.fail("second independent open acquired the same lock")
            self.assertEqual(path.stat().st_ino, inode)
        with exclusive(self.state) as next_lease:
            self.assertEqual(os.fstat(next_lease).st_ino, inode)

    def test_leftover_log_prefix_adds_observed_failure_without_clearing_known_ids(self):
        prior = self.previous({UNIT: [KNOWN, KNOWN], INTEGRATION: ["delete"]}, phase="full")
        (prior / "full.log").write_bytes(interrupted_log(self.scratch / "parity-harness"))
        self.assertEqual(parity_run.load_previous(self.state),
                         {UNIT: [KNOWN, OBSERVED, PARTIAL], INTEGRATION: ["delete"]})

    def test_unknown_interruption_does_not_admit_a_new_run(self):
        prior = self.previous({}, phase="full")
        with self.assertRaisesRegex(ValueError, "has no raw log"):
            parity_run.Run(self.root, self.state, -1)
        (prior / "full.log").write_bytes(f"     Running {UNIT} (binary)\n\nrunning 1 test\n".encode())
        with self.assertRaisesRegex(ValueError, "no identifiable exact case"):
            parity_run.Run(self.root, self.state, -1)

    def test_failure_details_are_not_an_interrupted_test(self):
        prior = self.previous({}, phase="incomplete")
        raw = (f"     Running {UNIT} (binary)\n\nrunning 1 test\n"
               f"test {KNOWN} ... FAILED\n\nfailures:\n\n"
               f"---- {KNOWN} stdout ----\ntest {PARTIAL} ... ").encode()
        (prior / "full.log").write_bytes(raw)
        with self.assertRaisesRegex(ValueError, "no identifiable exact case"):
            parity_run.Run(self.root, self.state, -1)

    def test_registered_legacy_run_blocks_until_receipt_is_collected(self):
        output = self.scratch / "legacy"
        output.mkdir()
        write_json(self.state / "legacy.json", {"output": str(output)})
        with self.assertRaisesRegex(ValueError, "not yet collected"):
            parity_run.Run(self.root, self.state, -1)
        with self.assertRaisesRegex(ValueError, "not yet collected"):
            parity_run.status_message(self.state)

    def test_status_verifies_collected_legacy_receipts_and_reports_exact_failures(self):
        output = self.scratch / "legacy"
        output.mkdir()
        listing = output / "listing.log"
        listing.write_text(f"     Running {UNIT} (binary)\n{KNOWN}: test\n\n1 test, 0 benchmarks\n"
                           f"     Running {INTEGRATION} (binary)\ndelete: test\n\n1 test, 0 benchmarks\n",
                           encoding="utf-8")
        write_json(self.state / "legacy.json", dict(output=str(output), listing=str(listing),
                                                   listing_sha256=digest(listing)))
        for name in ("before", "after"):
            (output / f"source-{name}.json").write_bytes(b"same source")
        (output / "exits.tsv").write_bytes(b"full_pc\t101\nsource_unchanged\t0\nbatch_exit\t1\n")
        failure = (f"     Running {UNIT} (binary)\n\nrunning 1 test\ntest {KNOWN} ... FAILED\n\n"
                   f"failures:\n\n    {KNOWN}\n\n"
                   "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; "
                   "0 filtered out; finished in 0.01s\n\n").encode()
        (output / "full_pc.log").write_bytes(
            failure + f"     Running {INTEGRATION} (binary)\n\n".encode() + exact_log("delete", filtered=0)
            + b"\nerror: 1 target failed:\n    `-p katana-parity-check --bin katana-parity-check`\n"
        )
        result = json.loads(parity_run.status_message(self.state))
        self.assertEqual(result["phase"], "legacy-collected")
        self.assertEqual(result["known_failures"], {UNIT: [KNOWN]})
        self.assertFalse((self.state / "latest.json").exists())
        (output / "source-after.json").write_bytes(b"different source")
        with self.assertRaisesRegex(ValueError, "no complete, source-bound receipt"):
            parity_run.status_message(self.state)

    def test_incomplete_full_keeps_observed_and_prior_failures_for_next_run(self):
        self.previous({UNIT: [KNOWN], INTEGRATION: ["delete"]})
        _, paths = self.binaries()
        run = parity_run.Run(self.root, self.state, -1)
        listed = {UNIT: {OBSERVED, PARTIAL}, INTEGRATION: {"delete"}}
        raw = (f"     Running {INTEGRATION} ({paths[INTEGRATION]})\n".encode()
               + exact_log("delete", filtered=0) + b"\n" + interrupted_log(paths[UNIT]))

        def capture(_root, _lease, command, output, _timings):
            self.assertEqual(command, parity_run.CARGO + ["--", "--test-threads=1"])
            output.write_bytes(raw)
            return 130

        with patch.object(parity_run, "capture_timed", side_effect=capture), redirect_stderr(StringIO()):
            self.assertIs(run.full(paths, listed, parity_run.identities(paths), {}), False)
        expected = {UNIT: [KNOWN, OBSERVED], INTEGRATION: ["delete"]}
        latest = json.loads((self.state / "latest.json").read_text(encoding="utf-8"))
        self.assertEqual(latest["phase"], "incomplete")
        self.assertEqual(latest["reason"], "unterminated log line")
        self.assertEqual(latest["full_exit_code"], 130)
        self.assertEqual(latest["known_failures"], expected)
        self.assertEqual(parity_run.load_previous(self.state),
                         {UNIT: [KNOWN, OBSERVED, PARTIAL], INTEGRATION: ["delete"]})

    def test_unknown_observed_id_blocks_full_before_other_id_replays(self):
        self.create_checkout()
        target, paths = self.binaries()
        prior = self.previous({UNIT: [KNOWN]})
        (prior / "full.log").write_bytes(interrupted_log(paths[UNIT]))
        run = parity_run.Run(self.root, self.state, -1)
        self.assertEqual(run.known, {UNIT: [KNOWN, OBSERVED]})
        commands = []

        def capture(_root, _lease, command, output):
            commands.append(command)
            if command == parity_run.CARGO + ["--no-run", "--message-format=json"]:
                output.write_text(cargo_artifacts(paths), encoding="utf-8")
            elif command == [str(paths[UNIT]), "--list"]:
                output.write_bytes(f"{KNOWN}: test\nother: test\n\n2 tests, 0 benchmarks\n".encode())
            elif command == [str(paths[INTEGRATION]), "--list"]:
                output.write_bytes(b"delete: test\n\n1 test, 0 benchmarks\n")
            else:
                self.fail(f"unexpected command: {command!r}")
            return 0

        with patch.object(parity_run, "capture", side_effect=capture), patch.object(run, "full") as full:
            with self.assertRaisesRegex(ValueError, f"known failed test disappeared:.*{OBSERVED}"):
                run.execute(target)
            full.assert_not_called()
        self.assertEqual(len(commands), 3)
        self.assertFalse((run.output / "replays.json").exists())


def cargo_artifacts(paths):
    return "".join(
        json.dumps(dict(reason="compiler-artifact", executable=str(paths[harness]),
                        target=dict(kind=[kind], name=name), profile=dict(test=True))) + "\n"
        for (kind, name), harness in parity_run.HARNESSES.items()
    )
