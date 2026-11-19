"""Fixed commands and exclusive raw process evidence."""

from pathlib import Path
import subprocess

from .contract import NATIVE, require
from .source import digest
from .native_cases import APP_ID
from .target_metadata import COMMAND as METADATA


def test_command(scope, jobs):
    scopes = {
        "all": ["--workspace", "--all-targets"],
        "coverage": ["--workspace"],
        "doc": ["--workspace", "--doc"],
        "host": ["-p", "kle-storybook-host", "--lib"],
        "root": ["-p", "kle-storybook", "--test", "workspace_projection_candidate"],
        "app": ["-p", "kle-storybook", "--bin", "kle-storybook"],
    }
    return ["cargo", "test", *scopes[scope], "--all-features", "--locked", "--jobs", str(jobs)]


def listing(scope, jobs):
    return test_command(scope, jobs) + ["--", "--list", "--format", "pretty", "--color", "never"]


def execution(scope, jobs, *, native=False):
    args = test_command(scope, jobs)
    if native:
        return args + [APP_ID if scope == "app" else NATIVE, "--", "--exact", "--test-threads=1", "--format", "pretty",
                       "--color", "never"]
    filters = [] if scope == "doc" else ["--skip", NATIVE, "--skip", APP_ID]
    return args + ["--", *filters, f"--test-threads={jobs}", "--format", "pretty", "--color", "never"]


def coverage(jobs, threshold):
    require(type(threshold) is int and 64 <= threshold <= 100, "coverage must retain >=64")
    return ["cargo", "llvm-cov", "--workspace", "--all-features", "--locked", "--summary-only",
            "--fail-under-lines", str(threshold), "--jobs", str(jobs), "--", "--skip", NATIVE, "--skip", APP_ID,
            f"--test-threads={jobs}", "--format", "pretty", "--color", "never"]


def plan(mode, jobs, threshold=64):
    units = ("python-units", ["python3", "-m", "unittest", "discover", "-s", "scripts/testing",
                              "-p", "test_d2_native*.py", "-v"])
    prefix = [units, ("target-metadata", list(METADATA))]
    if mode == "native":
        return prefix + [("host-list", listing("host", jobs)), ("root-list", listing("root", jobs)),
                ("app-list", listing("app", jobs)),
                ("host", execution("host", jobs)), ("root", execution("root", jobs)),
                ("app", execution("app", jobs)), ("native", execution("root", jobs, native=True)),
                ("native-app", execution("app", jobs, native=True))]
    if mode == "base-tests":
        return prefix + [("all-list", listing("all", jobs)), ("all", execution("all", jobs)),
                ("doc-list", listing("doc", jobs)), ("doc", execution("doc", jobs))]
    if mode == "coverage":
        return prefix + [("coverage-list", listing("coverage", jobs)), ("coverage", coverage(jobs, threshold))]
    raise ValueError("unsupported command plan")


def run(root, directory, label, args, environment):
    require(not any(label == part for part in (".", "..")), "invalid raw label")
    path = directory / "raw" / (label + ".log")
    env = dict(environment, CARGO_TERM_COLOR="never", PYTHONDONTWRITEBYTECODE="1")
    for name in ("RUST_TEST_NOCAPTURE", "RUST_TEST_FORMAT", "RUST_TEST_SHUFFLE",
                 "RUST_TEST_SHUFFLE_SEED"):
        env.pop(name, None)
    # Cargoの実exitを直接回収し、pipeや要約wrapperを成功判定に入れない。
    with path.open("xb") as stream:
        process = subprocess.run(args, cwd=root, env=env, stdout=stream,
                                 stderr=subprocess.STDOUT, check=False)
    raw = path.read_bytes()
    return {"label": label, "argv": args, "exit_code": process.returncode,
            "raw_path": "raw/" + path.name, "raw_sha256": digest(raw)}, raw


def raw_for(directory, record):
    path = Path(record["raw_path"])
    require(path.parts == ("raw", record["label"] + ".log"), "unsafe raw receipt path")
    require(not (directory / "raw").is_symlink() and not (directory / path).is_symlink(),
            "symlink raw evidence")
    raw = (directory / path).read_bytes()
    require(digest(raw) == record["raw_sha256"], "raw evidence hash mismatch")
    return raw
