"""Bind an authenticated native IME job receipt to its exact ZIP members."""

from d2_native.artifacts import archive_files
from d2_native.contract import positive, require, strict_json
from d2_native.shapes import sha
from d2_native.source import digest, packed
from native_ime_runner_admission import PLATFORMS

ARCHIVE_LIMIT = 64 * 1024 * 1024
MEMBER_LIMIT = 16 * 1024 * 1024
MEMBERS = {
    "os_transcript_sha256": "os-transcript.json",
    "window_observation_sha256": "window-observation.json",
    "kuc_artifact_sha256": "native-ime-evidence-artifact.json",
    "kuc_expectations_sha256": "native-ime-verification-expectations.json",
    "png_sha256": "native-frame.png",
    "manifest_sha256": "native-frame.manifest.json",
}


def artifact_name(run_id, attempt, platform):
    require(platform in PLATFORMS, "invalid native IME artifact platform")
    return f"kle-native-ime-{positive(run_id)}-{positive(attempt)}-{platform}"


def artifact_for(artifacts, name, logged_id, run_id, trigger_sha):
    require(type(artifacts) is list and all(type(item) is dict for item in artifacts),
            "invalid native IME artifact inventory")
    matches = [item for item in artifacts if item.get("name") == name]
    require(len(matches) == 1, "missing or duplicate native IME artifact")
    artifact = matches[0]
    require(positive(artifact.get("id")) == positive(logged_id)
            and artifact.get("expired") is False
            and positive(artifact.get("size_in_bytes")) <= ARCHIVE_LIMIT,
            "native IME upload ID, size, or expiry mismatch")
    run = artifact.get("workflow_run")
    require(type(run) is dict and positive(run.get("id")) == positive(run_id)
            and run.get("head_sha") == sha(trigger_sha), "native IME artifact run mismatch")
    checksum = artifact.get("digest")
    require(type(checksum) is str and checksum.startswith("sha256:"), "missing GitHub ZIP digest")
    sha(checksum[7:], 64)
    return artifact


def _runner_name(value):
    require(type(value) is str and value and value == value.strip() and value.isprintable(),
            "invalid native IME runner name")
    return value


def _bind_runner(files, runner_name):
    runner_name = _runner_name(runner_name)
    artifact = strict_json(files[MEMBERS["kuc_artifact_sha256"]])
    expectations = strict_json(files[MEMBERS["kuc_expectations_sha256"]])
    require(type(artifact) is dict and type(artifact.get("run")) is dict
            and type(expectations) is dict, "malformed native IME KUC JSON")
    artifact_runner = _runner_name(artifact["run"].get("runner_id"))
    expected_runner = _runner_name(expectations.get("runner_id"))
    require(artifact_runner == runner_name and expected_runner == runner_name,
            "native IME runner name mismatch")


def platform_record(raw_zip, artifact, marker, *, platform, checkout_sha, run_id, attempt,
                    runner_name):
    require(platform in PLATFORMS, "invalid native IME artifact platform")
    require(len(raw_zip) == positive(artifact.get("size_in_bytes")) <= ARCHIVE_LIMIT,
            "native IME ZIP size differs from GitHub metadata")
    files = archive_files(raw_zip, artifact, directories=())
    require(set(files) == set(MEMBERS.values()) and all(
        0 < len(content) <= MEMBER_LIMIT for content in files.values()),
        "native IME artifact member set/size mismatch")
    digests = {key: digest(files[name]) for key, name in MEMBERS.items()}
    expected = packed(dict(schema="kle-native-ime-platform-provenance-v1", platform=platform,
                           checkout_sha=sha(checkout_sha), run_id=str(positive(run_id)),
                           attempt=str(positive(attempt)), files=digests)).decode("ascii")
    require(marker == expected, "native IME ZIP does not match official job provenance")
    _bind_runner(files, runner_name)
    return files, digests
