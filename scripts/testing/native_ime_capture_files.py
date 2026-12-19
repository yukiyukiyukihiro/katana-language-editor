"""Validate and join the six files produced by a native IME capture."""

import shutil
from pathlib import Path

from d2_native.contract import require, strict_json
from native_ime_artifact_proof import MEMBER_LIMIT, MEMBERS


APP_FILES = frozenset((MEMBERS["window_observation_sha256"], MEMBERS["png_sha256"],
                       MEMBERS["manifest_sha256"]))
DRIVER_FILES = frozenset((MEMBERS["os_transcript_sha256"], MEMBERS["kuc_artifact_sha256"],
                          MEMBERS["kuc_expectations_sha256"]))
IDENTITY_KEYS = frozenset(("platform", "checkout_sha", "run_id", "attempt"))


def _directory(path, expected):
    path = Path(path)
    require(not path.is_symlink() and path.is_dir(), "capture source is not a regular directory")
    entries = {entry.name: entry for entry in path.iterdir()}
    require(set(entries) == expected, "capture directory has missing or extra files")
    for entry in entries.values():
        require(not entry.is_symlink() and entry.is_file(), "capture member is not a regular file")
    return path


def _read(path):
    with path.open("rb") as stream:
        data = stream.read(MEMBER_LIMIT + 1)
    require(0 < len(data) <= MEMBER_LIMIT, "capture member has invalid size")
    return data


def _identity(value):
    require(type(value) is dict and set(value) == IDENTITY_KEYS, "invalid capture identity")
    require(all(type(item) is str for item in value.values()), "capture identity values must be strings")


def _json(data):
    value = strict_json(data)
    require(type(value) is dict, "capture JSON must be an object")
    return value


def _validate(app, driver, identity, pid, challenge):
    window = _json(app[MEMBERS["window_observation_sha256"]])
    transcript = _json(driver[MEMBERS["os_transcript_sha256"]])
    require(window.get("schema") == "kle-native-window-observation-v1",
            "invalid native window observation schema")
    require(type(window.get("platform")) is str and window["platform"] == identity["platform"],
            "native window platform mismatch")
    require(type(window.get("process_id")) is int and type(pid) is int and pid > 0
            and window["process_id"] == pid, "native window process mismatch")
    require(type(window.get("launch_challenge")) is str
            and window["launch_challenge"] == challenge, "native window challenge mismatch")
    require(type(transcript.get("platform")) is str
            and transcript.get("platform") == identity["platform"], "transcript platform mismatch")
    for key in ("checkout_sha", "run_id", "attempt"):
        require(type(transcript.get(key)) is str and transcript[key] == identity[key],
                "transcript identity mismatch")
    require(type(transcript.get("observed_app_pid")) is int
            and transcript["observed_app_pid"] == pid, "transcript process mismatch")
    require(type(transcript.get("launch_challenge")) is str
            and transcript["launch_challenge"] == challenge, "transcript challenge mismatch")
    require(transcript.get("input_origins") == ["os-native"], "invalid transcript input origin")


def assemble(app_dir, driver_dir, output, *, identity, pid, challenge):
    """Validate capture inputs and copy them into a new output directory."""
    _identity(identity)
    require(type(pid) is int and pid > 0, "pid must be a positive integer")
    require(type(challenge) is str and challenge, "challenge must be a non-empty string")
    app = _directory(app_dir, APP_FILES)
    driver = _directory(driver_dir, DRIVER_FILES)
    app_bytes = {name: _read(app / name) for name in APP_FILES}
    driver_bytes = {name: _read(driver / name) for name in DRIVER_FILES}
    _validate(app_bytes, driver_bytes, identity, pid, challenge)
    output = Path(output)
    require(not output.exists() and not output.is_symlink(), "output directory already exists")
    created = False
    try:
        output.mkdir()
        created = True
        for name, data in (app_bytes | driver_bytes).items():
            with (output / name).open("xb") as stream:
                stream.write(data)
    except BaseException:
        if created:
            shutil.rmtree(output)
        raise
