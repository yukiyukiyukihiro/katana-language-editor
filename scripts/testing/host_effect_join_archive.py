"""Authenticated host-effect archive shape validation."""

import json
from pathlib import PurePosixPath

import host_effect_github


INDEX_PATH = "evidence/functional-stage-index.json"
COMMON = {"host-effect-plan.json", "host-effect.json", INDEX_PATH,
          "evidence/functional-source-binding.json"}
COLLAPSE_FIXED = COMMON | {"evidence/workspace-before.json", "evidence/workspace-after.json",
                           "evidence/workspace-effect.json"}
JUMP_FIXED = COMMON | {"evidence/workspace-markdown-jump-effect.json"}
JUMP_SCHEMA = "kle.functional-workspace-markdown-jump-index.v1"
UNGROUP_FIXED = COMMON | {"evidence/workspace-before.json", "evidence/workspace-after.json",
                         "evidence/workspace-reorder-effect.json"}
UNGROUP_SCHEMA = "kle.functional-tab-ungroup-index.v1"
UNGROUP_STAGES = ("drag-input", "ungroup-applied", "ungroup-settled")
TRANSFER_DIAGNOSTIC_MEMBER = "evidence/cross-group-transfer-diagnostic.json"
TRANSFER_FIXED = UNGROUP_FIXED | {TRANSFER_DIAGNOSTIC_MEMBER}
TRANSFER_SCHEMA = "kle.functional-tab-reorder-index.v1"
TRANSFER_STAGES = ("drag-input", "transfer-applied", "transfer-settled")
POSITION_FIXED = UNGROUP_FIXED
POSITION_SCHEMA = "kle.functional-tab-position-reorder-index.v1"
POSITION_STAGES = ("drag-input", "reorder-applied", "reorder-settled")


def validate_archive_shape(files, *, archive_format=host_effect_github.LEGACY_FORMAT):
    """Validate archive layout, not media, source binding or run provenance."""
    validate_archive_format(archive_format)
    if type(files) is not dict or any(type(k) is not str or type(v) is not bytes or not v
                                      for k, v in files.items()):
        raise ValueError("authenticated archive files must map paths to nonempty bytes")
    for name in files:
        path = PurePosixPath(name)
        if path.is_absolute() or ".." in path.parts or "\\" in name or path.as_posix() != name:
            raise ValueError("unsafe host-effect archive path")
        if name not in COMMON and not (name.startswith("evidence/") and
                                      name.split("/", 1)[1].endswith((".png", ".json")) and
                                      len(path.parts) == 2):
            raise ValueError(f"unexpected host-effect archive member: {name}")
    if not COMMON.issubset(files):
        raise ValueError("host-effect archive is missing required evidence")
    index = read_json_object(files[INDEX_PATH], "functional stage index")
    if archive_format == host_effect_github.POSITION_FORMAT:
        validate_position_index(index)
        validate_member_set(files, POSITION_FIXED, POSITION_STAGES)
        return
    if archive_format == host_effect_github.TRANSFER_FORMAT:
        validate_member_set(files, TRANSFER_FIXED, TRANSFER_STAGES)
        validate_transfer_index(files, index)
        return
    if archive_format == host_effect_github.UNGROUP_FORMAT:
        validate_ungroup_index(index)
        validate_member_set(files, UNGROUP_FIXED, UNGROUP_STAGES)
        return
    if index.get("schema") == JUMP_SCHEMA:
        validate_jump_index(index)
        validate_member_set(files, JUMP_FIXED, ("result-input", "result-settled"))
        return
    validate_collapse_shape(files, index)


def validate_collapse_shape(files, index):
    if not COLLAPSE_FIXED.issubset(files):
        raise ValueError("host-effect archive is missing required evidence")
    if (index.get("schema") not in ("kle.functional-deferred-tab-index.v1",
                                     "kle.functional-deferred-tab-index.v2",
                                     "kle.functional-deferred-tab-index.v3",
                                     "kle.functional-deferred-tab-index.v4",
                                     "kle.functional-deferred-tab-index.v5") or
            index.get("input_origin") != "synthetic_raw_input"):
        raise ValueError("functional evidence is not a supported deferred-stage input")
    stage_ids = [index.get(key) for key in ("input_stage", "applied_stage", "settled_stage")]
    if any(type(value) is not str or not value or "/" in value or "\\" in value for value in stage_ids):
        raise ValueError("functional stage index has invalid stage IDs")
    if len(set(stage_ids)) != 3:
        raise ValueError("functional stage index has invalid stage IDs")
    validate_member_set(files, COLLAPSE_FIXED, stage_ids)


def read_json_object(raw, label):
    def unique_object(pairs):
        obj = dict(pairs)
        if len(obj) != len(pairs):
            raise ValueError(f"duplicate {label} field")
        return obj

    def reject_constant(_value):
        raise ValueError(f"invalid {label} JSON constant")

    try:
        obj = json.loads(raw.decode("utf-8"), object_pairs_hook=unique_object,
                         parse_constant=reject_constant)
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ValueError(f"invalid {label}") from exc
    if type(obj) is not dict:
        raise ValueError(f"{label} must be a JSON object")
    return obj


def validate_jump_index(index):
    dimensions = ("input_dimensions", "settled_dimensions")
    if (set(index) != {"schema", "input_origin", *dimensions} or
            index["input_origin"] != "synthetic_raw_input"):
        raise ValueError("invalid Markdown jump stage index fields or input origin")
    if any(not valid_dimensions(index[key]) for key in dimensions):
        raise ValueError("invalid Markdown jump stage dimensions")


def validate_ungroup_index(index):
    if (set(index) != {"schema", "input_origin", "dimensions"} or
            index["schema"] != UNGROUP_SCHEMA or index["input_origin"] != "synthetic_raw_input" or
            not valid_dimensions(index["dimensions"])):
        raise ValueError("invalid tab ungroup stage index fields, schema or input origin")


def validate_transfer_index(files, index):
    if (set(index) != {"schema", "input_origin", "dimensions"} or
            index["schema"] != TRANSFER_SCHEMA or index["input_origin"] != "synthetic_raw_input" or
            not valid_dimensions(index["dimensions"])):
        raise ValueError("invalid tab transfer stage index fields, schema, order or input origin")
    diagnostic = read_json_object(files[TRANSFER_DIAGNOSTIC_MEMBER], "tab transfer diagnostic")
    before = read_json_object(files["evidence/workspace-before.json"], "tab transfer workspace before")
    after = read_json_object(files["evidence/workspace-after.json"], "tab transfer workspace after")
    expected = {"applied_stage", "classification", "groups_after", "groups_before", "input_stage",
                "settled_stage", "source_group", "target_group"}
    if (set(diagnostic) != expected or
            diagnostic["classification"] != "diagnostic_only_not_intake_validation" or
            diagnostic["input_stage"] != TRANSFER_STAGES[0] or
            diagnostic["applied_stage"] != TRANSFER_STAGES[1] or
            diagnostic["settled_stage"] != TRANSFER_STAGES[2] or
            type(diagnostic["source_group"]) is not str or not diagnostic["source_group"] or
            type(diagnostic["target_group"]) is not str or not diagnostic["target_group"] or
            diagnostic["groups_before"] != before.get("groups") or
            diagnostic["groups_after"] != after.get("groups")):
        raise ValueError("invalid tab transfer diagnostic schema or order")


def validate_position_index(index):
    if (set(index) != {"schema", "input_origin", "dimensions"} or
            index["schema"] != POSITION_SCHEMA or index["input_origin"] != "synthetic_raw_input" or
            not valid_dimensions(index["dimensions"])):
        raise ValueError("invalid tab position reorder stage index fields, schema, order or input origin")


def valid_dimensions(pair):
    return (type(pair) is list and len(pair) == 2 and
            all(type(value) is int and 0 < value < 2**32 for value in pair))


def validate_archive_format(archive_format):
    if archive_format not in (host_effect_github.LEGACY_FORMAT, host_effect_github.UNGROUP_FORMAT,
                              host_effect_github.TRANSFER_FORMAT, host_effect_github.POSITION_FORMAT):
        raise ValueError("unsupported host-effect diagnostic archive format")


def validate_member_set(files, fixed, stage_ids):
    required = {f"evidence/{stage}.{suffix}" for stage in stage_ids
                for suffix in ("png", "forwarding.json", "manifest.json")}
    if not (fixed | required).issubset(files):
        raise ValueError("functional archive lacks indexed stage artifacts")
    if set(files) != fixed | required:
        raise ValueError("host-effect archive member set is not exact")
