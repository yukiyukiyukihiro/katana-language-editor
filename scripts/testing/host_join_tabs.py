import json
import host_effect_join as join
from host_join_fixture import UNGROUP_FORMAT, TRANSFER_FORMAT, POSITION_FORMAT, _profiles, _json_bytes


def _ungroup_archive():
    files = {
        "host-effect-plan.json": b"{}", "host-effect.json": b"{}",
        "evidence/functional-stage-index.json": _json_bytes({
            "schema": "kle.functional-tab-ungroup-index.v1",
            "input_origin": "synthetic_raw_input",
            "dimensions": [1200, 800],
        }),
        "evidence/functional-source-binding.json": b"{}",
        "evidence/workspace-before.json": b"{}",
        "evidence/workspace-after.json": b"{}",
        "evidence/workspace-reorder-effect.json": b"{}",
    }
    for stage in ("drag-input", "ungroup-applied", "ungroup-settled"):
        files.update({f"evidence/{stage}.png": b"png", f"evidence/{stage}.forwarding.json": b"{}",
                      f"evidence/{stage}.manifest.json": b"{}"})
    return files


def _transfer_archive():
    before = {"version": 2, "groups": [{"id": "source", "name": "Drag source",
             "color_hex": "#445566", "collapsed": False, "members": ["second.md"]},
            {"id": "target", "name": "Drop target", "color_hex": "#445566",
             "collapsed": False, "members": ["document.md", "third.md"]}]}
    after = {"version": 2, "groups": [{"id": "target", "name": "Drop target",
            "color_hex": "#445566", "collapsed": False,
            "members": ["document.md", "third.md", "second.md"]}]}
    diagnostic = {"applied_stage": "transfer-applied",
                  "classification": "diagnostic_only_not_intake_validation",
                  "groups_after": after["groups"], "groups_before": before["groups"],
                  "input_stage": "drag-input", "settled_stage": "transfer-settled",
                  "source_group": "source", "target_group": "target"}
    files = {**_ungroup_archive(), "evidence/workspace-before.json": _json_bytes(before),
             "evidence/workspace-after.json": _json_bytes(after),
             "evidence/cross-group-transfer-diagnostic.json": _json_bytes(diagnostic),
             join.INDEX_PATH: _json_bytes({"schema": join.TRANSFER_SCHEMA,
                 "input_origin": "synthetic_raw_input", "dimensions": [1264, 704]})}
    for stage in ("ungroup-applied", "ungroup-settled"):
        for suffix in ("png", "forwarding.json", "manifest.json"):
            files.pop(f"evidence/{stage}.{suffix}")
    for stage in join.TRANSFER_STAGES[1:]:
        files.update({f"evidence/{stage}.{suffix}": b"{}" for suffix in ("png", "forwarding.json", "manifest.json")})
    files.pop("evidence/drag-input.claim", None)
    return files


def _transfer_profiles():
    profiles = _profiles()
    for profile in profiles.values():
        profile["archive_format"] = TRANSFER_FORMAT
        profile["files"] = {**_transfer_archive(), "host-effect.json": profile["files"]["host-effect.json"]}
    return profiles


def _position_archive():
    files = _transfer_archive()
    files.pop(join.TRANSFER_DIAGNOSTIC_MEMBER)
    for stage in join.TRANSFER_STAGES[1:]:
        for suffix in ("png", "forwarding.json", "manifest.json"):
            files.pop(f"evidence/{stage}.{suffix}")
    for stage in join.POSITION_STAGES[1:]:
        files.update({f"evidence/{stage}.{suffix}": b"{}"
                      for suffix in ("png", "forwarding.json", "manifest.json")})
    files[join.INDEX_PATH] = _json_bytes({"schema": join.POSITION_SCHEMA,
                                          "input_origin": "synthetic_raw_input",
                                          "dimensions": [1264, 704]})
    return files


def _position_profiles():
    profiles = _profiles()
    for profile in profiles.values():
        profile["archive_format"] = POSITION_FORMAT
        profiles_files = _position_archive()
        profiles_files["host-effect.json"] = profile["files"]["host-effect.json"]
        profile["files"] = profiles_files
    return profiles


def _ungroup_profiles():
    profiles = _profiles()
    for profile in profiles.values():
        profile["archive_format"] = UNGROUP_FORMAT
        profile["files"] = {**_ungroup_archive(), "host-effect.json": profile["files"]["host-effect.json"]}
    return profiles


def _invalid_group_indexes(files):
    index = json.loads(files[join.INDEX_PATH])
    invalid = [
        {**index, **change} for change in (
            {"schema": "kle.functional-tab-reorder-index.v1"},
            {"schema": "kle.functional-tab-ungroup-index.v2"},
            {"input_origin": "native"},
            {"input_origin": "native_raw_input"},
            {"native_input": True},
            {"input_stage": "drag-input"},
            {"dimensions": [True, 1]},
            {"dimensions": [1, 0]},
            {"dimensions": [-1, 1]},
            {"dimensions": [1, 2**32]},
            {"dimensions": [1.0, 1]},
            {"dimensions": [1]},
            {"dimensions": [1, 1, 1]},
        )
    ]
    invalid.extend({k: v for k, v in index.items() if k != name} for name in index)
    duplicate = files[join.INDEX_PATH].replace(b"{", b'{"input_origin":"native",', 1)
    return [*map(_json_bytes, invalid), duplicate]
