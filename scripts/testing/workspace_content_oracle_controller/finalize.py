"""Promote only after the original controller's complete outer postflight."""

from workspace_content_oracle_producer.common import (
    ROOT, decode, file_sha, fixed_frame, remaining, write_json,
)
from workspace_content_oracle_producer.snapshots import check_files


def finalize(frame, controller_exit):
    if type(controller_exit) is not int or controller_exit != 0:
        raise ValueError("independently waited controller did not exit successfully")
    _, frame = fixed_frame(ROOT, frame)
    envelope = decode((frame / "controller-context.json").read_bytes())
    context = envelope["context"]
    remaining(context["deadline_monotonic"])
    check_files(ROOT, frame, context)
    for name in ("exit.txt", "stage-exit.txt", "postflight-exit.txt", "admission-exit.txt"):
        if (frame / name).read_bytes() != b"0\n":
            raise ValueError("outer gate/admission/postflight did not succeed")
    if (frame / "remaining-stage-group.txt").read_bytes():
        raise ValueError("owned stage group remains")
    if (frame / "producer-stop-request.json").exists() or (frame / "resource-stop.txt").exists():
        raise ValueError("controller stopped the run")
    if (frame / "controller-context.consumed").read_text("ascii") != context["run_nonce"]:
        raise ValueError("context was not consumed in this run")
    result = decode((frame / "comparison.provisional.json").read_bytes())
    if (result.get("run_nonce") != context["run_nonce"]
            or result.get("release_evidence") is not False
            or type(result.get("cases_checked")) is not int or result["cases_checked"] != 1064
            or result.get("workspace_removed") is not True
            or result.get("report_sha256") != file_sha(frame / "workspace-content-comparisons.jsonl.gz")):
        raise ValueError("provisional comparison does not match completed current run")
    remaining(context["deadline_monotonic"])
    write_json(frame / "comparison.final.json", dict(
        result, outer_postflight_verified=True,
        controller_context_sha256=file_sha(frame / "controller-context.json")))
