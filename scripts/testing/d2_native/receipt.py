"""Reconstruct v2 success exclusively from current contracts and raw evidence."""

from .compile_context import validate as validate_compile
from .contract import JOB, REPO, STEPS, base_ids, frames, positive, require
from .process import plan, raw_for
from .provenance import validate as validate_provenance
from .receipt_shapes import FIELDS, SCHEMA, current_source, docs_result, identities, partition, record
from .replay import replay
from .source import digest, packed
from .supplement_policy import select
from .units import unit_ids
from .case_receipts import validate_cases


def processes(value, directory):
    jobs = positive(value["jobs"])
    require(type(value["threshold"]) is int and 64 <= value["threshold"] <= 100, "invalid threshold")
    expected = plan(value["mode"], jobs, value["threshold"])
    require(type(value["records"]) is list and len(value["records"]) == len(expected), "incomplete processes")
    raws = []
    for entry, (label, argv) in zip(value["records"], expected):
        record(entry, label, argv)
        raws.append(raw_for(directory, entry))
    return raws


def native_policy(value, expected_provenance):
    if value["mode"] != "native":
        require(value["frames"] is None and value["checkout_provenance"] is None and value["github_sha"] is None
                and value["run_id"] is None and value["run_attempt"] is None and value["job"] is None
                and value["steps"] == [] and value["runner_environment"] == "local-quality",
                "local quality cannot attest native")
        return
    positive(value["run_id"])
    positive(value["run_attempt"])
    require(value["jobs"] == 1 and value["runner_os"] == "macOS" and value["runner_environment"] == "github-hosted"
            and value["job"] == JOB and value["steps"] == list(STEPS), "native policy mismatch")
    provenance = validate_provenance(value["checkout_provenance"])
    require(expected_provenance is not None and provenance == expected_provenance and
            provenance["checkout_sha"] == value["checkout_sha"] == value["github_sha"] and
            provenance["source_sha256"] == value["source_sha256"] and
            provenance["run_id"] == value["run_id"] and provenance["run_attempt"] == value["run_attempt"],
            "native provenance mismatch")
    frames(value["frames"])


def validate(value, directory, checkout, sources, base_manifest, supplemental, *, context=None,
             docs_required=None, docs_manifest=None, provenance=None):
    current_source(value, checkout, sources)
    require(value["schema"] == SCHEMA and value["repo"] == REPO, "invalid receipt identity")
    require(context is not None and docs_required is not None and docs_manifest is not None, "current contracts required")
    validate_compile(value["compile_context"], context)
    for field, manifest in (("base", base_manifest), ("supplement", supplemental), ("docs", docs_manifest)):
        require(value[field + "_manifest_sha256"] == digest(packed(manifest)), "manifest drift")
    base = base_ids(base_manifest)
    required, absent = select(supplemental, base, context["host_os"])
    partition(value["supplement_partition"], required, absent)
    raws = processes(value, directory)
    normal, native, doc_list, doc_pass = replay(value["mode"], value["records"], raws, base, required,
                                              absent, context["host_os"], docs_required)
    require(identities(value["normal_ids"]) == normal and identities(value["native_ids"]) == native, "raw ID mismatch")
    docs_result(value["docs2"], docs_required, doc_list, doc_pass, value["mode"] == "base-tests")
    require(type(value["python_unit_ids"]) is list and len(value["python_unit_ids"]) == len(unit_ids())
            and set(value["python_unit_ids"]) == unit_ids(), "Python unit union incomplete")
    expected_os = "macOS" if context["host_os"] == "Darwin" else context["host_os"]
    require(value["runner_os"] == expected_os, "receipt compile OS misreported")
    native_policy(value, provenance)
    validate_cases(value, directory, context["host_os"])
    return value
