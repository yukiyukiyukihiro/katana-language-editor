from contextlib import redirect_stderr
from io import StringIO
import json
import os
from pathlib import Path
import unittest
from unittest.mock import patch

import parity_run
from parity_test_log import parse_full
from parity_run_state import digest, exclusive, source_identity, write_json
from test_parity_run_support import (
    INTEGRATION, KNOWN, OBSERVED, PARTIAL, UNIT, cargo_artifacts, exact_log,
    interrupted_log, ParityRunFixture,
)

class ParityRunTests(ParityRunFixture):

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

    def test_ignored_row_requires_exact_replay_not_success(self):
        prior = self.previous({UNIT: [KNOWN]}, phase="incomplete")
        state = self.state / "latest.json"
        write_json(state, dict(json.loads(state.read_bytes()), full_exit_code=0, reason="missing test results"))
        listed = {UNIT: [PARTIAL], INTEGRATION: ["delete"]}
        write_json(prior / "source.json", {"head": "prior"})
        write_json(prior / "inputs.json", dict(source={"head": "prior"}, binaries=dict.fromkeys(listed, "id"),
                                                tests=listed))
        for index, harness in enumerate(sorted(listed)):
            (prior / f"listing-{index}.log").write_text(f"{listed[harness][0]}: test\n\n1 test, 0 benchmarks\n")
        report = (f"     Running {UNIT} (binary)\n".encode()
                  + exact_log(PARTIAL, 0).replace(b"... ok", b"... ignored, requires capture")
                  .replace(b"1 passed", b"0 passed").replace(b"0 ignored", b"1 ignored")
                  + f"     Running {INTEGRATION} (binary)\n".encode() + exact_log("delete", 0))
        with self.assertRaisesRegex(ValueError, "missing test results"):
            parse_full(report, {key: set(names) for key, names in listed.items()})
        path = prior / "full.log"
        path.write_bytes(report)
        self.assertEqual(parity_run.load_previous(self.state), {UNIT: [KNOWN, PARTIAL]})
        self.assertEqual(json.loads(state.read_bytes())["phase"], "incomplete")
        for bad in (report[:-1], report.replace(b"1 ignored", b"0 ignored"),
                    report.replace(PARTIAL.encode(), b"other"), report + report):
            path.write_bytes(bad)
            with self.assertRaises(ValueError):
                parity_run.load_previous(self.state)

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
