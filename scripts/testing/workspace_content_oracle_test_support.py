import os
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

from workspace_content_oracle_process import (
    LeafCleanupError, LeafProcessError, _cleanup, _read, run_leaf,
)


class LeafProcessTestSupport:
    def tearDown(self):
        self.assertEqual([t.name for t in threading.enumerate()
                          if t.name.startswith("oracle-leaf-")], [])

    def call(self, source, request=b"", seconds=5, **limits):
        with tempfile.TemporaryDirectory() as directory:
            record = Path(directory) / "pid"
            prefix = "import os,sys,time;open(sys.argv[1],'w').write(str(os.getpid()));"
            try:
                return run_leaf([sys.executable, "-I", "-S", "-c", prefix + source,
                                 str(record)], request, time.monotonic() + seconds, **limits)
            finally:
                if record.exists() and os.name == "posix":
                    with self.assertRaises(ChildProcessError):
                        os.waitpid(int(record.read_text()), os.WNOHANG)

    def cleanup_child(self):
        child = subprocess.Popen(
            [sys.executable, "-I", "-S", "-c",
             "import os,signal,time;signal.signal(signal.SIGTERM,signal.SIG_IGN);"
             "os.write(1,b'ready\\n');time.sleep(30)"],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            shell=False, bufsize=0)
        self.addCleanup(self.recover, child)
        self.assertEqual(child.stdout.readline(), b"ready\n")
        return child

    def recover(self, child, threads=()):
        if child.poll() is None:
            child.kill()
        child.wait(timeout=5)
        for thread in threads:
            thread.join(5)
            self.assertFalse(thread.is_alive())
        for pipe in (child.stdin, child.stdout, child.stderr):
            pipe.close()
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(child.pid, os.WNOHANG)
