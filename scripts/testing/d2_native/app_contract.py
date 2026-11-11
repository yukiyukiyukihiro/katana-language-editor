"""Strict frozen Rust A grant/child interface; these assertions are not OS proof."""

import re
from pathlib import PurePosixPath

from .contract import keys, positive, require, strict_json
from .native_cases import APP_ID
from .image_contract import images

ENVELOPE = ("schema", "test_id", "checkout_sha", "run_id", "run_attempt", "session_token",
            "round_count", "summary", "frames", "images")
SUMMARY = ("bootstrap_deliveries", "delivered_count", "delivered_tail", "sink_bytes",
           "claimed_frames", "rendered_frames", "pending_samples")
COPY = ("ticket", "passes", "root_identity", "presentation_revision", "state_revision",
        "binding_epoch", "consumed_once", "event_cardinality")
CHECKS = ("sentinel_verified", "copy_verified", "state_unchanged", "filesystem_unchanged")


def uint(value):
    require(type(value) is int and 0 <= value <= 18446744073709551615, "invalid Rust uint")
    return value


def identity(value, sha, run_id, attempt, token):
    require(type(sha) is str and re.fullmatch(r"[a-f0-9]{40}", sha), "invalid checkout SHA")
    positive(run_id)
    positive(attempt)
    require(type(token) is str and re.fullmatch(r"[A-Za-z0-9_-]+", token), "invalid session token")
    for key, expected in dict(checkout_sha=sha, run_id=run_id, run_attempt=attempt,
                              session_token=token, test_id=APP_ID).items():
        require(type(value[key]) is type(expected) and value[key] == expected, "A identity mismatch")


def grant(value, sha, run_id, attempt, token, runner_temp):
    keys(value, ("schema", "session_token", "checkout_sha", "run_id", "run_attempt", "test_id", "receipt_path"))
    identity(value, sha, run_id, attempt, token)
    root = PurePosixPath(runner_temp)
    require(root.is_absolute() and ".." not in root.parts and str(root) == runner_temp,
            "invalid canonical RUNNER_TEMP syntax")
    require(value["schema"] == "kle.d3.app-native-copy.lock.v1" and
            value["receipt_path"] == str(root / token / "frames.json"), "invalid A grant")
    return value


def parse_grant(raw, sha, run_id, attempt, token, runner_temp):
    require(type(raw) is bytes and 0 < len(raw) <= 8192, "A grant byte limit")
    return grant(strict_json(raw), sha, run_id, attempt, token, runner_temp)


def frame(value, index, previous):
    keys(value, ("frame_index", "selection_frame", "copy", "selection", "delivery", "checks"))
    require(uint(value["frame_index"]) == index, "round order mismatch")
    copy = value["copy"]
    keys(copy, COPY)
    for key in set(COPY) - {"root_identity", "consumed_once"}:
        uint(copy[key])
    require(type(copy["root_identity"]) is str and copy["root_identity"], "empty root identity")
    require(copy["consumed_once"] is True and copy["passes"] > 0 and copy["event_cardinality"] > 0,
            "unconsumed or empty Copy")
    require(uint(value["selection_frame"]) < copy["ticket"], "selection must precede Copy")
    selection(value["selection"], index)
    delivery(value["delivery"], previous["delivery"] if previous else None)
    keys(value["checks"], CHECKS)
    require(all(flag is True for flag in value["checks"].values()), "false Copy check")
    if previous:
        require(previous["copy"]["ticket"] < value["selection_frame"], "replayed frame")
        require(all(copy[k] == previous["copy"][k] for k in ("root_identity", "binding_epoch")),
                "changed root/binding")


def selection(value, index):
    keys(value, ("anchor", "focus", "text"))
    expected = (0, 3, "abc") if index % 2 == 0 else (3, 2, "c")
    require((uint(value["anchor"]), uint(value["focus"]), value["text"]) == expected,
            "wrong actual document selection")


def delivery(value, previous):
    keys(value, ("applied", "delivered_before", "delivered_after", "sink_before", "sink_after"))
    for number in value.values():
        uint(number)
    require(value["applied"] == 1 and value["delivered_after"] == value["delivered_before"] + 1 and
            value["sink_after"] > value["sink_before"], "Copy consumer delivery mismatch")
    if previous:
        require(value["delivered_before"] > previous["delivered_after"] and
                value["sink_before"] > previous["sink_after"], "selection/File progress missing")


def summary(value, frames):
    keys(value, SUMMARY)
    for number in value.values():
        uint(number)
    require(value["bootstrap_deliveries"] == 1 and value["delivered_tail"] == 32 and
            value["delivered_count"] > value["bootstrap_deliveries"] + 32 and
            value["delivered_count"] == frames[-1]["delivery"]["delivered_after"] and
            value["sink_bytes"] == frames[-1]["delivery"]["sink_after"] and
            value["pending_samples"] == 0 and
            value["claimed_frames"] == value["rendered_frames"] == frames[-1]["copy"]["ticket"] + 1,
            "inconsistent producer/consumer summary")
    require(frames[0]["delivery"]["delivered_before"] > value["bootstrap_deliveries"],
            "bootstrap/selection delivery missing")


def parse(raw, sha, run_id, attempt, token):
    require(type(raw) is bytes and 0 < len(raw) <= 65536, "A child byte limit")
    value = strict_json(raw)
    keys(value, ENVELOPE)
    identity(value, sha, run_id, attempt, token)
    require(value["schema"] == "kle.d3.app-native-copy.frames.v2", "invalid A child schema")
    require(uint(value["round_count"]) == 34 and type(value["frames"]) is list and
            len(value["frames"]) == 34, "34 rounds required")
    for index, row in enumerate(value["frames"]):
        frame(row, index, value["frames"][index - 1] if index else None)
    summary(value["summary"], value["frames"])
    images(value["images"])
    return value
