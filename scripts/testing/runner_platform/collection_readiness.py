"""Test-only finite loopback readiness; never a production launch hook."""

import secrets
import socket
import time

from .collection_contract import CHILD_SECONDS

FRAME_LIMIT = 128


class CollectionReadiness:
    def __init__(self):
        self.nonce = secrets.token_hex(32)
        self.listener = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.sockets = [self.listener]
        self.error, self.close_errors = None, []
        self.attempted, self.valid, self.reads = False, False, 0
        self.started = self.limit = self.ready_at = self.finished = None
        self.deadline = self.pid = None
        try:
            self.listener.bind(("127.0.0.1", 0))
            self.listener.listen(1)
        except BaseException:
            self.close()
            raise
        self.address = self.listener.getsockname()

    def source(self, before="", mode="ready"):
        return ("\nimport os, socket, threading\n"
                "with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as channel:\n"
                f" channel.settimeout({CHILD_SECONDS})\n"
                f" channel.connect({self.address!r})\n"
                + "".join(" " + line + "\n" for line in before.splitlines())
                + " (MARKER.parent / 'tmp/acceptance/import-entered').touch()\n"
                f" frame = ({self.nonce!r} + ':' + str(os.getpid()) + '\\n').encode()\n"
                f" mode = {mode!r}\n"
                " if mode == 'nonce': frame = b'wrong:' + str(os.getpid()).encode() + b'\\n'\n"
                f" if mode == 'pid': frame = ({self.nonce!r} + ':' + str(os.getpid() + 1) + '\\n').encode()\n"
                " if mode == 'eof': frame = b''\n"
                " if mode == 'partial': frame = frame[:-1]\n"
                f" if mode == 'oversize': frame = b'x' * {FRAME_LIMIT + 1}\n"
                " if mode == 'silent': threading.Event().wait()\n"
                " if mode == 'fragment':\n"
                "  for index in range(0, len(frame), 3): channel.sendall(frame[index:index + 3])\n"
                " else: channel.sendall(frame)\n"
                "threading.Event().wait()\n")

    def remaining(self):
        remaining = self.limit - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("readiness total budget expired")
        return remaining

    def receive(self, connection):
        frame = bytearray()
        while b"\n" not in frame:
            if len(frame) >= FRAME_LIMIT:
                raise ValueError("readiness frame limit exceeded")
            connection.settimeout(self.remaining())
            chunk = connection.recv(min(16, FRAME_LIMIT - len(frame)))
            self.reads += 1
            if not chunk:
                raise EOFError("readiness EOF before complete frame")
            frame.extend(chunk)
        expected = (self.nonce + ":" + str(self.pid) + "\n").encode()
        if frame != expected:
            raise ValueError("readiness nonce/PID/frame mismatch")

    def wait(self, process, deadline):
        self.attempted = True
        self.started = time.monotonic()
        self.limit = self.started + CHILD_SECONDS
        self.deadline, self.pid = deadline, process.pid
        try:
            self.listener.settimeout(self.remaining())
            connection, _ = self.listener.accept()
            self.sockets.append(connection)
            self.receive(connection)
            self.remaining()
            self.ready_at, self.valid = time.monotonic(), True
        except BaseException as error:
            self.error = error
        finally:
            self.close()
            self.finished = time.monotonic()

    def close(self):
        for channel in self.sockets:
            try:
                channel.close()
            except BaseException as error:
                self.close_errors.append(error)

    def record(self):
        return dict(attempted=self.attempted, valid=self.valid, nonce=self.nonce,
                    pid=self.pid, deadline=self.deadline, started=self.started,
                    limit=self.limit, ready_at=self.ready_at, finished=self.finished,
                    budget_seconds=CHILD_SECONDS, reads=self.reads,
                    error=None if self.error is None else repr(self.error),
                    close_errors=[repr(error) for error in self.close_errors],
                    sockets_closed=[channel.fileno() == -1 for channel in self.sockets])
