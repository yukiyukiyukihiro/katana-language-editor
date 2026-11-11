"""Private strict image child validator; observations are not native proof."""

import hashlib

from .contract import keys, require
from .image_files import cleanup, files
from .image_values import byte_array, documents, exact, settings, uint

SOURCE_SHA256 = "41259c394f52dbd1d34e9c243cec332851a768d9a81ed827947709b83d1e9d6f"
CASES = ("insert", "undo-conflict", "publish-failure")
FRAME = ("ticket", "passes", "root_identity", "presentation_revision", "state_revision",
         "binding_epoch", "consumed_once", "event_cardinality", "record_hash",
         "accessibility_snapshot_hash", "target_node", "focused_node")


def frame(value):
    keys(value, FRAME)
    for key in set(FRAME) - {"root_identity", "consumed_once", "record_hash",
                             "accessibility_snapshot_hash"}:
        uint(value[key])
    for key in ("root_identity", "record_hash", "accessibility_snapshot_hash"):
        require(type(value[key]) is str and value[key], "empty image frame identity/hash")
    exact(value["consumed_once"], True)
    exact(value["passes"], 1)
    require(value["event_cardinality"] > 0 and value["target_node"] == value["focused_node"],
            "invalid image frame cardinality/focus")


def chain(value):
    stages = [value[key] for key in ("focus_frame", "preparation", "frame")]
    for stage in stages:
        frame(stage)
    require(stages[0]["ticket"] < stages[1]["ticket"] < stages[2]["ticket"],
            "image focus/selection/operation order mismatch")
    for key in ("root_identity", "binding_epoch", "target_node", "focused_node"):
        require(all(stage[key] == stages[0][key] for stage in stages),
                "image AX triple chain mismatch")


def effect(value, index, ticket):
    keys(value, ("kind", "disposition", "frame_ticket", "outcome", "delivered_before",
                 "delivered_after", "sink_before", "sink_after"))
    kinds = ("applied", "image-conflict", "image-permission-denied")
    exact(value["kind"], kinds[index])
    exact(value["disposition"], "observed" if index == 0 else "known-failure")
    exact(value["outcome"], dict(variant=("applied", "image-conflict", "image-io")[index],
                                  path="images/fixed.jpg" if index == 2 else None,
                                  io_kind="permission-denied" if index == 2 else None))
    for key in ("frame_ticket", "delivered_before", "delivered_after", "sink_before", "sink_after"):
        uint(value[key])
    require(value["frame_ticket"] == ticket and
            value["delivered_after"] == value["delivered_before"] + 1 and
            value["sink_after"] > value["sink_before"], "image effect delivery mismatch")


def images(value):
    keys(value, ("schema", "source_bytes", "cases"))
    exact(value["schema"], "kle.d3.app-native-image.frames.v1")
    source = byte_array(value["source_bytes"])
    require(len(source) == 868 and hashlib.sha256(source).hexdigest() == SOURCE_SHA256,
            "independent JPEG source mismatch")
    require(type(value["cases"]) is list and len(value["cases"]) == 3,
            "three image cases required")
    for index, case in enumerate(value["cases"]):
        keys(case, ("case_id", "source_path", "clipboard_verified", "focus_frame", "preparation",
                    "frame", "before", "after", "effect", "files", "settings", "cleanup",
                    "failure_condition"))
        exact(case["case_id"], CASES[index])
        exact(case["source_path"], "input.jpg")
        exact(case["clipboard_verified"], True)
        chain(case)
        documents(case["before"], case["after"], index == 0)
        effect(case["effect"], index, case["frame"]["ticket"])
        files(case["files"], CASES[index], value["source_bytes"])
        settings(case["settings"])
        cleanup(case["cleanup"], case["failure_condition"], index == 2)
