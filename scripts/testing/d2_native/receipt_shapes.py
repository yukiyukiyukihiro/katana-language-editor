"""Exact v2 receipt fields, process records, and partition fields."""

from .contract import keys, require
from .shapes import sha, source_manifest
from .source import digest, packed

SCHEMA = "kle.d2.acceptance.v4"
FIELDS = {"schema", "mode", "repo", "checkout_sha", "source_sha256", "source_manifest",
          "base_manifest_sha256", "supplement_manifest_sha256", "docs_manifest_sha256",
          "run_id", "run_attempt", "runner_os", "runner_environment", "job", "steps", "jobs", "threshold",
          "records", "normal_ids", "native_ids", "python_unit_ids", "frames", "compile_context",
          "supplement_partition", "docs2", "checkout_provenance", "github_sha",
          "native_case_manifest_sha256", "native_cases", "native_partition"}


def identities(value):
    require(type(value) is list and all(type(row) is list and len(row) == 2 and
            all(type(item) is str for item in row) for row in value), "invalid ID row list")
    result = {tuple(row) for row in value}
    require(len(result) == len(value), "duplicate receipt IDs")
    return result


def current_source(value, checkout, sources):
    keys(value, FIELDS)
    sha(value["checkout_sha"])
    require(value["checkout_sha"] == checkout, "checkout SHA mismatch")
    source_manifest(value["source_manifest"])
    require(value["source_manifest"] == sources and value["source_sha256"] == digest(packed(sources)),
            "current source mismatch")


def record(value, label, argv):
    keys(value, ("label", "argv", "exit_code", "raw_path", "raw_sha256"))
    require(type(value["label"]) is str and value["label"] == label and
            type(value["argv"]) is list and all(type(arg) is str for arg in value["argv"])
            and value["argv"] == argv, "noncanonical command")
    require(type(value["exit_code"]) is int and value["exit_code"] == 0, "actual process failed")
    require(type(value["raw_path"]) is str, "invalid raw path")
    sha(value["raw_sha256"], 64)


def partition(value, required, absent):
    keys(value, ("required_ids", "compile_absent_ids"))
    require(identities(value["required_ids"]) == required and
            identities(value["compile_absent_ids"]) == absent, "supplement partition mismatch")


def docs_result(value, required, listed, passed, executed):
    keys(value, ("executed", "required_ids", "listed_ids", "passed_ids"))
    require(type(value["executed"]) is bool and value["executed"] == executed and
            identities(value["required_ids"]) == required and identities(value["listed_ids"]) == listed
            and identities(value["passed_ids"]) == passed, "docs2 receipt/raw mismatch")
