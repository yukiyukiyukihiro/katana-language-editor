import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
from pathlib import Path
from test_owned_process import IPC, until
from owned_process_test_contract import assert_unsupported, require_live


HERE = Path(__file__).resolve().parent
SUPPORT = HERE / "isolated-linux/runner-support.sh"
GRAPH = HERE / "test_owned_process.py"
BASH = shutil.which("bash")
PROLOGUE = """
set -euo pipefail
source "$1"
initialize_runner_state unit "$2/runner.lock"
trap 'cleanup "$?"' EXIT
trap 'handle_interrupt 130' INT
trap 'handle_interrupt 143' TERM
initialize_owned_ipc
printf '%s' "$$" > "$2/shell.pid"
printf '%s' "$ipc_dir" > "$2/ipc.path"
"""


class OwnedShellFixture:
    def setUp(self):
        self.assertIsNotNone(BASH, "real Bash is required, not skipped")
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)

    def launch(self, body, *arguments):
        environment = dict(os.environ, TMPDIR=str(self.root))
        process = subprocess.Popen(
            [BASH, "-c", PROLOGUE + body, "owned-shell", str(SUPPORT),
             str(self.root), sys.executable, str(GRAPH), *arguments],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=environment,
        )
        self.addCleanup(self.collect_if_needed, process, self.root)
        return process

    def send(self, name, process, root=None):
        require_live(self, process)
        pid = ((root or self.root) / "shell.pid").read_text()
        if os.name == "posix":
            self.assertEqual(int(pid), process.pid)
            process.send_signal(getattr(signal, "SIG" + name))
        else:
            subprocess.run([BASH, "-c", 'kill -"$1" "$2"', "owned-signal", name, pid],
                           check=True, capture_output=True, text=True)

    def collect_if_needed(self, process, root):
        if process.poll() is None:
            until(lambda: (root / "shell.pid").exists() or process.poll() is not None)
            if process.poll() is None:
                self.send("TERM", process, root)
        process.communicate(timeout=20)

    def rejected(self, process, lock=False, pending=0, phase="validate"):
        stdout, stderr = process.communicate(timeout=20)
        ipc_path = self.root / "ipc.path"
        self.assertTrue(ipc_path.exists(), stdout + stderr)
        ipc = Path(ipc_path.read_text())
        record = assert_unsupported(self, process, IPC, ipc, "1", pending)
        self.assertEqual((self.root / "runner.lock").exists(), lock)
        self.assertEqual(len(list(self.root.glob("kle-owned.*"))), 1)
        self.assertIn("ownership diagnostics retained", stderr)
        self.assertEqual(list(self.root.glob("*.json")), [])
        self.assertEqual(record["phase"], phase)

    def new_root(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def collected(self, process, code, foreign=False):
        stdout, stderr = process.communicate(timeout=20)
        self.assertEqual(process.returncode, code, stdout + stderr)
        self.assertEqual((self.root / "runner.lock").exists(), foreign)
        ipc_path = self.root / "ipc.path"
        if ipc_path.exists():
            self.assertFalse(Path(ipc_path.read_text()).exists(), stderr)
        self.assertEqual(list(self.root.glob("kle-owned.*")), [], stderr)
        return stderr
