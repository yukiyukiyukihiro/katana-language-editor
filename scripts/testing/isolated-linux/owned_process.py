"""Owned phase launcher and capability operations (stdlib only)."""

import json
import os
import signal
import sys
import threading
import time

import owned_process_ipc as ipc


PENDING = 0
POLL = threading.Event()


def interrupt(number, _frame):
    global PENDING
    if not PENDING:
        PENDING = 130 if number == signal.SIGINT else 143


def stop_request(path):
    if PENDING:
        return PENDING
    request = path / "stop.json"
    if request.exists():
        value = ipc.read(request)
        if value not in (130, 143):
            raise ValueError("invalid stop request")
        return value
    return 0


def pause():
    POLL.wait(0.02)


def run(root, phase, name, command):
    if not command:
        raise ValueError("phase command is required")
    path = ipc.phase_path(root, phase)
    if os.name == "nt":
        from owned_process_windows import OwnedGroup
    elif os.name == "posix" and sys.platform != "cygwin":
        from owned_process_posix import OwnedGroup
    else:
        raise RuntimeError("unsupported OS ownership; native Windows Python is required")
    group = None
    record = {"phase": name, "launcher": os.getpid(), "cleanup_complete": False,
              "registration": "pending", "returncode": None,
              "pending_signal": 0, "errors": []}
    result = 125
    try:
        group = OwnedGroup(command)
        record["identity"] = group.identity
        group.register(time.monotonic() + 10)
        record["registration"] = "complete"
        ipc.write(path / "identity.json", record)
        record["pending_signal"] = stop_request(path)
        if not record["pending_signal"]:
            group.start()
            while True:
                record["returncode"] = group.poll()
                record["pending_signal"] = stop_request(path)
                if record["returncode"] is not None or record["pending_signal"]:
                    break
                pause()
        result = record["pending_signal"] or record["returncode"] or 0
    except Exception as error:
        record["errors"].append(str(error))
    finally:
        if group is not None:
            try:
                group.terminate()
            except Exception as error:
                record["errors"].append(f"stop request: {error}")
            try:
                deadline = time.monotonic() + 2
                # 通常終了でも残った子孫には同じ TERM/KILL と不在確認を適用する。
                while time.monotonic() < deadline:
                    if os.name == "nt" and group.absent():
                        break
                    if os.name == "posix":
                        returned = group.poll()
                        if returned is not None:
                            record["returncode"] = returned
                    pause()
            except Exception as error:
                record["errors"].append(f"grace wait: {error}")
            try:
                group.kill()
                deadline = time.monotonic() + 10
                while not group.absent():
                    if time.monotonic() >= deadline:
                        raise TimeoutError(getattr(group, "uncertainty", "owned Job absence not confirmed"))
                    pause()
                record["cleanup_complete"] = True
                record["direct_child_waited"] = group.reaped
                record["direct_child_result"] = group.wait_result
                record["command_pid"] = group.command_pid
            except Exception as error:
                record["errors"].append(f"cleanup: {error}")
            finally:
                try:
                    group.close()
                except Exception as error:
                    record["cleanup_complete"] = False
                    record["errors"].append(f"close ownership handles: {error}")
        record["pending_signal"] = stop_request(path)
        ipc.write(path / "result.json", record)
        print("isolated-linux owned phase: " + json.dumps(record, sort_keys=True),
              file=sys.stderr, flush=True)
    if record["errors"] or not record["cleanup_complete"]:
        return 125
    result = record["pending_signal"] or result
    return 128 - result if result < 0 else min(result, 255)


def main(arguments):
    operation, directory, *rest = arguments
    if operation == "create":
        print(ipc.create(directory))
        return 0
    token, *rest = rest
    root = ipc.validate(directory, token)
    if operation == "prepare":
        ipc.prepare(root, rest[0])
    elif operation == "request":
        ipc.request(root, rest[0], int(rest[1]))
    elif operation == "check":
        ipc.check(root, rest[0])
    elif operation == "acquire":
        return 0 if ipc.acquire(root, rest[0], token) else 1
    elif operation == "release":
        ipc.release(root, token)
    elif operation == "dispose":
        ipc.dispose(root)
    elif operation == "finalize":
        ipc.finalize(root, token)
    elif operation == "run":
        phase, name, separator, *command = rest
        if separator != "--":
            raise ValueError("expected -- before phase command")
        return run(root, phase, name, command)
    else:
        raise ValueError("unknown capability operation")
    return 0


if __name__ == "__main__":
    signal.signal(signal.SIGINT, interrupt)
    signal.signal(signal.SIGTERM, interrupt)
    if os.name == "nt":
        signal.signal(signal.SIGBREAK, interrupt)
    try:
        sys.exit(main(sys.argv[1:]))
    except (OSError, ValueError, RuntimeError) as failure:
        print(f"isolated-linux ownership failure: {failure}", file=sys.stderr)
        sys.exit(125)
