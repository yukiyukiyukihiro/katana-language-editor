"""同一 run の採取記録とアップロード対象の検証。"""
import json

import host_effect_github
import host_effect_join
import kle_host_workflow_fs as safe
import kle_host_workflow_inputs as inputs
from d2_native.contract import require
from kle_host_capture_contract import _POSITION_FORMAT, _capture_mode


_CAPTURE_PROVENANCE_MEMBER = "capture-provenance.json"
_CAPTURE_PROVENANCE_SCHEMA = "kle.host-effect.capture-provenance.v1"


def capture_provenance_path(output):
    return output.with_name(f"{output.name}-capture-provenance")


def expected_capture_provenance(profile, run_id, attempt, candidate, archive_format, identity,
                                media):
    return {
        "schema": _CAPTURE_PROVENANCE_SCHEMA,
        "profile": profile,
        "run_id": run_id,
        "attempt": attempt,
        "candidate": candidate,
        "archive_format": archive_format,
        "selection": identity,
        "media": {name: inputs.digest(raw) for name, raw in sorted(media.items())},
    }


def write_capture_provenance(output, profile, run_id, attempt, candidate, archive_format,
                             identity, media):
    value = expected_capture_provenance(profile, run_id, attempt, candidate, archive_format,
                                        identity, media)
    raw = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode()
    safe.create_files(capture_provenance_path(output), {_CAPTURE_PROVENANCE_MEMBER: raw})


def verify_capture_provenance(output, profile, run_id, attempt, candidate, archive_format,
                              identity, media):
    path = capture_provenance_path(output)
    files = safe.flat_files(path)
    require(set(files) == {_CAPTURE_PROVENANCE_MEMBER},
            "captured same-slot provenance is not exact")
    expected = expected_capture_provenance(profile, run_id, attempt, candidate, archive_format,
                                           identity, media)
    expected_raw = json.dumps(expected, sort_keys=True, separators=(",", ":"),
                              ensure_ascii=True).encode()
    require(files[_CAPTURE_PROVENANCE_MEMBER] == expected_raw,
            "captured same-slot provenance mismatch")


def _require_capture_provenance_context(profile, run_id, attempt, candidate, identity):
    require(all(value is not None for value in (profile, run_id, attempt, candidate, identity)),
            "tab capture provenance context is required")


def stage_upload(output, files, *, collapse_document, ungroup=False, transfer=False,
                 position=False):
    import host_effect_collapse_document

    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    require(not (config and collapse_document), "conflicting archive formats")
    if config:
        archive_format = (_POSITION_FORMAT if position else
                          host_effect_github.TRANSFER_FORMAT if transfer else
                          host_effect_github.UNGROUP_FORMAT)
        host_effect_join.validate_archive_shape(files, archive_format=archive_format)
    else:
        host_effect_join.validate_archive_shape(files)
    top = {name: raw for name, raw in files.items() if not name.startswith("evidence/")}
    media = {name.removeprefix("evidence/"): raw for name, raw in files.items() if name.startswith("evidence/")}
    if collapse_document:
        raw = safe.read_document_capture(output)
        host_effect_collapse_document.verify(raw, files)
        top[host_effect_github.DOCUMENT_MEMBER] = raw
    # WHY: 採取中のclaimを保持したまま、認められたメンバーだけをアップロードする。
    upload = output.with_name(f"{output.name}-upload")
    safe.create_files(upload, top)
    safe.create_files(upload / "evidence", media)
    safe.check_output(upload, collapse_document=collapse_document)
    return upload
