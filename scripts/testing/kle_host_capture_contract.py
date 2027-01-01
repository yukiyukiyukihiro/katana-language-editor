"""Storybook の採取形式、実行対象、出力ファイルの契約。"""
import os

import host_effect_github
import kle_host_workflow_fs as safe
import kle_host_workflow_inputs as inputs
from d2_native.contract import require
from prepare_tab_group_media_evidence import validate_output_path, verbatim_windows_path


COLLAPSE_TEST = ("functional_input::frame::two_stage_tests::tab_group_media::"
                 "collapse_click_media_and_settled_save_share_storybook_run")
UNGROUP_TEST = ("functional_input::frame::two_stage_tests::tab_group_media::same_slot_ungroup_media::"
                "storybook_actual_same_slot_tab_drag_ungroups_and_emits_three_stage_media")
TRANSFER_TEST = ("functional_input::frame::two_stage_tests::tab_group_media::group_transfer_media::"
                 "storybook_actual_cross_group_tab_drag_emits_three_stage_media")
POSITION_TEST = ("functional_input::frame::two_stage_tests::tab_group_media::different_position_reorder::"
                 "storybook_actual_different_position_drag_out_of_group_moves_second_across_slots")
_TEST_PREFIX = ("cargo", "test", "--locked", "-p", "kle-storybook", "--bin", "kle-storybook")
_TEST_FLAGS = ("--", "--exact")
TEST_CMD = [*_TEST_PREFIX, COLLAPSE_TEST, *_TEST_FLAGS]
_FORMAT_ENV = "KLE_HOST_EFFECT_EVIDENCE_FORMAT"
_COLLAPSE_ENV = "KLE_TAB_GROUP_EVIDENCE_DIR"
_DOCUMENT_ENV = "KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR"
_UNGROUP_ENV = "KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR"
_TRANSFER_ENV = "KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR"
_POSITION_ENV = "KLE_TAB_GROUP_POSITION_REORDER_EVIDENCE_DIR"
_CAPTURE_CLAIMS = {"collapse-input.claim", "collapse-applied.claim", "collapse-settled.claim"}
_UNGROUP_CLAIMS = {"drag-input.claim", "ungroup-applied.claim", "ungroup-settled.claim"}
_TRANSFER_CLAIMS = {"drag-input.claim", "transfer-applied.claim", "transfer-settled.claim"}
_POSITION_CLAIMS = {"drag-input.claim", "reorder-applied.claim", "reorder-settled.claim"}
_GENERATED_EVIDENCE = "functional-source-binding.json"
_POSITION_FORMAT = host_effect_github.POSITION_FORMAT
_DRAG_FORMATS = {
    host_effect_github.UNGROUP_FORMAT: dict(case=inputs.UNGROUP_CASE, test=UNGROUP_TEST,
                                            env=_UNGROUP_ENV, claims=_UNGROUP_CLAIMS,
                                            label="same-slot ungroup"),
    host_effect_github.TRANSFER_FORMAT: dict(case=inputs.TRANSFER_CASE, test=TRANSFER_TEST,
                                             env=_TRANSFER_ENV, claims=_TRANSFER_CLAIMS,
                                             label="cross-group transfer"),
    _POSITION_FORMAT: dict(case=inputs.POSITION_CASE, test=POSITION_TEST,
                           env=_POSITION_ENV, claims=_POSITION_CLAIMS,
                           label="different-position reorder"),
}


def _drag_config(archive_format):
    return _DRAG_FORMATS.get(archive_format)


def _capture_mode(*, ungroup=False, transfer=False, position=False):
    require(sum((ungroup, transfer, position)) <= 1, "conflicting tab capture modes")
    if position:
        return _DRAG_FORMATS[_POSITION_FORMAT]
    if transfer:
        return _DRAG_FORMATS[host_effect_github.TRANSFER_FORMAT]
    if ungroup:
        return _DRAG_FORMATS[host_effect_github.UNGROUP_FORMAT]
    return None


def evidence_format():
    value = os.environ.get(_FORMAT_ENV, host_effect_github.LEGACY_FORMAT)
    require(value in host_effect_github.FORMAT_STEPS, "unknown host-effect evidence format")
    return value


def require_one_test(listing, *, ungroup=False, transfer=False, position=False):
    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    test = config["test"] if config else COLLAPSE_TEST
    label = config["label"] if config else "collapse"
    require([line for line in listing.splitlines() if line.strip()] ==
            [f"{test}: test", "1 test, 0 benchmarks"],
            f"expected exactly one {label} test in the Storybook test binary")


def capture_environment(output, evidence, collapse_document, *, ungroup=False, transfer=False,
                        position=False):
    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    require(not (config and collapse_document), "conflicting capture formats")
    env = dict(os.environ)
    for name in (_COLLAPSE_ENV, _DOCUMENT_ENV, _UNGROUP_ENV, _TRANSFER_ENV, _POSITION_ENV):
        env.pop(name, None)
    native = verbatim_windows_path if os.name == "nt" else str
    selected = config["env"] if config else _COLLAPSE_ENV
    env[selected] = native(str(evidence))
    if collapse_document:
        document = safe.document_capture_directory(output, fresh=True)
        validate_output_path(document)
        env[_DOCUMENT_ENV] = native(str(document))
    return env


def captured_media(evidence, *, ungroup=False, transfer=False, position=False,
                   reject_generated=True):
    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    files = safe.flat_files(evidence)
    if config and reject_generated:
        require(_GENERATED_EVIDENCE not in files,
                "generated evidence present during capture")
    claims = config["claims"] if config else _CAPTURE_CLAIMS
    require({name for name in files if name.endswith(".claim")} == claims and
            all(files[name] == b"" for name in claims), "invalid capture claim set")
    return {f"evidence/{name}": raw for name, raw in files.items() if name not in claims}
