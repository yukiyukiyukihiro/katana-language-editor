"""Finite Cargo JSONL and native verbose argv readers; no shell evaluation."""

import re
import shlex
import math

from . import evidence as E


def finite(value):
    work = [value]
    while work:
        item = work.pop()
        if isinstance(item, float) and not math.isfinite(item):
            raise ValueError("nonfinite JSON number")
        if isinstance(item, dict):
            work.extend(item.values())
        elif isinstance(item, list):
            work.extend(item)
    return value


def loads(raw):
    return finite(E.loads(raw))


def strings(value):
    return isinstance(value, list) and all(isinstance(s, str) for s in value)


def shape(record):
    reason = record["reason"]
    if reason in ("compiler-artifact", "build-script-executed") and not isinstance(record.get("package_id"), str):
        raise ValueError("missing Cargo package_id")
    if reason == "compiler-artifact":
        target, profile = record.get("target"), record.get("profile")
        if (not isinstance(target, dict) or not isinstance(profile, dict)
                or type(profile.get("test")) is not bool or type(record.get("fresh")) is not bool
                or not isinstance(target.get("name"), str) or not isinstance(target.get("src_path"), str)
                or not strings(target.get("kind")) or not target["kind"]
                or not strings(target.get("crate_types")) or not target["crate_types"]
                or not strings(record.get("features")) or not strings(record.get("filenames"))
                or not record["filenames"]
                or not (record.get("executable") is None or isinstance(record["executable"], str))):
            raise ValueError("malformed Cargo artifact shape")
        if len(set(record["features"])) != len(record["features"]):
            raise ValueError("duplicate Cargo artifact feature")
    elif reason == "build-script-executed":
        if (not isinstance(record.get("out_dir"), str)
                or any(not strings(record.get(f)) for f in ("linked_libs", "linked_paths", "cfgs"))
                or not isinstance(record.get("env"), list)
                or any(not strings(pair) or len(pair) != 2 for pair in record["env"])):
            raise ValueError("malformed Cargo build-script output")
    elif reason == "compiler-message":
        message = record.get("message")
        if not isinstance(message, dict) or not isinstance(message.get("level"), str):
            raise ValueError("malformed Cargo diagnostic")
        if message["level"] in ("error", "error: internal compiler error"):
            raise ValueError("Cargo compiler error")


def jsonl(raw):
    if not isinstance(raw, bytes) or not raw or not raw.endswith(b"\n"):
        raise ValueError("truncated/empty Cargo JSONL")
    records = []
    for line in raw.decode("utf-8", errors="strict").splitlines():
        record = loads(line)
        if not isinstance(record, dict):
            raise ValueError("Cargo JSONL record is not an object")
        reason = record.get("reason")
        if reason not in {"compiler-artifact", "compiler-message", "build-script-executed", "build-finished"}:
            raise ValueError("unsupported Cargo JSONL reason")
        shape(record)
        records.append(record)
    finished = [r for r in records if r["reason"] == "build-finished"]
    if len(finished) != 1 or records[-1] != finished[0] or finished[0].get("success") is not True:
        raise ValueError("missing/duplicate/nonfinal/unsuccessful build-finished")
    return records
