"""Check local synthetic collapse document contents after existing media validation.

Neither success nor the local supplement attests origin, native input, or
release readiness. This module does not participate in ZIP validation.
"""

import argparse
from collections.abc import Mapping
from pathlib import Path, PurePosixPath, PureWindowsPath

from d2_native.contract import strict_json


_STAGES = ("collapse-input", "collapse-applied", "collapse-settled")
_PHASES = ("before_pointer_press", "after_frame", "after_frame")
_ORIGIN = "synthetic_raw_input"
_INDEX = "functional-stage-index.json"
_EFFECT = "workspace-effect.json"
_SUPPLEMENT = "collapse-document.json"
_FORWARDING = tuple(f"{stage}.forwarding.json" for stage in _STAGES)
_MEMBERS = (_INDEX, _EFFECT, *_FORWARDING)
_ACTIVE = ("path", "text", "revision", "selection_anchor", "selection_focus")
_HOST_DOCUMENT = ("kind", "path", "text", "selection_anchor", "selection_focus", "document_revision")
_DISK = ("document_md_bytes", "second_md_bytes")
_STAMP = ("frame_number", "frame_serial")
_U64_MAX = (1 << 64) - 1
_BYTE_MAX = 255


def _object(value, keys, label):
    if type(value) is not dict or set(value) != set(keys):
        raise ValueError(f"{label}: unexpected fields")
    return value


def _fields(value, keys, label):
    if type(value) is not dict or not set(keys).issubset(value):
        raise ValueError(f"{label}: missing required fields")
    return value


def _json(raw, label):
    if type(raw) is not bytes:
        raise ValueError(f"{label}: expected raw bytes")
    try:
        return strict_json(raw.decode("utf-8"))
    except ValueError as error:
        raise ValueError(f"{label}: invalid UTF-8 JSON: {error}") from error


def _member(files, name):
    return _json(files.get(f"evidence/{name}"), name)


def _uint(value, label, maximum=_U64_MAX):
    if type(value) is not int or not 0 <= value <= maximum:
        raise ValueError(f"{label}: invalid unsigned integer")
    return value


def _stamp(value):
    value = _object(value, _STAMP, "collapse stamp")
    return tuple(_uint(value[key], key) for key in _STAMP)


def _active(value):
    value = _object(value, _ACTIVE, "collapse active document")
    if type(value["path"]) is not str or type(value["text"]) is not str:
        raise ValueError("collapse active path and text must be strings")
    for name in _ACTIVE[2:]:
        _uint(value[name], name)
    return value


def _active_path(value, filename):
    value.encode("utf-8")
    path = PurePosixPath(value) if value.startswith("/") else PureWindowsPath(value)
    if (not path.is_absolute() or ".." in path.parts or "\x00" in value
            or path.name != filename or str(path) != value):
        raise ValueError(f"expected exact collapse path ending in {filename}")
    return str(path.parent)


def _disk(value):
    if type(value) is not list:
        raise ValueError("collapse disk evidence must be an array of bytes")
    return bytes(_uint(byte, "disk byte", _BYTE_MAX) for byte in value)


def _sample(value, stage, phase, disk_index, filename):
    sample = _object(value, ("stage_id", "sampled", "observation"), "collapse sample")
    if sample["stage_id"] != stage or sample["sampled"] != phase:
        raise ValueError("collapse supplement stage order or sample phase differs")
    observation = _object(sample["observation"], ("stamp", "document"), "collapse observation")
    document = _object(observation["document"], ("active", *_DISK), "collapse document")
    active = _active(document["active"])
    parent = _active_path(active["path"], filename)
    disk = tuple(_disk(document[key]) for key in _DISK)
    if active["text"].encode("utf-8") != disk[disk_index]:
        raise ValueError(f"{stage}: active UTF-8 text differs from observed disk bytes")
    return active, parent, disk, _stamp(observation["stamp"])


def _document_samples(raw):
    supplement = _object(_json(raw, "collapse supplement"),
                         ("purpose", "input_origin", "samples"), "collapse supplement")
    if (supplement["purpose"] != "local_untrusted_diagnostic_only"
            or supplement["input_origin"] != _ORIGIN):
        raise ValueError("collapse supplement is not a local synthetic diagnostic")
    samples = supplement["samples"]
    if type(samples) is not list or len(samples) != len(_STAGES):
        raise ValueError("collapse supplement must contain exactly three samples")
    return tuple(_sample(value, stage, phase, index, filename)
                 for value, stage, phase, index, filename in zip(
                     samples, _STAGES, _PHASES, (1, 0, 0), ("second.md", "document.md", "document.md"),
                     strict=True))


def _effect_stamps(files):
    phase_fields = ("input_stage", "applied_stage", "settled_stage")
    index = _fields(_member(files, _INDEX),
                    ("schema", "input_origin", "workspace_group_key", *phase_fields),
                    "collapse index")
    group = index["workspace_group_key"]
    if (index["schema"] != "kle.functional-deferred-tab-index.v2" or index["input_origin"] != _ORIGIN
            or tuple(index[key] for key in phase_fields) != _STAGES or type(group) is not str or not group):
        raise ValueError("expected the exact v2 synthetic collapse stage index")
    effect = _fields(_member(files, _EFFECT),
                     ("schema", "workspace_group_key", "queued", "applied", "settled"),
                     "collapse workspace effect")
    if effect["schema"] != "kle.deferred-tab-effect-diagnostic.v2" or effect["workspace_group_key"] != group:
        raise ValueError("collapse workspace effect schema or group differs")
    return tuple(_stamp(effect[key]) for key in ("queued", "applied", "settled"))


def _host_document(value):
    host = _fields(value, _HOST_DOCUMENT, "collapse forwarding host document")
    if host["kind"] != "text":
        raise ValueError("collapse forwarding must observe loaded text")
    return _active({key: host["document_revision" if key == "revision" else key] for key in _ACTIVE})


def _forwarding_root(files, stage, name, serial, before, after):
    forwarding = _fields(_member(files, name), ("schema", "stage_id", "pass_receipts", "host"),
                         "collapse forwarding")
    if forwarding["schema"] != "kle.functional-frame-forwarding.v2" or forwarding["stage_id"] != stage:
        raise ValueError(f"{stage}: forwarding schema or stage differs")
    receipts = forwarding["pass_receipts"]
    if type(receipts) is not list or len(receipts) != 1:
        raise ValueError(f"{stage}: expected exactly one forwarding receipt")
    receipt = _fields(receipts[0], ("root_identity", "frame_serial", "consumed_once"),
                      "collapse forwarding receipt")
    root = receipt["root_identity"]
    if (type(root) is not str or not root or receipt["consumed_once"] is not True
            or _uint(receipt["frame_serial"], "forwarding serial") != serial):
        raise ValueError(f"{stage}: forwarding root, consumption or serial differs")
    host = _object(forwarding["host"], ("before", "after"), "collapse forwarding host")
    if _host_document(host["before"]) != before or _host_document(host["after"]) != after:
        raise ValueError(f"{stage}: forwarding document projection differs")
    return root


def verify(supplement: bytes, files: Mapping[str, bytes]) -> None:
    """Raise ValueError on local content mismatch; media validation is a prerequisite."""
    samples = _document_samples(supplement)
    active, parents, disks, stamps = zip(*samples, strict=True)
    if len(set(parents)) != 1 or len(set(disks)) != 1 or active[1] != active[2]:
        raise ValueError("collapse document parents, disk bytes or settled state differ")
    if stamps != _effect_stamps(files) or any(
            not (earlier[0] < later[0] and earlier[1] < later[1])
            for earlier, later in zip(stamps, stamps[1:])):
        raise ValueError("collapse stamps do not match the ordered workspace effect")
    # WHY: 押下前の採取は解放フレームと同時ではないため、入力の前後両方を照合する。
    before = (active[0], active[0], active[1])
    roots = {_forwarding_root(files, stage, name, stamp[1], prior, current)
             for stage, name, stamp, prior, current in zip(
                 _STAGES, _FORWARDING, stamps, before, active, strict=True)}
    if len(roots) != 1:
        raise ValueError("collapse forwarding receipts crossed roots")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("evidence_dir", type=Path)
    parser.add_argument("supplement_dir", type=Path)
    args = parser.parse_args()
    try:
        files = {f"evidence/{name}": (args.evidence_dir / name).read_bytes() for name in _MEMBERS}
        verify((args.supplement_dir / _SUPPLEMENT).read_bytes(), files)
    except (OSError, ValueError) as error:
        parser.exit(1, f"collapse document supplement: {error}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
