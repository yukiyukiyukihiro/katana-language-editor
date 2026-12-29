"""Join authenticated hosted host-effect evidence to immutable KLE inputs.

verify_all returns the three Rust diagnostic results. source_args is a sequence of --input,
--source-closure, --branches and --mapping option/value pairs. The fixed,
locked Cargo CLI is never injectable. Success validates provenance plus a
diagnostic binding; it does not attest native input or release readiness.
"""

import re
import subprocess
import tempfile
from pathlib import Path
from types import MappingProxyType

import host_effect_github
import host_effect_join_archive as archive
from host_effect_join_model import DiagnosticArchive
from host_effect_join_archive import (COLLAPSE_FIXED, COMMON, INDEX_PATH, JUMP_FIXED, JUMP_SCHEMA,
                                      POSITION_FIXED, POSITION_SCHEMA, POSITION_STAGES,
                                      TRANSFER_DIAGNOSTIC_MEMBER, TRANSFER_FIXED, TRANSFER_SCHEMA,
                                      TRANSFER_STAGES, UNGROUP_FIXED, UNGROUP_SCHEMA, UNGROUP_STAGES)


ROOT = Path(__file__).resolve().parents[2]
PROFILES = {"macos": "macos-latest", "windows": "windows-latest", "linux": "ubuntu-latest"}
SOURCE_OPTIONS = ("--input", "--source-closure", "--branches", "--mapping")
FINGERPRINT_PATTERN = r"sha256:[0-9a-f]{64}"
COLLAPSE_DOCUMENT_MEMBER = host_effect_github.DOCUMENT_MEMBER
_DiagnosticArchive = DiagnosticArchive

validate_archive_shape = archive.validate_archive_shape
_read_json_object = archive.read_json_object
_validate_archive_format = archive.validate_archive_format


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
