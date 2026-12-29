import json
import host_effect_join as join
from host_join_fixture import _profiles, _json_bytes


def _collapse_document_profiles(member):
    profiles = _profiles(())
    for key, profile in profiles.items():
        profile["archive_format"] = join.host_effect_github.DOCUMENT_FORMAT
        supplement, files = _document_fixture(root=f"/workspace/{key}")
        original = profile["files"]
        profile["files"] = {name: original[name] for name in join.COLLAPSE_FIXED if name != join.INDEX_PATH}
        profile["files"].update(files)
        for sample in supplement["samples"]:
            stage = sample["stage_id"]
            profile["files"][f"evidence/{stage}.png"] = b"png"
            profile["files"][f"evidence/{stage}.manifest.json"] = b"{}"
        profile["files"][member] = _json_bytes(supplement)
    return profiles


def _document_fixture(root="/workspace", separator="/"):
    stages = ("collapse-input", "collapse-applied", "collapse-settled")
    names = ("second.md", "document.md", "document.md")
    texts = {"document.md": "\u65e5\u672c\u8a9e \u2b50\ufe0f\n", "second.md": "second\n"}
    group = "group_fixture"
    index = {"schema": "kle.functional-deferred-tab-index.v2", "input_origin": "synthetic_raw_input",
             "input_stage": stages[0], "applied_stage": stages[1], "settled_stage": stages[2],
             "workspace_group_key": group, "dimensions": [1, 1]}
    effect = {"schema": "kle.deferred-tab-effect-diagnostic.v2", "workspace_group_key": group,
              "binding_epoch": 2, "successful_session_writes": 1}
    samples = []
    files = {join.INDEX_PATH: _json_bytes(index)}
    previous = None
    for ordinal, (stage, name, key) in enumerate(zip(stages, names, ("queued", "applied", "settled")), 1):
        active = {"path": f"{root}{separator}{name}", "text": texts[name], "revision": 1,
                  "selection_anchor": 0, "selection_focus": 0}
        stamp = {"frame_number": ordinal, "frame_serial": ordinal + 1}
        effect[key] = stamp
        host = {k: v for k, v in active.items() if k != "revision"}
        host.update(kind="text", document_revision=1, binding_epoch=min(ordinal, 2),
                    active_index=int(ordinal == 1))
        receipt = {"root_identity": "e" * 64, "frame_serial": stamp["frame_serial"], "consumed_once": True}
        files[f"evidence/{stage}.forwarding.json"] = _json_bytes({
            "schema": "kle.functional-frame-forwarding.v2", "stage_id": stage,
            "host": {"before": previous or host, "after": host}, "pass_receipts": [receipt],
        })
        previous = host
        document = {"active": active, "document_md_bytes": list(texts["document.md"].encode()),
                    "second_md_bytes": list(texts["second.md"].encode())}
        samples.append({"stage_id": stage, "sampled": "before_pointer_press" if ordinal == 1 else "after_frame",
                        "observation": {"document": document, "stamp": stamp}})
    files["evidence/workspace-effect.json"] = _json_bytes(effect)
    return {"purpose": "local_untrusted_diagnostic_only", "input_origin": "synthetic_raw_input",
            "samples": samples}, files
