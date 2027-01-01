"""Resolverの資源測定値と元のdu・df記録を照合する。"""

from pathlib import Path

from . import msrv_files as F


def resolver_sample_values(initial, latest):
    from .acceptance import ROOT
    fields = {"sample_id", "target_kib", "free_kib", "target_identity", "registry_kib", "registry_identity"}
    registry = Path("/Users/hiroyuki_furuno/.cargo/registry")
    target = ROOT / "tmp/acceptance/kle-owned-runtime-build-20261022"
    for value in (initial, latest):
        if set(value) != fields or any(type(value[k]) is not int or not 0 <= value[k] <= 2 ** 63 - 1
                                      for k in ("target_kib", "registry_kib", "free_kib")):
            raise ValueError("resolver sample fields/numbers")
    for path, key in ((target, "target"), (registry, "registry")):
        info = F.safe(path, directory=True).stat()
        identity = f"{info.st_dev}:{info.st_ino}"
        if (latest[key + "_identity"] != identity or initial[key + "_identity"] not in ("absent", identity)
                or (initial[key + "_identity"] == "absent" and initial[key + "_kib"] != 0)
                or info.st_dev != ROOT.stat().st_dev):
            raise ValueError("resolver root identity/device changed")
    growth = sum(max(0, latest[k] - initial[k]) for k in ("target_kib", "registry_kib"))
    if min(initial["free_kib"], latest["free_kib"]) < 12582912 or growth > 6291456:
        raise ValueError("resolver free floor/combined non-offset growth")
    return growth


def resolver_sample_records(records, values):
    import base64
    import math
    roots = {"du": ("target", "/Users/hiroyuki_furuno/works/private/katana-language-editor/tmp/acceptance/kle-owned-runtime-build-20261022"),
             "registry-du": ("registry", "/Users/hiroyuki_furuno/.cargo/registry")}
    accepted = [r for r in records if r.get("accepted") is True and r.get("kind") != "resolver-du"]
    if {r.get("kind") for r in accepted} != {"du", "registry-du", "df"} or len(accepted) != 3:
        raise ValueError("resolver native sample incomplete/duplicate")
    expected_lines = [str(values[key + "_kib"]).encode() + b"\t" + path.encode() + b"\n"
                      for key, path in roots.values() if values[key + "_identity"] != "absent"]
    expected_command = ["du", "-sk", *[path for key, path in roots.values()
                                      if values[key + "_identity"] != "absent"]]
    for kind, (key, path) in roots.items():
        record = next(r for r in accepted if r["kind"] == kind)
        if values[key + "_identity"] == "absent":
            if (values["sample_id"] != "initial" or record.get("status") != "not_run_initial_target_absent"
                    or record.get("target_state") != "initial_absent" or values[key + "_kib"] != 0):
                raise ValueError("resolver initial absent proof missing")
        else:
            raw = base64.b64decode(record["stdout_b64"], validate=True)
            expected = str(values[key + "_kib"]).encode() + b"\t" + path.encode() + b"\n"
            # 同一duのrawを両descriptorへ保存し、固定順の行で各値を照合する。
            lines = raw.splitlines(keepends=True)
            if (record.get("exit_code") != 0 or expected not in lines or lines != expected_lines
                    or record.get("command") != expected_command):
                raise ValueError("resolver du raw/value mismatch")
    df = next(r for r in accepted if r["kind"] == "df")
    if df.get("exit_code") != 0 or df.get("command") != ["df", "-k", "."]:
        raise ValueError("resolver df failed")
    raw = base64.b64decode(df["stdout_b64"], validate=True)
    fields = raw.splitlines()
    if len(fields) != 2 or int(fields[1].split()[3]) != values["free_kib"]:
        raise ValueError("resolver df raw mismatch")
    starts = [r["started_monotonic"] for r in records]
    ends = [r["ended_monotonic"] for r in records]
    if (any(type(n) not in (int, float) or not math.isfinite(n) for n in starts + ends)
            or any(a > b for a, b in zip(starts, ends)) or max(ends) - min(starts) > 1):
        raise ValueError("resolver sample exceeded combined one-second budget")
