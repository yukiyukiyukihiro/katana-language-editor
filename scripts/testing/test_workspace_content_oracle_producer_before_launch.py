"""UNIT launch-boundary probes with owned Python markers, not Rust oracle success."""

import json
import sys
import time
import unittest
from pathlib import Path
from types import SimpleNamespace

from workspace_content_oracle_process import run_leaf
from workspace_content_oracle_run import _execute_case, _identity
from workspace_content_oracle_wire import SCHEMA
from test_workspace_content_oracle_producer_support import frame_fixture


class CheckpointUnits(unittest.TestCase):
    def payload(self, marker):
        response = dict(schema=SCHEMA, role="reference", status="ok", hits=[], unreadable=[])
        return ("from pathlib import Path\n"
                f"with Path({str(marker)!r}).open('ab') as output: output.write(b'x')\n"
                f"print({json.dumps(response)!r})\n").encode()

    def execute(self, request, callback):
        executable = Path(sys.executable).resolve(strict=True)
        paths = dict(reference=executable, consumer=executable)
        return _execute_case(paths, {key: _identity(path) for key, path in paths.items()},
                             request, SimpleNamespace(limit=0), (), time.monotonic() + 5,
                             before_launch=callback)

    def test_reference_refusal_never_launches_the_real_marker_child(self):
        frame, _ = frame_fixture(self)
        marker = frame / "marker.txt"
        request = self.payload(marker)
        result = run_leaf([sys.executable], request, time.monotonic() + 5)
        self.assertEqual(result.returncode, 0)
        self.assertEqual(marker.read_bytes(), b"x")
        marker.unlink()
        def refuse():
            raise RuntimeError("owner lost before reference")
        with self.assertRaisesRegex(RuntimeError, "before reference"):
            self.execute(request, refuse)
        self.assertFalse(marker.exists())

    def test_consumer_refusal_checks_again_after_reference_child(self):
        frame, _ = frame_fixture(self)
        marker = frame / "marker.txt"
        calls = []
        def check():
            calls.append(len(calls) + 1)
            if len(calls) == 2:
                raise RuntimeError("owner lost before consumer")
        with self.assertRaisesRegex(RuntimeError, "before consumer"):
            self.execute(self.payload(marker), check)
        self.assertEqual(calls, [1, 2])
        self.assertEqual(marker.read_bytes(), b"x")


if __name__ == "__main__":
    unittest.main()
