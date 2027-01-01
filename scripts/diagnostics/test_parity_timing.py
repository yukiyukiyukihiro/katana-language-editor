from io import StringIO
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest

from parity_timing import _MAX_LINE, _Observer, capture_timed


UNIT = "unittests src/main.rs"
INTEGRATION = "tests/egui_reference_delete.rs"
UNIT_HEADER = b"     Running unittests src/main.rs (/tmp/parity)\n\nrunning 1 test\n"
INTEGRATION_HEADER = b"     Running tests/egui_reference_delete.rs (/tmp/parity)\n\nrunning 1 test\n"
COUNTS = b"0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n"


def record(test_id, result, elapsed, harness=UNIT):
    return {"harness": harness, "test_id": test_id, "result": result, "observed_seconds": elapsed}


class ObserverTests(unittest.TestCase):
    def observe(self, *chunks):
        output = StringIO()
        observer = _Observer(output)
        for offset, chunk in enumerate(chunks):
            observer.feed(chunk, offset * 1_000_000_000)
        return [json.loads(line) for line in output.getvalue().splitlines()]

    def test_fragmented_unicode_prefix_and_crlf(self):
        prefix = "test module::日本語 ... ".encode()
        rows = self.observe(UNIT_HEADER.replace(b"\n", b"\r\n") + prefix[:15],
                            prefix[15:], b"o", b"k\r", b"\n")
        self.assertEqual(rows, [record("module::日本語", "ok", 3.0)])

    def test_coalesced_start_and_result_or_delayed_newline_is_unknown(self):
        for chunks in ((UNIT_HEADER + b"test one ... ok\n",),
                       (UNIT_HEADER + b"test one ... ok", b"\n"),
                       (UNIT_HEADER + b"test one ... o", b"k\n")):
            with self.subTest(chunks=chunks):
                self.assertEqual(self.observe(*chunks), [record("one", "ok", None)])

    def test_incomplete_and_oversized_records_do_not_emit_timings(self):
        self.assertEqual(self.observe(UNIT_HEADER + b"test one ... ", b"ok"), [])
        huge = b"x" * _MAX_LINE
        self.assertEqual(self.observe(UNIT_HEADER + huge, b"test forged ... ok\n"
                                      b"test real - should panic ... ok\n"),
                         [record("real", "ok", None)])

    def test_failure_details_cannot_add_rows_or_switch_harness(self):
        failure = (b"test first ... FAILED\n\nfailures:\n\n---- first stdout ----\n"
                   b"    first\n\ntest result: FAILED. 0 passed; 1 failed; " + COUNTS
                   + INTEGRATION_HEADER + b"test forged ... ok\n\nfailures:\n    first\n\n"
                   b"test result: FAILED. 0 passed; 1 failed; " + COUNTS)
        log = UNIT_HEADER + failure + INTEGRATION_HEADER + b"test actual ... ignored, reason\n"
        self.assertEqual(self.observe(log), [record("first", "FAILED", None),
                                            record("actual", "ignored", None, INTEGRATION)])

    def test_failure_section_disarms_rows_even_when_count_is_incomplete(self):
        log = (UNIT_HEADER.replace(b"running 1 test", b"running 2 tests")
               + b"test first ... FAILED\n\nfailures:\n\ntest forged ... ok\n")
        self.assertEqual(self.observe(log), [record("first", "FAILED", None)])


_CHILD = """
import fcntl
import os
from pathlib import Path
import sys
import time

root, raw, lease, lock, prefix, suffix = sys.argv[1:]
assert Path.cwd() == Path(root)
with open(lock, 'rb') as competing:
    assert os.path.samestat(os.fstat(int(lease)), os.fstat(competing.fileno()))
    try:
        fcntl.flock(competing, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        pass
    else:
        raise AssertionError('parent lease was not held')
prefix = bytes.fromhex(prefix)
os.write(1, prefix)
deadline = time.monotonic() + 10
while Path(raw).read_bytes() != prefix:
    assert time.monotonic() < deadline
    time.sleep(0.005)
os.write(2, bytes.fromhex(suffix))
sys.exit(7)
"""


class CaptureTests(unittest.TestCase):
    @unittest.skipUnless(os.name == "posix", "flock lease capture requires POSIX")
    def test_real_child_preserves_raw_bytes_cwd_exit_and_held_lease(self):
        import fcntl

        prefix = UNIT_HEADER + b"test observed ... "
        suffix = b"FAILED\r\n\nfailures:\n\n---- observed stdout ----\n" + b"\xff\0"
        with TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            raw, timings, lock = (root / name for name in ("raw", "timings", "lock"))
            with lock.open("xb") as lease:
                fcntl.flock(lease, fcntl.LOCK_EX)
                fd = lease.fileno()
                self.assertFalse(os.get_inheritable(fd))
                command = [sys.executable, "-B", "-c", _CHILD, str(root), str(raw), str(fd),
                           str(lock), prefix.hex(), suffix.hex()]
                self.assertEqual(capture_timed(root, fd, command, raw, timings), 7)
                self.assertFalse(os.get_inheritable(fd))
                with lock.open("rb") as competing, self.assertRaises(BlockingIOError):
                    fcntl.flock(competing, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.assertEqual(raw.read_bytes(), prefix + suffix)
            [row] = [json.loads(line) for line in timings.read_text().splitlines()]
            self.assertGreater(row["observed_seconds"], 0)
            self.assertEqual(row, record("observed", "FAILED", row["observed_seconds"]))
