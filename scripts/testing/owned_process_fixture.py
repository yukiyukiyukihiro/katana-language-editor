import importlib.util
from pathlib import Path
import threading
import time


DIRECTORY = Path(__file__).resolve().parent / "isolated-linux"
LAUNCHER = DIRECTORY / "owned_process.py"
SPEC = importlib.util.spec_from_file_location("owned_ipc_test", DIRECTORY / "owned_process_ipc.py")
IPC = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(IPC)
PULSE = threading.Event()


def until(predicate, seconds=15):
    deadline = time.monotonic() + seconds
    while not predicate():
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise AssertionError("readiness/cleanup deadline expired")
        PULSE.wait(min(0.01, remaining))
