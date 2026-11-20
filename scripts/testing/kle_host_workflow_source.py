"""Authenticate raw reviewed ZIP bytes before any host selector or capture."""

import io
import os
import re
import stat
import zipfile

import host_effect_github
import kle_host_workflow_inputs as inputs
from d2_native.contract import decimal, positive, require
from d2_native.github_io import API, api

MAX_TRANSFER_BYTES = 64 * 1024 * 1024
MAX_EXPANDED_BYTES = 256 * 1024 * 1024


def source_zip(raw, expected_digest, checked_mapping):
    require(0 < len(raw) <= MAX_TRANSFER_BYTES, "invalid reviewed raw ZIP size")
    require(inputs.digest(raw) == expected_digest, "reviewed raw ZIP digest mismatch")
    files = {}
    expanded = 0
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        members = archive.infolist()
        for member in members:
            require(member.filename in inputs.REVIEWED_MEMBERS and
                    member.filename not in files and not member.is_dir() and
                    stat.S_IFMT(member.external_attr >> 16) in (0, stat.S_IFREG),
                    "unexpected/duplicate/directory/linked reviewed ZIP member")
            require(member.file_size >= 0 and
                    expanded + member.file_size <= MAX_EXPANDED_BYTES,
                    "reviewed ZIP expanded size exceeds limit")
            with archive.open(member, "r") as stream:
                chunks = []
                member_bytes = 0
                while True:
                    chunk = stream.read(min(1024 * 1024, MAX_EXPANDED_BYTES - expanded - member_bytes + 1))
                    if not chunk:
                        break
                    member_bytes += len(chunk)
                    require(expanded + member_bytes <= MAX_EXPANDED_BYTES,
                            "reviewed ZIP expanded size exceeds limit")
                    chunks.append(chunk)
            require(member_bytes == member.file_size, "reviewed ZIP member size mismatch")
            expanded += member_bytes
            files[member.filename] = b"".join(chunks)
    inputs.validate_reviewed_files(files, checked_mapping)
    return files


def checked_metadata(item, artifact_id, run_id, candidate, attempt, digest):
    name = f"source-closure-reviewed-mapping-{run_id}-{attempt}"
    require(type(item) is dict and positive(item.get("id")) == artifact_id and
            item.get("name") == name and item.get("expired") is False and
            positive(item.get("size_in_bytes")) <= MAX_TRANSFER_BYTES,
            "reviewed source artifact identity/size/expiry mismatch")
    run = item.get("workflow_run", {})
    require(positive(run.get("id")) == run_id and run.get("head_sha") == candidate,
            "reviewed source artifact run/candidate mismatch")
    require(item.get("digest") == digest, "reviewed source artifact digest differs from source output")
    return item


def download_from_outputs(run_id, attempt, candidate):
    env = os.environ
    require(env.get("GITHUB_ACTIONS") == "true" and env.get("GITHUB_REPOSITORY") == host_effect_github.REPO,
            "producer requires the actual KLE GitHub environment")
    require(env.get("GITHUB_SHA") == candidate and env.get("KLE_SOURCE_CANDIDATE") == candidate and
            decimal(env.get("KLE_SOURCE_RUN_ID")) == run_id and
            decimal(env.get("KLE_SOURCE_ATTEMPT")) == attempt,
            "reviewed source output run/attempt/candidate mismatch")
    artifact_id = decimal(env.get("KLE_SOURCE_ARTIFACT_ID"))
    digest = env.get("KLE_SOURCE_ARTIFACT_DIGEST")
    require(type(digest) is str and re.fullmatch("sha256:[0-9a-f]{64}", digest) is not None,
            "invalid reviewed source output ZIP digest")
    item = api(f"{API}/artifacts/{artifact_id}")
    checked_metadata(item, artifact_id, run_id, candidate, attempt, digest)
    raw = api(f"{API}/artifacts/{artifact_id}/zip", binary=True,
              max_bytes=MAX_TRANSFER_BYTES)
    return source_zip(raw, digest, inputs.checked_in_mapping())
