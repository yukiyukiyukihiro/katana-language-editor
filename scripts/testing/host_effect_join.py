"""Join authenticated hosted host-effect evidence to immutable KLE inputs.

Runtime API: verify_all(run_id, attempt, candidate_sha, source_args) returns the
three Rust diagnostic results. source_args is a sequence of --input,
--source-closure, --branches and --mapping option/value pairs. The fixed,
locked Cargo CLI is never injectable. Success validates provenance plus a
diagnostic binding; it does not attest native input or release readiness.
"""

import json
import subprocess
import tempfile
from pathlib import Path, PurePosixPath

import host_effect_github


ROOT = Path(__file__).resolve().parents[2]
PROFILES = {"macos": "macos-latest", "windows": "windows-latest", "linux": "ubuntu-latest"}
FIXED = {"host-effect-plan.json", "host-effect.json", "evidence/functional-stage-index.json",
         "evidence/functional-source-binding.json", "evidence/workspace-before.json",
         "evidence/workspace-after.json", "evidence/workspace-effect.json"}
SOURCE_OPTIONS = ("--input", "--source-closure", "--branches", "--mapping")


def validate_archive_shape(files):
    """Validate exact archive paths and the supported deferred-collapse index."""
    if type(files) is not dict or any(type(k) is not str or type(v) is not bytes or not v
                                      for k, v in files.items()):
        raise ValueError("authenticated archive files must map paths to nonempty bytes")
    for name in files:
        path = PurePosixPath(name)
        if path.is_absolute() or ".." in path.parts or "\\" in name or path.as_posix() != name:
            raise ValueError("unsafe host-effect archive path")
        if name not in FIXED and not (name.startswith("evidence/") and
                                      name.split("/", 1)[1].endswith((".png", ".json")) and
                                      len(path.parts) == 2):
            raise ValueError(f"unexpected host-effect archive member: {name}")
    if not FIXED.issubset(files):
        raise ValueError("host-effect archive is missing required evidence")
    try:
        index = json.loads(files["evidence/functional-stage-index.json"])
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ValueError("invalid functional stage index") from exc
    if (type(index) is not dict or index.get("schema") not in {
            "kle.functional-deferred-tab-index.v1", "kle.functional-deferred-tab-index.v2",
            "kle.functional-deferred-tab-index.v3", "kle.functional-deferred-tab-index.v4",
            "kle.functional-deferred-tab-index.v5"} or
            index.get("input_origin") != "synthetic_raw_input"):
        raise ValueError("functional evidence is not a supported deferred-stage input")
    stage_ids = [index.get(key) for key in ("input_stage", "applied_stage", "settled_stage")]
    if any(type(value) is not str or not value or "/" in value or "\\" in value for value in stage_ids) or len(set(stage_ids)) != 3:
        raise ValueError("functional stage index has invalid stage IDs")
    required = {f"evidence/{stage}.{suffix}" for stage in stage_ids
                for suffix in ("png", "forwarding.json", "manifest.json")}
    if not required.issubset(files):
        raise ValueError("functional archive lacks indexed stage artifacts")
    if set(files) != FIXED | required:
        raise ValueError("host-effect archive member set is not exact")


def _command(run_id, profile_id, source_args):
    if profile_id not in PROFILES.values():
        raise ValueError("unsupported runner profile")
    args = list(source_args)
    if len(args) != len(SOURCE_OPTIONS) * 2 or any(
            args[position] != option or type(args[position + 1]) is not str or not args[position + 1]
            for position, option in zip(range(0, len(args), 2), SOURCE_OPTIONS)):
        raise ValueError("source_args must contain the four immutable input options in fixed order")
    return ["cargo", "run", "--locked", "-p", "katana-parity-check", "--",
            "source-closure", "validate-host-effect-binding", *args,
            "--artifact-dir", "{artifact_dir}", "--plan", "{plan}", "--record", "{record}",
            "--run-id", str(run_id), "--profile-id", profile_id]


def verify_all(run_id, attempt, candidate_sha, source_args):
    """Authenticate GitHub artifacts and run the fixed Rust binding diagnostic."""
    authenticated = host_effect_github.verify_all(run_id, attempt, candidate_sha)
    if type(authenticated) is not dict or set(authenticated) != {"linux", "macos", "windows"}:
        raise ValueError("authenticated host-effect profile set mismatch")
    results = {}
    for key, profile_id in PROFILES.items():
        record = authenticated[key]
        if (type(record) is not dict or record.get("run_id") != run_id or
                record.get("run_attempt") != attempt or record.get("candidate_sha") != candidate_sha or
                record.get("runner_profile") != key):
            raise ValueError("authenticated host-effect identity mismatch")
        files = record.get("files")
        validate_archive_shape(files)
        command = _command(run_id, profile_id, source_args)
        with tempfile.TemporaryDirectory(prefix="kle-host-effect-join-") as temp:
            root = Path(temp)
            for relative, content in files.items():
                destination = root / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes(content)
            actual = [str(root / "evidence") if value == "{artifact_dir}"
                      else str(root / "host-effect-plan.json") if value == "{plan}"
                      else str(root / "host-effect.json") if value == "{record}"
                      else value for value in command]
            subprocess.run(actual, cwd=ROOT, check=True)
        results[key] = {"profile_id": profile_id, "diagnostic": "passed",
                        "provenance": "authenticated-github-archive"}
    return results
