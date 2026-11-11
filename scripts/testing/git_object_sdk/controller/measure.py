#!/usr/bin/env python3
"""受け入れゲート向けに期限付きで監査可能な容量測定を行う。"""

from __future__ import annotations

import os
import sys

_TRACE_ENABLED = len(sys.argv) > 1 and sys.argv[1] == "--trace-phases"
if _TRACE_ENABLED:
    del sys.argv[1]
    _TRACE = open(3, "w", encoding="ascii", buffering=1, closefd=False)
    _TRACE_CALL = os.environ.get("KLE_PHASE_CALL_ID")
    if not _TRACE_CALL or not all(
        char.isascii() and (char.isalnum() or char in "._-")
        for char in _TRACE_CALL
    ):
        raise ValueError("KLE_PHASE_CALL_ID is required and must be ASCII alphanumeric, dot, underscore, or hyphen")
    _TRACE.write(f"call={_TRACE_CALL} phase=python-after-bootstrap-before-common-import pid={os.getpid()}\n")
    _TRACE.flush()
else:
    _TRACE = None


def trace_phase(name: str) -> None:
    if _TRACE is not None:
        _TRACE.write(f"call={_TRACE_CALL} phase={name} pid={os.getpid()}\n")
        _TRACE.flush()

import argparse
import base64
import datetime as dt
import json
import math
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import time
from typing import Sequence

trace_phase("python-after-common-imports")


ROOT = Path("/Users/hiroyuki_furuno/works/private/katana-language-editor")
TARGET = ROOT / "tmp" / "acceptance" / "kle-owned-runtime-build-20261022"
SAMPLE_BUDGET_SECONDS = 1.0
MAX_DU_ATTEMPTS = 3
MAX_OUTPUT_BYTES = 1024 * 1024
MAX_FIELD = sys.maxsize
DU_LIMIT = re.compile(rb"([0-9]{1,19})\t" + re.escape(os.fsencode(TARGET)) + rb"\n?\Z")
SAMPLE_ID = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,79}\Z")
IDENTITY_TOKEN = re.compile(r"(0|[1-9][0-9]{0,18}):(0|[1-9][0-9]{0,18})\Z")
DF_HEADERS = {
    tuple(header.split())
    for header in (
        b"Filesystem 1024-blocks Used Available Capacity Mounted on",
        b"Filesystem 1024-blocks Used Available Capacity iused ifree %iused Mounted on",
        b"Filesystem 1K-blocks Used Available Use% Mounted on",
    )
}


class MeasurementError(Exception):
    """測定または必須の監査記録に失敗した。"""


def utc_now() -> str:
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def emit_error(message: str) -> int:
    print(json.dumps({"error": message}, ensure_ascii=True), file=sys.stderr)
    return 1


def write_json_exclusive(directory: Path, sample_id: str, kind: str, attempt: int, record: dict[str, object]) -> None:
    path = directory / f"{sample_id}-{kind}-{attempt}.json"
    payload = (json.dumps(record, sort_keys=True, ensure_ascii=True) + "\n").encode("ascii")
    trace_phase(f"audit-before-open-{kind}-{attempt}")
    with path.open("xb") as stream:
        stream.write(payload)
        stream.flush()
        os.fsync(stream.fileno())
    trace_phase(f"audit-after-fsync-{kind}-{attempt}")


def output_fields(raw: bytes | None) -> dict[str, object]:
    value = raw or b""
    fields: dict[str, object] = {"stdout_b64": base64.b64encode(value).decode("ascii")}
    try:
        decoded = value.decode("utf-8", errors="strict")
    except UnicodeDecodeError:
        fields["stdout_utf8"] = None
    else:
        if all(char.isprintable() or char in "\r\n\t" for char in decoded):
            fields["stdout_utf8"] = decoded
        else:
            fields["stdout_utf8"] = None
    return fields


def capture_fields(stdout: bytes | None, stderr: bytes | None) -> dict[str, object]:
    result = output_fields(stdout)
    err = stderr or b""
    result["stderr_b64"] = base64.b64encode(err).decode("ascii")
    try:
        decoded = err.decode("utf-8", errors="strict")
    except UnicodeDecodeError:
        result["stderr_utf8"] = None
    else:
        result["stderr_utf8"] = decoded if all(c.isprintable() or c in "\r\n\t" for c in decoded) else None
    return result


def validate_deadline(token: str) -> float:
    try:
        deadline = float(token)
    except ValueError as exc:
        raise MeasurementError("invalid deadline token") from exc
    if not math.isfinite(deadline) or deadline <= time.monotonic():
        raise MeasurementError("deadline expired or invalid")
    return deadline


def require_within_deadlines(block_deadline: float, original_deadline: float) -> None:
    """監査書き込み後も含め、両方の期限内であることを要求する。"""
    now = time.monotonic()
    if now > block_deadline or now > original_deadline:
        raise MeasurementError("measurement or audit exceeded its deadline")


def remaining(args: argparse.Namespace) -> int:
    """既存期限までの残時間を上限付きで返し、新しい期限は作らない。"""
    try:
        deadline = float(args.deadline)
    except ValueError as exc:
        raise MeasurementError("invalid deadline token") from exc
    maximum = args.maximum
    if not math.isfinite(deadline):
        raise MeasurementError("deadline token must be finite")
    if not math.isfinite(maximum) or maximum <= 0 or maximum > 600:
        raise MeasurementError("maximum must be finite and greater than 0 and at most 600")
    seconds_left = deadline - time.monotonic()
    if seconds_left <= 0:
        raise MeasurementError("deadline expired")
    trace_phase("remaining-print-before")
    print(min(maximum, seconds_left))
    trace_phase("remaining-print-returned")
    return 0


def parse_du(stdout: bytes) -> tuple[int | None, str]:
    if len(stdout) > MAX_OUTPUT_BYTES:
        return None, "stdout_too_large"
    match = DU_LIMIT.fullmatch(stdout)
    if match is None:
        return None, "invalid_du_record"
    value = int(match.group(1))
    if value > MAX_FIELD:
        return None, "du_value_out_of_range"
    return value, "valid"


def parse_df(stdout: bytes) -> tuple[int | None, str]:
    if len(stdout) > MAX_OUTPUT_BYTES:
        return None, "stdout_too_large"
    lines = stdout.splitlines()
    if len(lines) != 2 or tuple(lines[0].split()) not in DF_HEADERS:
        return None, "invalid_df_header_or_record_count"
    fields = lines[1].split(None, 5)
    if len(fields) != 6 or not fields[0] or not fields[5]:
        return None, "invalid_df_record"
    available = fields[3]
    if not re.fullmatch(rb"[0-9]{1,19}", available):
        return None, "invalid_df_available_field"
    value = int(available)
    if value > MAX_FIELD:
        return None, "df_available_out_of_range"
    return value, "valid"


def trusted_target_parent() -> tuple[int, int]:
    # 固定パスの全親を検査し、初期化は検査済み親の fd に限定する。
    uid = os.getuid()
    root_device = ROOT.lstat().st_dev
    for path in (*reversed(ROOT.parents), ROOT, ROOT / "tmp", TARGET.parent):
        info = path.lstat()
        allowed_owners = {uid} if path == ROOT or ROOT in path.parents else {0, uid}
        if not stat.S_ISDIR(info.st_mode) or info.st_uid not in allowed_owners or info.st_mode & 0o022:
            raise MeasurementError(f"untrusted target ancestor: {path}")
        if path.resolve(strict=True) != path:
            raise MeasurementError(f"noncanonical target ancestor: {path}")
        if (path == ROOT or ROOT in path.parents) and info.st_dev != root_device:
            raise MeasurementError(f"target ancestor is on a different device: {path}")
    before = TARGET.parent.lstat()
    fd = os.open(TARGET.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    opened = os.fstat(fd)
    if (before.st_dev, before.st_ino) != (opened.st_dev, opened.st_ino):
        os.close(fd)
        raise MeasurementError("target parent changed while opening")
    return fd, root_device


def validate_identity(token: str, allow_absent: bool = False) -> str:
    if allow_absent and token == "absent":
        return token
    if not IDENTITY_TOKEN.fullmatch(token) or any(int(value) > MAX_FIELD for value in token.split(":")):
        raise MeasurementError("invalid target identity")
    return token


def target_state(initial: bool, expected_identity: str | None = None) -> tuple[str, str]:
    parent_fd, root_device = trusted_target_parent()
    try:
        try:
            info = os.stat(TARGET.name, dir_fd=parent_fd, follow_symlinks=False)
        except FileNotFoundError:
            if initial and expected_identity in (None, "absent"):
                return "initial_absent", "absent"
            raise MeasurementError("target is absent outside initial sample") from None
        if not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o022:
            raise MeasurementError("target must be an owned non-symlink directory without group/other write")
        if info.st_dev != root_device or TARGET.resolve(strict=True) != TARGET:
            raise MeasurementError("target must be canonical and on the repo device")
        current = TARGET.lstat()
        if (info.st_dev, info.st_ino) != (current.st_dev, current.st_ino):
            raise MeasurementError("target changed during validation")
        identity = validate_identity(f"{info.st_dev}:{info.st_ino}")
        if expected_identity is not None and identity != expected_identity:
            raise MeasurementError("target identity changed or appeared after initial absence")
        return "present", identity
    finally:
        os.close(parent_fd)


def initialize_target(args: argparse.Namespace) -> int:
    original_deadline = validate_deadline(args.deadline)
    block_deadline = min(time.monotonic() + SAMPLE_BUDGET_SECONDS, original_deadline)
    expected_identity = validate_identity(args.initial_identity, allow_absent=True)
    state, identity = target_state(initial=(expected_identity == "absent"), expected_identity=expected_identity)
    if state == "initial_absent":
        parent_fd, _ = trusted_target_parent()
        try:
            require_within_deadlines(block_deadline, original_deadline)
            os.mkdir(TARGET.name, mode=0o700, dir_fd=parent_fd)
            created = os.stat(TARGET.name, dir_fd=parent_fd, follow_symlinks=False)
            identity = validate_identity(f"{created.st_dev}:{created.st_ino}")
        finally:
            os.close(parent_fd)
    target_state(initial=False, expected_identity=identity)
    require_within_deadlines(block_deadline, original_deadline)
    print(identity)
    return 0

def run_measurement(
    kind: str,
    command: Sequence[str],
    attempt: int,
    block_deadline: float,
    original_deadline: float,
    sample_id: str,
) -> tuple[int | None, dict[str, object]]:
    started_utc = utc_now()
    started_mono = time.monotonic()
    remaining = min(block_deadline, original_deadline) - started_mono
    record: dict[str, object] = {
        "sample_id": sample_id,
        "kind": kind,
        "attempt": attempt,
        "started_utc": started_utc,
        "started_monotonic": started_mono,
        "command": list(command),
        "status": "not_run_deadline_exhausted",
        "exit_code": None,
    }
    value: int | None = None
    validation = "not_run_deadline_exhausted"
    if remaining > 0:
        trace_phase(f"native-before-spawn-{kind}-{attempt}")
        try:
            completed = subprocess.run(
                command,
                cwd=ROOT,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                timeout=remaining,
                check=False,
            )
        except subprocess.TimeoutExpired as exc:
            trace_phase(f"native-timed-out-{kind}-{attempt}")
            record["status"] = "timed_out"
            record.update(capture_fields(exc.stdout, exc.stderr))
            record["exit_code"] = None
            validation = "timed_out"
        except OSError as exc:
            trace_phase(f"native-spawn-failed-{kind}-{attempt}")
            record["status"] = "spawn_failed"
            record["spawn_error"] = f"{type(exc).__name__}: {exc}"
            record["exit_code"] = None
            validation = "spawn_failed"
        else:
            trace_phase(f"native-returned-{kind}-{attempt}")
            record.update(capture_fields(completed.stdout, completed.stderr))
            record["exit_code"] = completed.returncode
            record["status"] = "completed"
            if kind == "du" and completed.returncode == 0:
                value, validation = parse_du(completed.stdout)
            elif kind == "df" and completed.returncode == 0:
                value, validation = parse_df(completed.stdout)
            else:
                validation = "nonzero_exit" if completed.returncode != 0 else "not_parsed"
    record["ended_utc"] = utc_now()
    record["ended_monotonic"] = time.monotonic()
    record["validation"] = validation
    record["accepted"] = value is not None
    return value, record


def sample(args: argparse.Namespace) -> int:
    try:
        original_deadline = validate_deadline(args.deadline)
        if not SAMPLE_ID.fullmatch(args.sample_id):
            raise MeasurementError("invalid sample id")
        output_dir = Path(args.output_dir)
        if not output_dir.is_absolute():
            output_dir = ROOT / output_dir
        if not output_dir.is_dir() or output_dir.is_symlink():
            raise MeasurementError("output directory must be an existing non-symlink directory")
        block_deadline = min(time.monotonic() + SAMPLE_BUDGET_SECONDS, original_deadline)
        if args.initial:
            if args.sample_id != "initial" or args.expected_identity is not None:
                raise MeasurementError("initial sample must use initial id without an expected identity")
            expected_identity = None
        else:
            if args.expected_identity is None:
                raise MeasurementError("non-initial sample requires the initialized target identity")
            expected_identity = validate_identity(args.expected_identity)
        trace_phase("target-validation-before-initial")
        state, identity = target_state(args.initial, expected_identity=expected_identity)
        trace_phase("target-validation-after-initial")

        if state == "initial_absent":
            du_value = 0
            absent_record: dict[str, object] = {
                "sample_id": args.sample_id,
                "kind": "du",
                "attempt": 0,
                "started_utc": utc_now(),
                "started_monotonic": time.monotonic(),
                "ended_utc": utc_now(),
                "ended_monotonic": time.monotonic(),
                "status": "not_run_initial_target_absent",
                "validation": "explicit_initial_zero",
                "accepted": True,
                "target_state": "initial_absent",
            }
            write_json_exclusive(output_dir, args.sample_id, "du", 0, absent_record)
            require_within_deadlines(block_deadline, original_deadline)
        else:
            du_value = None
            for attempt in range(1, MAX_DU_ATTEMPTS + 1):
                # du の走査中に target の構造が変わっていないか、各起動直前に確認する。
                trace_phase(f"target-validation-before-du-pre-{attempt}")
                target_state(initial=False, expected_identity=identity)
                trace_phase(f"target-validation-after-du-pre-{attempt}")
                value, record = run_measurement("du", ("du", "-sk", str(TARGET)), attempt, block_deadline, original_deadline, args.sample_id)
                accepted = value is not None and record["exit_code"] == 0
                record["accepted"] = accepted
                write_json_exclusive(output_dir, args.sample_id, "du", attempt, record)
                trace_phase(f"target-validation-before-du-post-{attempt}")
                target_state(initial=False, expected_identity=identity)
                trace_phase(f"target-validation-after-du-post-{attempt}")
                require_within_deadlines(block_deadline, original_deadline)
                if accepted:
                    du_value = value
                    break
                if time.monotonic() >= block_deadline or time.monotonic() >= original_deadline:
                    break
            if du_value is None:
                raise MeasurementError("du measurement failed")

        free_value, df_record = run_measurement("df", ("df", "-k", "."), 1, block_deadline, original_deadline, args.sample_id)
        df_record["accepted"] = free_value is not None and df_record["exit_code"] == 0
        write_json_exclusive(output_dir, args.sample_id, "df", 1, df_record)
        require_within_deadlines(block_deadline, original_deadline)
        if free_value is None or not df_record["accepted"]:
            raise MeasurementError("df measurement failed")
        trace_phase("target-validation-before-final")
        target_state(initial=(state == "initial_absent"), expected_identity=identity)
        trace_phase("target-validation-after-final")
        require_within_deadlines(block_deadline, original_deadline)
        trace_phase("sample-before-response")
        print(json.dumps({"sample_id": args.sample_id, "target_kib": du_value, "free_kib": free_value, "target_identity": identity}, sort_keys=True))
        return 0
    except (MeasurementError, OSError, ValueError) as exc:
        return emit_error(str(exc))


REGISTRY = Path("/Users/hiroyuki_furuno/.cargo/registry")


def resolver_root_state(path, initial=False, expected=None):
    uid, device = os.getuid(), ROOT.stat().st_dev
    for parent in reversed(path.parents):
        info = parent.lstat()
        if (not stat.S_ISDIR(info.st_mode) or parent.resolve() != parent
                or info.st_uid not in (0, uid) or info.st_mode & 0o022):
            raise MeasurementError("untrusted resolver root ancestor")
    try:
        info = path.lstat()
    except FileNotFoundError:
        if initial and expected in (None, "absent"):
            return "absent"
        raise MeasurementError("resolver root absent outside initial sample") from None
    if (not stat.S_ISDIR(info.st_mode) or info.st_uid != uid or info.st_mode & 0o022
            or path.resolve() != path or info.st_dev != device):
        raise MeasurementError("resolver root ownership/device/type")
    identity = validate_identity(f"{info.st_dev}:{info.st_ino}")
    if expected is not None and identity != expected:
        raise MeasurementError("resolver root identity changed")
    return identity


def parse_resolver_du(raw, roots):
    if len(raw) > MAX_OUTPUT_BYTES:
        raise MeasurementError("resolver du raw cap")
    lines = raw.splitlines()
    if len(lines) != len(roots):
        raise MeasurementError("resolver du record count")
    values = []
    for line, root in zip(lines, roots):
        match = re.fullmatch(rb"([0-9]{1,19})\t" + re.escape(os.fsencode(root)), line)
        if match is None or int(match[1]) > MAX_FIELD:
            raise MeasurementError("resolver du fixed path/number")
        values.append(int(match[1]))
    return values


def resolver_init(args):
    original = validate_deadline(args.deadline)
    end = min(original, time.monotonic() + SAMPLE_BUDGET_SECONDS)
    identities = []
    for path, expected in ((TARGET, args.initial_identity), (REGISTRY, args.initial_registry_identity)):
        validate_identity(expected, allow_absent=True)
        identity = resolver_root_state(path, initial=(expected == "absent"), expected=expected)
        if identity == "absent":
            parent = path.parent
            before = parent.stat()
            fd = os.open(parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
            try:
                if (os.fstat(fd).st_dev, os.fstat(fd).st_ino) != (before.st_dev, before.st_ino):
                    raise MeasurementError("resolver init parent changed")
                os.mkdir(path.name, mode=0o700, dir_fd=fd)
            finally:
                os.close(fd)
            identity = resolver_root_state(path)
        identities.append(identity)
    require_within_deadlines(end, original)
    print(*identities)
    return 0


def resolver_sample(args):
    try:
        original = validate_deadline(args.deadline)
        end = min(original, time.monotonic() + SAMPLE_BUDGET_SECONDS)
        if not SAMPLE_ID.fullmatch(args.sample_id):
            raise MeasurementError("invalid resolver sample id")
        directory = Path(args.output_dir)
        if directory != ROOT / "tmp/acceptance/dependency-owned-resolver-attempt-01/samples":
            raise MeasurementError("fixed resolver sample directory")
        if not directory.is_dir() or directory.resolve() != directory:
            raise MeasurementError("resolver sample directory missing/symlink")
        if args.initial:
            if args.sample_id != "initial" or args.expected_identity or args.expected_registry_identity:
                raise MeasurementError("initial resolver sample arguments")
        elif not args.expected_identity or not args.expected_registry_identity:
            raise MeasurementError("both resolver identities required")
        identities = [resolver_root_state(path, args.initial, expected) for path, expected in
                      ((TARGET, args.expected_identity), (REGISTRY, args.expected_registry_identity))]
        roots = [p for p, identity in zip((TARGET, REGISTRY), identities) if identity != "absent"]
        values = {}
        accepted_record = None
        if roots:
            for attempt in range(1, MAX_DU_ATTEMPTS + 1):
                for path, identity in zip((TARGET, REGISTRY), identities):
                    resolver_root_state(path, identity == "absent", identity)
                _unused, record = run_measurement("resolver-du", ("du", "-sk", *map(str, roots)),
                                                  attempt, end, original, args.sample_id)
                if record["exit_code"] == 0:
                    try:
                        numbers = parse_resolver_du(base64.b64decode(record["stdout_b64"], validate=True), roots)
                    except MeasurementError as error:
                        record["validation"] = str(error)
                    else:
                        values = dict(zip(roots, numbers))
                        record.update(accepted=True, validation="valid_fixed_roots")
                        accepted_record = record
                write_json_exclusive(directory, args.sample_id, "resolver-du", attempt, record)
                require_within_deadlines(end, original)
                if accepted_record:
                    break
            if accepted_record is None:
                raise MeasurementError("combined resolver du failed")
        for kind, path, identity in zip(("du", "registry-du"), (TARGET, REGISTRY), identities):
            if identity == "absent":
                now = time.monotonic()
                record = dict(sample_id=args.sample_id, kind=kind, attempt=0,
                              started_monotonic=now, ended_monotonic=now, accepted=True,
                              status="not_run_initial_target_absent", validation="explicit_initial_zero",
                              target_state="initial_absent")
                values[path] = 0
            else:
                record = dict(accepted_record, kind=kind)
            write_json_exclusive(directory, args.sample_id, kind, 0, record)
        free, record = run_measurement("df", ("df", "-k", "."), 1, end, original, args.sample_id)
        write_json_exclusive(directory, args.sample_id, "df", 1, record)
        if free is None or record["exit_code"] != 0:
            raise MeasurementError("resolver df failed")
        for path, identity in zip((TARGET, REGISTRY), identities):
            resolver_root_state(path, identity == "absent", identity)
        require_within_deadlines(end, original)
        print(json.dumps(dict(sample_id=args.sample_id, target_kib=values[TARGET], free_kib=free,
                              target_identity=identities[0], registry_kib=values[REGISTRY],
                              registry_identity=identities[1]), sort_keys=True))
        return 0
    except (MeasurementError, OSError, ValueError) as error:
        return emit_error(str(error))


def main(argv: Sequence[str] | None = None) -> int:
    trace_phase("main-after-import")
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="operation", required=True)
    deadline_parser = subparsers.add_parser("deadline")
    deadline_parser.add_argument("--seconds", type=float, default=600.0)
    remaining_parser = subparsers.add_parser("remaining")
    remaining_parser.add_argument("--deadline", required=True)
    remaining_parser.add_argument("--maximum", required=True, type=float)
    init_parser = subparsers.add_parser("target-init")
    init_parser.add_argument("--deadline", required=True)
    init_parser.add_argument("--initial-identity", required=True)
    sample_parser = subparsers.add_parser("sample")
    sample_parser.add_argument("--deadline", required=True)
    sample_parser.add_argument("--output-dir", required=True)
    sample_parser.add_argument("--sample-id", required=True)
    sample_parser.add_argument("--initial", action="store_true")
    sample_parser.add_argument("--expected-identity")
    resolver_parser = subparsers.add_parser("resolver-sample")
    resolver_parser.add_argument("--deadline", required=True)
    resolver_parser.add_argument("--output-dir", required=True)
    resolver_parser.add_argument("--sample-id", required=True)
    resolver_parser.add_argument("--initial", action="store_true")
    resolver_parser.add_argument("--expected-identity")
    resolver_parser.add_argument("--expected-registry-identity")
    resolver_init_parser = subparsers.add_parser("resolver-init")
    resolver_init_parser.add_argument("--deadline", required=True)
    resolver_init_parser.add_argument("--initial-identity", required=True)
    resolver_init_parser.add_argument("--initial-registry-identity", required=True)
    args = parser.parse_args(argv)
    trace_phase("argparse-returned")
    if args.operation == "resolver-sample":
        return resolver_sample(args)
    if args.operation == "resolver-init":
        try:
            return resolver_init(args)
        except (MeasurementError, OSError, ValueError) as error:
            return emit_error(str(error))
    if args.operation == "deadline":
        if not math.isfinite(args.seconds) or args.seconds != 600.0:
            return emit_error("deadline duration is fixed at 600 seconds")
        print(f"{time.monotonic() + 600.0:.9f}")
        return 0
    if args.operation == "remaining":
        try:
            trace_phase("remaining-entry")
            return remaining(args)
        except MeasurementError as exc:
            return emit_error(str(exc))
    if args.operation == "target-init":
        try:
            return initialize_target(args)
        except (MeasurementError, OSError, ValueError) as exc:
            return emit_error(str(exc))
    return sample(args)


if __name__ == "__main__":
    trace_phase("main-entry")
    raise SystemExit(main())
