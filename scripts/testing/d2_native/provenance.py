"""Independent current-checkout record construction, without remote or clipboard IO."""

import os
from pathlib import Path

from .contract import REPO, decimal, keys, positive, require, strict_json
from .events import project, validate_snapshot
from .shapes import sha, source_manifest
from .source import digest, head, packed, snapshot

SCHEMA = "kle.d2.checkout-provenance.v2"
MARKER = "KLE_D2_CHECKOUT_PROVENANCE_V2="
FIELDS = {"schema", "repo", "run_id", "run_attempt", "checkout_sha", "github_sha", "source_sha256",
          "event_name", "event_ref", "event_action", "event_snapshot", "event_raw_sha256"}


def validate(value):
    keys(value, FIELDS)
    require(value["schema"] == SCHEMA and value["repo"] == REPO, "invalid provenance identity")
    positive(value["run_id"])
    positive(value["run_attempt"])
    sha(value["checkout_sha"])
    sha(value["github_sha"])
    sha(value["source_sha256"], 64)
    sha(value["event_raw_sha256"], 64)
    require(value["checkout_sha"] == value["github_sha"], "checkout/github SHA mismatch")
    validate_snapshot(value["event_name"], value["event_action"], value["event_snapshot"], value["checkout_sha"])
    require(value["event_ref"] == value["event_snapshot"]["ref"], "core/details ref mismatch")
    return value


def reconstruct(env, checkout, sources, event_bytes):
    require(env.get("GITHUB_ACTIONS") == "true" and env.get("GITHUB_REPOSITORY") == REPO,
            "provenance requires current GitHub repository")
    require(env.get("GITHUB_SHA") == checkout, "current checkout/GITHUB_SHA mismatch")
    source_manifest(sources)
    name, action, event = project(strict_json(event_bytes), env, checkout)
    value = dict(schema=SCHEMA, repo=REPO, run_id=decimal(env.get("GITHUB_RUN_ID")),
                 run_attempt=decimal(env.get("GITHUB_RUN_ATTEMPT")), checkout_sha=checkout,
                 github_sha=checkout, source_sha256=digest(packed(sources)), event_name=name,
                 event_ref=env.get("GITHUB_REF"), event_action=action, event_snapshot=event,
                 event_raw_sha256=digest(event_bytes))
    return validate(value)


def current(root, env, checkout, sources):
    path = Path(env.get("GITHUB_EVENT_PATH", ""))
    require(path.is_absolute() and path.resolve(strict=True) == path and path.is_file()
            and not path.is_symlink() and path.stat().st_size <= 16 * 1024 * 1024, "unsafe event file")
    return reconstruct(env, checkout, sources, path.read_bytes())


def emit(root):
    checkout, sources = head(root), snapshot(root)
    value = current(root, dict(os.environ), checkout, sources)
    require(head(root) == checkout and snapshot(root) == sources, "source changed during provenance")
    print(MARKER + packed(value).decode("ascii"))
