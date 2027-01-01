"""Launch the real KLE window and a separately provisioned native IME driver."""

import argparse
from contextlib import nullcontext
import hashlib
import os
from pathlib import Path
import platform
import secrets
import signal
import stat
import subprocess
import sys
import tempfile
import time

from d2_native.contract import REPO, decimal, require
from d2_native.shapes import sha
from d2_native.source import head
from native_ime_capture_files import assemble

ROOT = Path(__file__).resolve().parents[2]
CAPTURE_TIMEOUT = 90
CAPTURE_CHECK_INTERVAL = 0.05
PROCESS_REAP_TIMEOUT = 5
DRIVER_LIMIT = 128 * 1024 * 1024
OS_IDENTITIES = {"Darwin": ("macos", "macOS"), "Linux": ("linux", "Linux"),
                 "Windows": ("windows", "Windows")}


def qualified_identity(environment, system, checkout_sha):
    require(system in OS_IDENTITIES, "unsupported native IME host OS")
    profile, runner_os = OS_IDENTITIES[system]
    exact = {"GITHUB_ACTIONS": "true", "GITHUB_REPOSITORY": REPO,
             "GITHUB_SHA": sha(checkout_sha), "RUNNER_ENVIRONMENT": "self-hosted",
             "RUNNER_OS": runner_os}
    require(all(environment.get(key) == value for key, value in exact.items()),
            "native IME capture requires the dedicated GitHub host and exact checkout")
    return dict(platform=profile, checkout_sha=checkout_sha,
                run_id=str(decimal(environment.get("GITHUB_RUN_ID"))),
                attempt=str(decimal(environment.get("GITHUB_RUN_ATTEMPT"))))


def validate_driver(source, expected_digest, *, destination=None):
    require(source.is_absolute() and source == source.resolve(strict=True),
            "native IME driver must be a canonical absolute path")
    require(stat.S_ISREG(source.stat().st_mode), "native IME driver must be an absolute regular file")
    sha(expected_digest, 64)
    digest, size = hashlib.sha256(), 0
    target = destination.open("xb") if destination is not None else nullcontext()
    with target as snapshot, source.open("rb") as stream:
        require(stat.S_ISREG(os.fstat(stream.fileno()).st_mode), "native IME driver must be a regular file")
        while chunk := stream.read(1024 * 1024):
            size += len(chunk)
            require(size <= DRIVER_LIMIT, "native IME driver exceeds the size limit")
            digest.update(chunk)
            if snapshot is not None:
                snapshot.write(chunk)
    require(size > 0 and digest.hexdigest() == expected_digest, "native IME driver digest mismatch")


def snapshot_driver(source, expected_digest, destination):
    validate_driver(source, expected_digest, destination=destination)
    destination.chmod(0o700)
    return destination


def _without_tokens(environment):
    return {key: value for key, value in environment.items()
            if key not in {"GH_TOKEN", "GITHUB_TOKEN", "ACTIONS_RUNTIME_TOKEN", "CARGO_REGISTRY_TOKEN"}}


def _wait_capture_success(children, deadline):
    while True:
        pending = []
        for process, label in children:
            status = process.poll()
            if status is None:
                pending.append(process)
            else:
                require(status == 0, f"native IME {label} did not exit successfully")
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("native IME capture deadline exceeded")
        if not pending:
            return
        # WHY: 片方の待機中も、もう片方の異常終了を同じ期限内に回収する。
        try:
            pending[0].wait(timeout=min(remaining, CAPTURE_CHECK_INTERVAL))
        except subprocess.TimeoutExpired:
            continue


def _reap(process):
    if process is not None:
        if process.poll() is None:
            try:
                process.kill()
            except ProcessLookupError:
                pass
        process.wait(timeout=PROCESS_REAP_TIMEOUT)


def _driver_command(driver, app_pid, identity, challenge, observation, output):
    return [str(driver), "--app-pid", str(app_pid), "--platform", identity["platform"],
            "--checkout-sha", identity["checkout_sha"], "--run-id", identity["run_id"],
            "--attempt", identity["attempt"], "--challenge", challenge,
            "--observation-dir", str(observation), "--output-dir", str(output)]


def _capture(app, driver, work, output, identity, environment):
    workspace, observation, driver_output = (work / name for name in ("workspace", "app", "driver"))
    workspace.mkdir()
    (workspace / "document.md").write_bytes("\u2606".encode())
    driver_output.mkdir()
    challenge = secrets.token_hex(32)
    env = _without_tokens(environment)
    app_env = dict(env, KLE_STORYBOOK_NATIVE_IME_CAPTURE_DIR=str(observation),
                   KLE_STORYBOOK_NATIVE_IME_CHALLENGE=challenge)
    deadline = time.monotonic() + CAPTURE_TIMEOUT
    app_child = driver_child = None
    try:
        app_child = subprocess.Popen([str(app), "--interactive", "--workspace-path", str(workspace)],
                                     cwd=work, env=app_env, stdin=subprocess.DEVNULL)
        driver_child = subprocess.Popen(_driver_command(driver, app_child.pid, identity, challenge,
                                                        observation, driver_output),
                                        cwd=work, env=env, stdin=subprocess.DEVNULL)
        _wait_capture_success(((driver_child, "driver"), (app_child, "Storybook")), deadline)
    finally:
        try:
            _reap(driver_child)
        finally:
            _reap(app_child)
    assemble(observation, driver_output, output, identity=identity,
             pid=app_child.pid, challenge=challenge)


def capture(app, output, environment):
    identity = qualified_identity(environment, platform.system(), head(ROOT))
    runner_temp = Path(environment["RUNNER_TEMP"]).resolve(strict=True)
    require(output.is_absolute() and output.parent.resolve(strict=True) == runner_temp,
            "native IME output must be a new child of runner temp")
    require(not output.exists() and not output.is_symlink(), "native IME output already exists")
    app = app.resolve(strict=True)
    require(app.is_file() and app.is_relative_to(ROOT), "Storybook must be built in this checkout")
    driver_source = Path(environment["KLE_NATIVE_IME_DRIVER"])
    with tempfile.TemporaryDirectory(prefix="kle-native-ime-capture-", dir=runner_temp) as directory:
        temporary = Path(directory)
        suffix = ".exe" if identity["platform"] == "windows" else ""
        driver = snapshot_driver(driver_source, environment["KLE_NATIVE_IME_DRIVER_SHA256"],
                                 temporary / ("native-ime-driver" + suffix))
        _capture(app, driver, temporary, output, identity, environment)


def check_driver(environment):
    qualified_identity(environment, platform.system(), head(ROOT))
    validate_driver(Path(environment["KLE_NATIVE_IME_DRIVER"]),
                    environment["KLE_NATIVE_IME_DRIVER_SHA256"])


def _interrupted(_number, _frame):
    raise KeyboardInterrupt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--check-driver", action="store_true")
    args = parser.parse_args()
    if args.check_driver and (args.app is not None or args.output is not None):
        parser.error("--check-driver is incompatible with --app and --output")
    if not args.check_driver and (args.app is None or args.output is None):
        parser.error("--app and --output are required unless --check-driver is used")
    signal.signal(signal.SIGTERM, _interrupted)
    try:
        if args.check_driver:
            check_driver(os.environ)
        else:
            capture(args.app, args.output, os.environ)
    except (OSError, subprocess.SubprocessError, KeyError, ValueError, KeyboardInterrupt) as error:
        print(f"native IME capture failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
