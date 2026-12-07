"""Join authenticated hosted host-effect evidence to immutable KLE inputs.

verify_all returns the three Rust diagnostic results. source_args is a sequence of --input,
--source-closure, --branches and --mapping option/value pairs. The fixed,
locked Cargo CLI is never injectable. Success validates provenance plus a
diagnostic binding; it does not attest native input or release readiness.
"""

from collections.abc import Mapping
from dataclasses import dataclass
import json
import re
import subprocess
import tempfile
from pathlib import Path, PurePosixPath
from types import MappingProxyType

import host_effect_github


ROOT = Path(__file__).resolve().parents[2]
PROFILES = {"macos": "macos-latest", "windows": "windows-latest", "linux": "ubuntu-latest"}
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
SOURCE_OPTIONS = ("--input", "--source-closure", "--branches", "--mapping")
FINGERPRINT_PATTERN = r"sha256:[0-9a-f]{64}"
COLLAPSE_DOCUMENT_MEMBER = host_effect_github.DOCUMENT_MEMBER


@dataclass(frozen=True, slots=True)
class _DiagnosticArchive:
    """In-process diagnostic record, not a publication or execution token."""

    repository: str
    workflow: str
    workflow_id: int
    run_id: int
    run_attempt: int
    candidate_sha: str
    runner_profile: str
    runner: str
    job_id: int
    artifact_name: str
    artifact_id: int
    artifact_digest: str
    leaf_id: str
    source_candidate_fingerprint: str
    source_closure_sha256: str
    mapping_sha256: str
    files: Mapping[str, bytes]

    @property
    def profile_id(self) -> str:
        return self.runner


def validate_archive_shape(files, *, archive_format=host_effect_github.LEGACY_FORMAT):
    """Validate archive layout, not media, source binding or run provenance."""
    _validate_archive_format(archive_format)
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
    index = _read_json_object(files[INDEX_PATH], "functional stage index")
    if archive_format == host_effect_github.POSITION_FORMAT:
        _validate_position_index(index)
        _validate_member_set(files, POSITION_FIXED, POSITION_STAGES)
        return
    if archive_format == host_effect_github.TRANSFER_FORMAT:
        _validate_member_set(files, TRANSFER_FIXED, TRANSFER_STAGES)
        _validate_transfer_index(files, index)
        return
    if archive_format == host_effect_github.UNGROUP_FORMAT:
        _validate_ungroup_index(index)
        _validate_member_set(files, UNGROUP_FIXED, UNGROUP_STAGES)
        return
    if index.get("schema") == JUMP_SCHEMA:
        _validate_jump_index(index)
        _validate_member_set(files, JUMP_FIXED, ("result-input", "result-settled"))
        return
    _validate_collapse_shape(files, index)


def _validate_collapse_shape(files, index):
    if not COLLAPSE_FIXED.issubset(files):
        raise ValueError("host-effect archive is missing required evidence")
    if (index.get("schema") not in (
            "kle.functional-deferred-tab-index.v1", "kle.functional-deferred-tab-index.v2",
            "kle.functional-deferred-tab-index.v3", "kle.functional-deferred-tab-index.v4",
            "kle.functional-deferred-tab-index.v5") or
            index.get("input_origin") != "synthetic_raw_input"):
        raise ValueError("functional evidence is not a supported deferred-stage input")
    stage_ids = [index.get(key) for key in ("input_stage", "applied_stage", "settled_stage")]
    if any(type(value) is not str or not value or "/" in value or "\\" in value for value in stage_ids) or len(set(stage_ids)) != 3:
        raise ValueError("functional stage index has invalid stage IDs")
    _validate_member_set(files, COLLAPSE_FIXED, stage_ids)


def _read_json_object(raw, label):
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


def _validate_jump_index(index):
    dimensions = ("input_dimensions", "settled_dimensions")
    if (set(index) != {"schema", "input_origin", *dimensions} or
            index["input_origin"] != "synthetic_raw_input"):
        raise ValueError("invalid Markdown jump stage index fields or input origin")
    for key in dimensions:
        if not _valid_dimensions(index[key]):
            raise ValueError("invalid Markdown jump stage dimensions")


def _validate_ungroup_index(index):
    if (set(index) != {"schema", "input_origin", "dimensions"} or
            index["schema"] != UNGROUP_SCHEMA or index["input_origin"] != "synthetic_raw_input"):
        raise ValueError("invalid tab ungroup stage index fields, schema or input origin")
    if not _valid_dimensions(index["dimensions"]):
        raise ValueError("invalid tab ungroup stage dimensions")


def _validate_transfer_index(files, index):
    if (set(index) != {"schema", "input_origin", "dimensions"} or
            index["schema"] != TRANSFER_SCHEMA or
            index["input_origin"] != "synthetic_raw_input" or
            not _valid_dimensions(index["dimensions"])):
        raise ValueError("invalid tab transfer stage index fields, schema, order or input origin")
    diagnostic = _read_json_object(files[TRANSFER_DIAGNOSTIC_MEMBER], "tab transfer diagnostic")
    before = _read_json_object(files["evidence/workspace-before.json"], "tab transfer workspace before")
    after = _read_json_object(files["evidence/workspace-after.json"], "tab transfer workspace after")
    if (set(diagnostic) != {"applied_stage", "classification", "groups_after", "groups_before",
                            "input_stage", "settled_stage", "source_group", "target_group"} or
            diagnostic["classification"] != "diagnostic_only_not_intake_validation" or
            diagnostic["input_stage"] != TRANSFER_STAGES[0] or
            diagnostic["applied_stage"] != TRANSFER_STAGES[1] or
            diagnostic["settled_stage"] != TRANSFER_STAGES[2] or
            type(diagnostic["source_group"]) is not str or not diagnostic["source_group"] or
            type(diagnostic["target_group"]) is not str or not diagnostic["target_group"] or
            diagnostic["groups_before"] != before.get("groups") or
            diagnostic["groups_after"] != after.get("groups")):
        raise ValueError("invalid tab transfer diagnostic schema or order")


def _validate_position_index(index):
    if (set(index) != {"schema", "input_origin", "dimensions"} or
            index["schema"] != POSITION_SCHEMA or
            index["input_origin"] != "synthetic_raw_input" or
            not _valid_dimensions(index["dimensions"])):
        raise ValueError("invalid tab position reorder stage index fields, schema, order or input origin")


def _valid_dimensions(pair):
    return (type(pair) is list and len(pair) == 2 and
            all(type(value) is int and 0 < value < 2**32 for value in pair))


def _validate_archive_format(archive_format):
    if archive_format not in (host_effect_github.LEGACY_FORMAT, host_effect_github.UNGROUP_FORMAT,
                              host_effect_github.TRANSFER_FORMAT, host_effect_github.POSITION_FORMAT):
        raise ValueError("unsupported host-effect diagnostic archive format")


def _validate_member_set(files, fixed, stage_ids):
    required = {f"evidence/{stage}.{suffix}" for stage in stage_ids
                for suffix in ("png", "forwarding.json", "manifest.json")}
    if not (fixed | required).issubset(files):
        raise ValueError("functional archive lacks indexed stage artifacts")
    if set(files) != fixed | required:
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


def verify_all(run_id, attempt, candidate_sha, source_args, *,
               expected_leaf_id, expected_source_candidate_fingerprint,
               archive_format=host_effect_github.LEGACY_FORMAT):
    """Verify one reviewed leaf across all hosted profiles, or raise.

    The caller must derive both expected identities from the canonical reviewed
    plan, never from an uploaded record or plan.
    """
    archives = collect_diagnostic_archives(
        run_id, attempt, candidate_sha, source_args, expected_leaf_id=expected_leaf_id,
        expected_source_candidate_fingerprint=expected_source_candidate_fingerprint,
        archive_format=archive_format,
    )
    return diagnostic_summary(archives)


def diagnostic_summary(archives: tuple[_DiagnosticArchive, ...]) -> dict[str, dict[str, str]]:
    """Project the existing diagnostics-only result without returning originals."""
    return {archive.runner_profile: {"profile_id": archive.profile_id, "diagnostic": "passed",
                                     "provenance": "authenticated-github-archive"}
            for archive in archives}


def collect_diagnostic_archives(
    run_id, attempt, candidate_sha, source_args, *,
    expected_leaf_id, expected_source_candidate_fingerprint,
    archive_format=host_effect_github.LEGACY_FORMAT,
) -> tuple[_DiagnosticArchive, ...]:
    """Retain authenticated originals only after all three fixed Rust diagnostics pass.

    Expected identities must come from the canonical reviewed plan. The records
    are diagnostic-only and do not certify native execution or release readiness.
    """
    _validate_archive_format(archive_format)
    _validate_expected_identity(expected_leaf_id, expected_source_candidate_fingerprint)
    archives = _checked_archives(run_id, attempt, candidate_sha, expected_leaf_id,
                                 expected_source_candidate_fingerprint, archive_format=archive_format)
    for archive in archives:
        _run_diagnostic(_command(run_id, archive.profile_id, source_args), archive.files)
    return archives


def collect_collapse_document_archives(
    run_id, attempt, candidate_sha, source_args, *,
    expected_leaf_id, expected_source_candidate_fingerprint,
) -> tuple[_DiagnosticArchive, ...]:
    """Check a v2 collapse supplement from each authenticated ZIP, without attesting execution."""
    import host_effect_collapse_document

    _validate_expected_identity(expected_leaf_id, expected_source_candidate_fingerprint)
    archives = _checked_archives(run_id, attempt, candidate_sha, expected_leaf_id,
                                 expected_source_candidate_fingerprint, collapse_document=True)
    projections = tuple(MappingProxyType(_without_collapse_document(archive.files))
                        for archive in archives)
    for archive, projection in zip(archives, projections, strict=True):
        _run_diagnostic(_command(run_id, archive.profile_id, source_args), projection)
    for archive, projection in zip(archives, projections, strict=True):
        host_effect_collapse_document.verify(archive.files[COLLAPSE_DOCUMENT_MEMBER], projection)
    return archives


def _validate_expected_identity(expected_leaf_id, expected_source_candidate_fingerprint):
    if (type(expected_leaf_id) is not str or
            re.fullmatch("source-candidate:" + FINGERPRINT_PATTERN, expected_leaf_id) is None):
        raise ValueError("expected_leaf_id must be an exact canonical source candidate leaf ID")
    if (type(expected_source_candidate_fingerprint) is not str or
            re.fullmatch(FINGERPRINT_PATTERN, expected_source_candidate_fingerprint) is None):
        raise ValueError("expected_source_candidate_fingerprint must be sha256:<64 lowercase hex digits>")


def _checked_archives(run_id, attempt, candidate_sha, expected_leaf_id, expected_fingerprint, *,
                      collapse_document=False, archive_format=host_effect_github.LEGACY_FORMAT):
    authenticated = host_effect_github.verify_all(run_id, attempt, candidate_sha)
    if type(authenticated) is not dict or set(authenticated) != set(PROFILES):
        raise ValueError("authenticated host-effect profile set mismatch")
    checked = []
    input_digests = None
    expected_format = host_effect_github.DOCUMENT_FORMAT if collapse_document else archive_format
    for key in PROFILES:
        record = authenticated[key]
        if (type(record) is not dict or record.get("run_id") != run_id or
                record.get("run_attempt") != attempt or record.get("candidate_sha") != candidate_sha or
                record.get("runner_profile") != key):
            raise ValueError("authenticated host-effect identity mismatch")
        if record.get("archive_format") != expected_format:
            raise ValueError(f"{key}: selected diagnostic format does not match the requested format")
        files = record.get("files")
        if type(files) is dict:
            files = files.copy()
        elif collapse_document:
            raise ValueError("authenticated archive files must map paths to nonempty bytes")
        validate_archive_shape(_without_collapse_document(files) if collapse_document else files,
                               archive_format=archive_format)
        binding = _read_json_object(files["host-effect.json"], "host-effect binding record")
        if (binding.get("leaf_id") != expected_leaf_id or
                binding.get("source_candidate_fingerprint") != expected_fingerprint):
            raise ValueError(f"{key}: host-effect leaf or candidate fingerprint mismatch")
        digests = (binding.get("source_closure_sha256"), binding.get("mapping_sha256"))
        if any(type(value) is not str or re.fullmatch(FINGERPRINT_PATTERN, value) is None
               for value in digests):
            raise ValueError(f"{key}: host-effect input digests must be sha256:<64 lowercase hex digits>")
        if input_digests is not None and digests != input_digests:
            raise ValueError(f"{key}: host-effect source closure or mapping digest mismatch")
        input_digests = digests
        checked.append((key, record, files, digests))
    return tuple(_diagnostic_archive(key, record, files, expected_leaf_id, expected_fingerprint, digests)
                 for key, record, files, digests in checked)


def _without_collapse_document(files):
    # WHY: 認証済みの原本から補足一件だけ除き、旧診断の厳密な入力集合を保つ。
    supplement = files.get(COLLAPSE_DOCUMENT_MEMBER)
    if type(supplement) is not bytes or not supplement:
        raise ValueError(f"authenticated archive requires nonempty {COLLAPSE_DOCUMENT_MEMBER}")
    projection = dict(files)
    del projection[COLLAPSE_DOCUMENT_MEMBER]
    return projection


def _diagnostic_archive(key, record, files, leaf_id, fingerprint, digests):
    name = f"{host_effect_github.ARTIFACT_PREFIX}-{record['run_id']}-{record['run_attempt']}-{key}"
    digest = record.get("artifact_digest")
    if (record.get("repository") != host_effect_github.REPO or
            record.get("workflow") != host_effect_github.WORKFLOW or
            record.get("runner") != PROFILES[key] or record.get("artifact_name") != name or
            type(digest) is not str or re.fullmatch(FINGERPRINT_PATTERN, digest) is None or
            any(type(record.get(field)) is not int or record[field] <= 0
                for field in ("workflow_id", "job_id", "artifact_id"))):
        raise ValueError(f"{key}: invalid authenticated host-effect archive metadata")
    return _DiagnosticArchive(
        repository=record["repository"], workflow=record["workflow"], workflow_id=record["workflow_id"],
        run_id=record["run_id"], run_attempt=record["run_attempt"], candidate_sha=record["candidate_sha"],
        runner_profile=key, runner=record["runner"], job_id=record["job_id"],
        artifact_name=name, artifact_id=record["artifact_id"], artifact_digest=digest,
        leaf_id=leaf_id, source_candidate_fingerprint=fingerprint,
        source_closure_sha256=digests[0], mapping_sha256=digests[1], files=MappingProxyType(files),
    )


def _run_diagnostic(command, files):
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
