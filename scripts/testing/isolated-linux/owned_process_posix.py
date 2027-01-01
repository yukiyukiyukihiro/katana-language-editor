"""Pinned POSIX group for inheriting Git/Docker clients, not general containment.

setsid/setpgid escape is outside the group contract. Linux adopted survivors fail
closed. Non-Linux platforms are rejected before spawning; general Darwin
descendant ownership remains unsupported.
Docker daemon-side objects require the separate CID/label cleanup.
"""

import ctypes
import json
import os
import select
import signal
import subprocess
import sys
import time


def enable_reaping():
    if sys.platform.startswith("linux"):
        libc = ctypes.CDLL(None, use_errno=True)
        libc.prctl.argtypes = [ctypes.c_int, ctypes.c_ulong, ctypes.c_ulong,
                               ctypes.c_ulong, ctypes.c_ulong]
        libc.prctl.restype = ctypes.c_int
        if libc.prctl(36, 1, 0, 0, 0) != 0:  # PR_SET_CHILD_SUBREAPER
            raise OSError(ctypes.get_errno(), "cannot own orphan reaping")


def anchor(events, gate, command):
    try:
        os.setsid()
        # group leader を wait まで保持し、終了済み command の PID 再利用を防ぐ。
        signal.signal(signal.SIGINT, lambda *_: None)
        signal.signal(signal.SIGTERM, lambda *_: None)
        os.write(events, (json.dumps({"ready": os.getpid()}) + "\n").encode())
        if os.read(gate, 1) != b"G":
            os.killpg(os.getpgrp(), signal.SIGKILL)
        child = subprocess.Popen(command)
        os.write(events, (json.dumps({"command_pid": child.pid}) + "\n").encode())
        result = child.wait()
        os.write(events, (json.dumps({"returncode": result}) + "\n").encode())
        # 親の異常終了による pipe EOF でも、この session だけを回収する。
        os.read(gate, 1)
        os.killpg(os.getpgrp(), signal.SIGKILL)
    except BaseException as error:
        os.write(events, (json.dumps({"error": str(error)}) + "\n").encode())
        os._exit(125)


class OwnedGroup:
    def __init__(self, command):
        # group 消失だけでは escaped descendant の不在を証明できない。
        if not sys.platform.startswith("linux"):
            raise RuntimeError(
                f"unsupported POSIX ownership backend: {sys.platform}; "
                "descendant ownership cannot be authenticated"
            )
        enable_reaping()
        self.pid = None
        self.buffer = b""
        self.result = None
        self.command_pid = None
        self.reaped = False
        self.wait_result = None
        self.killed = False
        self.registered = False
        self.uncertainty = "owned POSIX group absence not confirmed"
        self.events, events_write = os.pipe()
        gate_read, self.gate = os.pipe()
        try:
            self.pid = os.fork()
        except BaseException:
            for descriptor in (self.events, events_write, gate_read, self.gate):
                os.close(descriptor)
            raise
        if self.pid == 0:
            try:
                os.close(self.events)
                os.close(self.gate)
                anchor(events_write, gate_read, command)
            finally:
                os._exit(125)
        os.close(events_write)
        os.close(gate_read)
        os.set_blocking(self.events, False)
        self.identity = {"kind": "posix-session", "session": self.pid,
                         "group": self.pid, "leader": self.pid,
                         "scope": "inherited-process-group; no setsid/setpgid escape proof"}

    def register(self, deadline):
        while time.monotonic() < deadline:
            if not select.select([self.events], [], [], 0.02)[0]:
                continue
            for message in self.messages():
                if message == {"ready": self.pid}:
                    if os.getsid(self.pid) != self.pid or os.getpgid(self.pid) != self.pid:
                        raise RuntimeError("session ownership mismatch")
                    self.registered = True
                    return
                raise RuntimeError(f"invalid session registration: {message}")
        raise TimeoutError("session registration deadline expired")

    def start(self):
        os.write(self.gate, b"G")

    def messages(self):
        chunk = os.read(self.events, 65536)
        if not chunk:
            raise RuntimeError("session leader lost before cleanup")
        self.buffer += chunk
        messages = []
        while b"\n" in self.buffer:
            line, self.buffer = self.buffer.split(b"\n", 1)
            messages.append(json.loads(line))
        return messages

    def poll(self):
        if select.select([self.events], [], [], 0)[0]:
            for message in self.messages():
                if "error" in message:
                    raise RuntimeError(message["error"])
                if "command_pid" in message:
                    self.command_pid = message["command_pid"]
                if "returncode" in message:
                    self.result = message["returncode"]
        return self.result

    def terminate(self):
        if self.registered:
            os.killpg(self.pid, signal.SIGTERM)
        else:
            os.kill(self.pid, signal.SIGTERM)

    def kill(self):
        # leader はここまで reap しないため、group identity は再利用されない。
        if self.registered:
            os.killpg(self.pid, signal.SIGKILL)
        else:
            os.kill(self.pid, signal.SIGKILL)
        self.killed = True

    def absent(self):
        if not self.killed:
            return False
        if not self.reaped:
            pid, status = os.waitpid(self.pid, os.WNOHANG)
            self.reaped = pid == self.pid
            if self.reaped:
                self.wait_result = os.waitstatus_to_exitcode(status)
        if not self.reaped:
            return False
        if sys.platform.startswith("linux"):
            for _ in range(128):
                try:
                    pid, _ = os.waitpid(-self.pid, os.WNOHANG)
                    if pid == 0:
                        break
                except ChildProcessError:
                    break
            else:
                return False
        try:
            os.killpg(self.pid, 0)
        except ProcessLookupError:
            if sys.platform.startswith("linux"):
                # group を離れた養子を発見しても PID 推測で停止せず、不確実なまま失敗する。
                for _ in range(128):
                    try:
                        pid, _ = os.waitpid(-1, os.WNOHANG)
                    except ChildProcessError:
                        return True
                    if pid == 0:
                        self.uncertainty = "adopted descendants remain outside the owned group"
                        return False
                return False
            return True
        return False

    def close(self):
        os.close(self.gate)
        os.close(self.events)
