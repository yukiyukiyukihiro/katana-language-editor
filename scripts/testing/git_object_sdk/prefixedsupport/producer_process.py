"""収集プロセスの起動と終了確認。"""

import json
import os
from pathlib import Path
import signal
import sys
from unittest.mock import patch

from .. import msrv_capture_io as IO


def tree_walk_error_callback_rejects_oserror(self):
    error = PermissionError("synthetic walk denial")
    with patch.object(IO.os, "walk", return_value=iter(())) as walk:
        IO.tree_files(self.root)
        with self.assertRaisesRegex(PermissionError, "synthetic walk denial"):
            walk.call_args.kwargs["onerror"](error)


def spawned_checkpoint_failure_persists_direct_reap_evidence(self):
    code = "import time; time.sleep(30)"
    argv = [sys.executable, "-I", "-S", "-B", "-c", code]
    secret = "do-not-copy-from-error-text"
    def checkpoint(phase):
        if phase == "spawned":
            raise RuntimeError(secret)
    with self.assertRaisesRegex(RuntimeError, secret):
        IO._capture_process(argv, {"PATH": "/usr/bin:/bin"}, self.root, self.root, checkpoint)
    receipt = IO.loads((self.root / "process.json").read_bytes())
    self.assertEqual(receipt["argv"], argv)
    self.assertIsInstance(receipt["pid"], int)
    self.assertEqual(receipt["pgid"], os.getpgrp())
    self.assertEqual(receipt["cwd"], str(self.root))
    self.assertEqual(receipt["exit_code"], -signal.SIGKILL)
    self.assertEqual(receipt["state"], "failed")
    self.assertEqual(receipt["reap_scope"], "direct-child")
    self.assertFalse(receipt["completed"])
    self.assertEqual(receipt["exception_type"], "RuntimeError")
    self.assertNotIn(secret, json.dumps(receipt))
    self.assertIsInstance(receipt["started_ns"], int)
    self.assertIsInstance(receipt["finished_ns"], int)
    self.assertLessEqual(receipt["started_ns"], receipt["finished_ns"])
    for name in ("stdout", "stderr"):
        self.assertEqual(receipt[name]["sha256"], IO.sha(receipt[name]["path"]))


def getpgid_oserror_preserves_failure_provenance_and_reaps_child(self):
    """The child is real; only getpgid failure injection is a portable unit mock."""
    code = "import time; time.sleep(30)"
    argv = [sys.executable, "-I", "-S", "-B", "-c", code]
    injected = OSError("synthetic getpgid observation failure")
    with patch.object(IO.os, "getpgid", side_effect=injected):
        try:
            IO._capture_process(argv, {"PATH": "/usr/bin:/bin"}, self.root, self.root, lambda _: None)
        except OSError as error:
            self.assertIs(error, injected)
        else:
            self.fail("the original getpgid OSError must be re-raised")
    receipt = IO.loads((self.root / "process.json").read_bytes())
    self.assertEqual(receipt["argv"], argv)
    self.assertIs(type(receipt["pid"]), int)
    self.assertIsNone(receipt["pgid"])
    self.assertIs(type(receipt["exit_code"]), int)
    self.assertEqual(receipt["exit_code"], -signal.SIGKILL)
    self.assertFalse(receipt["completed"])
    self.assertEqual(receipt["state"], "failed")
    self.assertEqual(receipt["reap_scope"], "direct-child")
    self.assertEqual(receipt["failure_code"], "spawned-checkpoint-failed")
    self.assertEqual(receipt["exception_type"], "OSError")
    self.assertLessEqual(receipt["started_ns"], receipt["finished_ns"])
    for name in ("stdout", "stderr"):
        raw = Path(receipt[name]["path"])
        self.assertTrue(raw.is_file())
        self.assertEqual(receipt[name]["sha256"], IO.sha(raw))
    with self.assertRaises(ChildProcessError):
        os.waitpid(receipt["pid"], os.WNOHANG)
