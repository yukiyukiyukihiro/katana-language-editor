"""Real Bash signal handling at the owned lock mkdir/write race window."""

import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


HERE = Path(__file__).resolve().parent
SUPPORT = HERE / "isolated-linux/runner-support.sh"
IPC_SOURCE = HERE / "isolated-linux/owned_process_ipc.py"
BASH = shutil.which("bash")


SITE = r'''
import json, os, subprocess, sys
from pathlib import Path

target = Path(os.environ["KLE_IPC_SOURCE"]).resolve()
marker = Path(os.environ["KLE_PROOF_MARKER"])
parent = Path(os.environ["KLE_RUN_ROOT"])
armed = True

def profile(frame, event, arg):
    global armed
    if not armed or event != "call" or frame.f_code.co_name != "write":
        return profile
    caller = frame.f_back
    if caller is None or caller.f_code.co_name != "acquire":
        return profile
    if Path(frame.f_code.co_filename).resolve() != target:
        return profile
    destination = Path(frame.f_locals["path"])
    lock = Path(caller.f_locals["path"])
    root = Path(caller.f_locals["root"])
    if destination != lock / "owner.json":
        return profile
    observation = {
        "event": "before_owner_write",
        "lock_dir_exists": lock.is_dir(),
        "owner_json_absent": not (lock / "owner.json").exists(),
        "root_lock_not_owned": not (root / "lock.json").exists(),
    }
    marker.write_text(json.dumps(observation, sort_keys=True), encoding="utf-8")
    # MSYSのPID変換も実Bash側へ委ね、別processを誤指定しない。
    subprocess.run([os.environ["KLE_BASH"], "-c", 'kill -"$1" "$2"',
                    "owned-race-signal", os.environ["KLE_SIGNAL"],
                    (parent / "shell.pid").read_text()], check=True,
                   capture_output=True, text=True)
    armed = False
    sys.setprofile(None)
    return None

sys.setprofile(profile)
'''


PROLOGUE = r'''
set -euo pipefail
source "$1"
initialize_runner_state unit "$2/runner.lock"
# trap 実行時の $2 は関数引数に変わるため、lock 外の観測先を先に固定する。
readonly phase_log="$2/phase.log"
trap 'cleanup "$?"' EXIT
trap 'handle_interrupt 130; printf "INT:%s:%s:%s\n" "$critical_section" "$lock_state" "$pending_signal" >> "$phase_log"' INT
trap 'handle_interrupt 143; printf "TERM:%s:%s:%s\n" "$critical_section" "$lock_state" "$pending_signal" >> "$phase_log"' TERM
initialize_owned_ipc
printf '%s' "$$" > "$2/shell.pid"
printf '%s' "$ipc_dir" > "$2/ipc.path"
acquire_runner_lock
'''


class OwnedAcquisitionRaceTests(unittest.TestCase):
    def setUp(self):
        self.assertIsNotNone(BASH, "real Bash is required")
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)

    def test_signal_between_lock_mkdir_and_owner_write(self):
        for signal_name, exit_code in (("INT", 130), ("TERM", 143)):
            with self.subTest(signal=signal_name):
                root = self.root / signal_name
                root.mkdir()
                observer = root / "observer"
                observer.mkdir()
                (observer / "sitecustomize.py").write_text(SITE, encoding="utf-8")
                marker = root / "proof.json"
                environment = dict(os.environ)
                environment.update({
                    "TMPDIR": str(root),
                    "PYTHONPATH": str(observer),
                    "KLE_IPC_SOURCE": str(IPC_SOURCE),
                    "KLE_PROOF_MARKER": str(marker),
                    "KLE_RUN_ROOT": str(root),
                    "KLE_SIGNAL": signal_name,
                    "KLE_BASH": BASH,
                })
                process = subprocess.Popen(
                    [BASH, "-c", PROLOGUE, "owned-acquisition", str(SUPPORT), str(root)],
                    stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                    env=environment,
                )
                try:
                    stdout, stderr = process.communicate(timeout=20)
                except subprocess.TimeoutExpired:
                    pid_file = root / "shell.pid"
                    if pid_file.exists() and process.poll() is None:
                        subprocess.run([BASH, "-c", 'kill -TERM "$1"', "race-cleanup",
                                        pid_file.read_text()], check=False,
                                       capture_output=True, text=True)
                    stdout, stderr = process.communicate(timeout=20)
                    self.fail("parent Bash did not finish within 20 seconds: " + stdout + stderr)

                self.assertEqual(process.returncode, exit_code, stdout + stderr)
                self.assertEqual(json.loads(marker.read_text(encoding="utf-8")), {
                    "event": "before_owner_write", "lock_dir_exists": True,
                    "owner_json_absent": True, "root_lock_not_owned": True,
                })
                self.assertEqual((root / "phase.log").read_text(encoding="utf-8"),
                                 f"{signal_name}:1:acquiring:{exit_code}\n")
                self.assertNotIn("ownership diagnostics retained", stderr)
                self.assertFalse((root / "runner.lock").exists())
                ipc_path = root / "ipc.path"
                self.assertTrue(ipc_path.exists(), stderr)
                self.assertFalse(Path(ipc_path.read_text()).exists(), stderr)
                self.assertEqual(list(root.glob("kle-owned.*")), [], stderr)


if __name__ == "__main__":
    unittest.main()
