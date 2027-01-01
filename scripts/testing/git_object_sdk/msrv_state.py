"""Additive pure acceptance state machine; never rewrites the original audit."""

from copy import deepcopy
from pathlib import Path

from . import evidence as E, generation as G, msrv_join as J, msrv_plan as P, msrv_messages as M


def raw_state(raw, plan, expected_binding):
    if not isinstance(raw, dict):
        raise ValueError("raw audit receipt must be object")
    if P.binding(raw["binding"]) != P.binding(expected_binding):
        raise ValueError("raw audit run/freeze binding mismatch")
    if raw["completed"] is not True or type(raw["exit_code"]) is not int:
        raise ValueError("raw audit incomplete/not actual integer exit")
    if not isinstance(raw["argv"], list) or not raw["argv"] or not all(isinstance(s, str) and s for s in raw["argv"]):
        raise ValueError("missing observed raw argv")
    J.receipt(raw["stdout"])
    J.receipt(raw["stderr"])
    report = M.loads(J.receipt(raw["report"]).decode("utf-8", errors="strict"))
    if (not isinstance(report, dict) or report["schema"] != "kle-sdk-audit-result-v1" or report["errors"] != []
            or report["target"] != plan["target"] or report["contract_id"] != plan["contract_id"]
            or not isinstance(report["input_sha256"], dict)
            or not report["input_sha256"]):
        raise ValueError("raw audit failed/malformed/wrong target")
    for filename, checksum in report["input_sha256"].items():
        if E.sha(J.path(filename)) != J.digest(checksum):
            raise ValueError("raw audit frozen input changed")
    unknown = report["unknown_msrv"]
    if (raw["exit_code"] == 0 and report["status"] == "pass" and report["ok"] is True
            and unknown == [] and plan["unknown_msrv"] == []):
        return "accepted", report
    if (raw["exit_code"] == 1 and report["status"] == "pending" and report["ok"] is False
            and unknown and unknown == plan["unknown_msrv"]):
        return "awaiting_msrv", report
    raise ValueError("raw exit/report/independently derived unknown mismatch")


def verify(raw, plan, capture, expected_binding, *, frame=None):
    result = {"schema": "kle-sdk-msrv-acceptance-v1", "state": "failed", "exit_code": 1,
              "raw": deepcopy(raw), "binding": deepcopy(expected_binding),
              "plan_sha256": None, "capture_sha256": None,
              "errors": [], "units": [], "build_outputs": [], "consumer": None, "ancillary_units": []}
    try:
        M.finite(plan)
        P.validate(plan, expected_binding)
        result["plan_sha256"] = G.canonical_sha(plan)
        state, report = raw_state(raw, plan, expected_binding)
        result["audit"] = deepcopy(report)
        if state == "accepted":
            result.update(state="accepted", exit_code=0)
            return result
    except (OSError, ValueError, TypeError, KeyError, UnicodeError) as exc:
        result["errors"].append(str(exc))
        return result
    result["state"] = "pending"
    try:
        if capture is None:
            raise ValueError("awaiting fixed producer check capture")
        if not isinstance(capture, dict):
            raise ValueError("check capture must be object")
        M.finite(capture)
        result["capture_sha256"] = G.canonical_sha(capture)
        if (capture["schema"] != "kle-sdk-msrv-capture-v1"
                or P.binding(capture["binding"]) != P.binding(expected_binding)
                or capture["plan_sha256"] != result["plan_sha256"]):
            raise ValueError("check run/plan/freeze binding mismatch")
        if (capture["completed"] is not True or type(capture["exit_code"]) is not int
                or capture["exit_code"] != 0):
            raise ValueError("check incomplete/nonzero/not actual integer exit")
        if capture.get("observation_errors", []) != []:
            raise ValueError("producer observations incomplete")
        if not isinstance(capture.get("files_before"), dict) or not isinstance(capture.get("files_after"), dict):
            raise ValueError("missing observed pre/post file inventories")
        inventory_before = deepcopy(capture["files_before"])
        inventory_after = deepcopy(capture["files_after"])
        for filename, checksum in inventory_after.items():
            if E.sha(J.path(filename)) != J.digest(checksum):
                raise ValueError("postflight file/hash mismatch")
        if any(inventory_after.get(filename) != J.digest(checksum)
               for filename, checksum in inventory_before.items()):
            raise ValueError("pre/post frozen inventory mismatch")
        joins = J.join(plan, capture, frame=frame)
        # 全joinの後にrawと全観測fileを再確認し、途中の差替えを成功へ持ち越さない。
        if raw_state(raw, plan, expected_binding)[0] != "awaiting_msrv":
            raise ValueError("raw audit state changed")
        J.receipt(capture["stdout"])
        J.receipt(capture["stderr"])
        for filename, record in capture["checksum_observations"].items():
            if record["after"] == {"state": "absent"}:
                file = Path(filename)
                if any(p.is_symlink() for p in (file, *file.parents)):
                    raise ValueError("checksum absence changed during verifier")
                try:
                    file.lstat()
                except FileNotFoundError:
                    continue
                raise ValueError("checksum absence changed during verifier")
        for filename, checksum in inventory_after.items():
            if E.sha(J.path(filename)) != checksum:
                raise ValueError("file changed during verifier")
        result.update(joins)
        result.update(state="accepted", exit_code=0)
    except (OSError, ValueError, TypeError, KeyError, UnicodeError, E.tarfile.TarError) as exc:
        result["errors"].append(str(exc))
    return result
