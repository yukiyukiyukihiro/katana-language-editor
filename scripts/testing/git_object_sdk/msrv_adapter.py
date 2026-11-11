"""Observe the existing watcher; never start a replacement resource watcher."""

from decimal import Decimal, ROUND_FLOOR
import os
from pathlib import Path
import re
import subprocess
import time
import uuid

from . import msrv_files as F

PROCESS_ARGV = ["/bin/ps", "-axo", "pid=,ppid=,pgid=,uid=,state=,lstart=,ucomm="]
NS = 10 ** 9


def seconds_ns(token):
    if not isinstance(token, str) or not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.[0-9]+)?", token):
        raise ValueError("noncanonical monotonic seconds token")
    return int((Decimal(token) * NS).to_integral_value(rounding=ROUND_FLOOR))


def clocks(start, finish, now, budget=2 * NS):
    if (any(type(v) is not int for v in (start, finish, now))
            or not 0 <= start <= finish <= now or now - start > budget):
        raise ValueError("clock reversed/stale/unknown units")


def process_rows(raw):
    rows = {}
    for line in raw.decode("utf-8").splitlines():
        fields = line.split(None, 10)
        if len(fields) != 11 or any(not v.isdecimal() for v in fields[:4]):
            raise ValueError("malformed fixed ps row")
        pid, ppid, pgid, uid = map(int, fields[:4])
        start = " ".join(fields[5:10])
        if pid in rows or not re.fullmatch(r"[A-Z][a-z]{2} [A-Z][a-z]{2} \d{1,2} \d{2}:\d{2}:\d{2} \d{4}", start):
            raise ValueError("duplicate/unknown ps start identity")
        rows[pid] = {"pid": pid, "ppid": ppid, "pgid": pgid, "uid": uid,
                     "state": fields[4], "start": start, "name": fields[10].strip()}
    if not rows or len(rows) > 100000:
        raise ValueError("empty/oversized ps")
    return rows


def topology(rows, receipt, producer_pid=None):
    watcher, timeout, group = (receipt[k] for k in ("watcher_pid", "timeout_pid", "owned_pgid"))
    if any(type(v) is not int or v <= 1 for v in (watcher, timeout, group)) or group != timeout:
        raise ValueError("unknown watcher/timeout group")
    watch, timer = rows[watcher], rows[timeout]
    if (watch["name"] != "bash" or timer["name"] != "gtimeout" or timer["ppid"] != watcher
            or timer["pgid"] != group or watch["pgid"] == group):
        raise ValueError("watcher/timeout ownership mismatch")
    identities = receipt.get("process_identities")
    for row in (watch, timer):
        if row["uid"] != os.getuid() or row["state"][0] not in "RSIDU":
            raise ValueError("foreign/dead watcher/timeout")
        if identities is not None and identities.get(str(row["pid"])) != {
                k: row[k] for k in ("start", "uid", "ppid", "pgid", "name")}:
            raise ValueError("watcher/timeout PID reused")
    required = {watcher, timeout}
    if producer_pid is not None:
        seen, cursor = set(), producer_pid
        while cursor != watcher:
            if cursor in seen or len(seen) >= 128:
                raise ValueError("cyclic producer ancestry")
            seen.add(cursor)
            row = rows[cursor]
            if row["uid"] != os.getuid() or row["pgid"] != group or row["state"][0] not in "RSIDU":
                raise ValueError("producer escapes live timeout group")
            cursor = row["ppid"]
        if timeout not in seen:
            raise ValueError("timeout not producer ancestor")
        required.update(seen)
    return required


def live_topology(rows, receipt, producer_pid=None):
    for pid in topology(rows, receipt, producer_pid):
        os.kill(pid, 0)
        if os.getpgid(pid) != rows[pid]["pgid"]:
            raise ValueError("kernel process group mismatch")


def capture_ps(directory, deadline_ns):
    """checkpoint を呼ばない有限 raw capture で再帰を避ける。"""
    before_mono, before_wall = time.monotonic_ns(), time.time_ns()
    if before_mono >= deadline_ns:
        raise ValueError("original deadline expired before ps")
    group = os.getpgrp()
    directory.mkdir(mode=0o700)
    with (directory / "stdout.raw").open("xb") as stdout, (directory / "stderr.raw").open("xb") as stderr:
        result = subprocess.run(PROCESS_ARGV, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                                env={"PATH": "/usr/bin:/bin", "LANG": "C", "LC_ALL": "C", "TZ": "UTC"},
                                timeout=min(2, (deadline_ns - before_mono) / NS), check=False,
                                start_new_session=False)
    finish_mono, finish_wall = time.monotonic_ns(), time.time_ns()
    clocks(before_mono, finish_mono, time.monotonic_ns())
    clocks(before_wall, finish_wall, time.time_ns())
    if finish_mono >= deadline_ns or os.getpgrp() != group or result.returncode != 0:
        raise ValueError("ps failed/deadline/owned group changed")
    receipt = {"argv": PROCESS_ARGV, "exit_code": result.returncode, "completed": True,
               "started_ns": before_wall, "finished_ns": finish_wall,
               "started_monotonic_ns": before_mono, "finished_monotonic_ns": finish_mono,
               "stdout": F.descriptor(directory / "stdout.raw"),
               "stderr": F.descriptor(directory / "stderr.raw")}
    return F.dump(directory / "process.json", receipt), process_rows(F.read(directory / "stdout.raw"))


def atomic_index(directory, name, value):
    temporary = directory / ("." + name + "-" + uuid.uuid4().hex)
    F.dump(temporary, value)
    target = directory / name
    if target.is_symlink():
        raise ValueError("symlink resource index")
    os.replace(temporary, target)
    fd = os.open(directory, os.O_RDONLY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def sample_bundle(output, sample_id, destination, *, resolver=False):
    paths = sorted((output / "samples").glob(sample_id + "-*"))
    paths.extend(output / "samples" / (sample_id + suffix) for suffix in
                 (".stdout", ".stderr", ".exit.txt", ".kind.txt", ".values.txt", ".phase"))
    if F.read(output / "samples" / (sample_id + ".exit.txt")) != b"0\n":
        raise ValueError("resource sample failed")
    descriptors = [F.descriptor(p) for p in paths]
    records = [F.load(p) for p in paths if p.suffix == ".json"]
    accepted = [r for r in records if r.get("accepted") is True and r.get("exit_code") == 0]
    if resolver:
        resolver_sample_records(records, F.load(output / "samples" / (sample_id + ".stdout")))
    elif {r.get("kind") for r in accepted} != {"du", "df"}:
        # absent target の initial は元 helper の物理 absent 観測を持つ。
        if not (sample_id == "initial" and any(r.get("kind") == "df" for r in accepted)
                and F.load(output / "samples/initial.stdout")["target_identity"] == "absent"):
            raise ValueError("incomplete du/df evidence")
    starts = [seconds_ns(str(r["started_monotonic"])) for r in records]
    finishes = [seconds_ns(str(r["ended_monotonic"])) for r in records]
    if not starts or any(a > b for a, b in zip(starts, finishes)):
        raise ValueError("sample monotonic reversed/missing")
    value = {"sample_id": sample_id, "sample_ns": min(starts), "finished_ns": max(finishes),
             "raw": descriptors, "values": F.load(output / "samples" / (sample_id + ".stdout"))}
    return F.dump(destination, value), value


def publish_resource(frame):
    """元 run.sh の loop 内だけから呼ぶ。du/df/lsof は追加起動しない。"""
    from . import acceptance as A
    output = A.fixed(frame)
    freeze = F.load(frame / "freeze.json")
    marker = output / "frame/generation-attempt-consumed.json"
    generation = F.load(marker) if marker.exists() else None
    identity = {"frame_id": freeze["frame_id"],
                "run_id": generation["run_id"] if generation else "bootstrap-before-generation",
                "controller_files": freeze["controller_files"]}
    return _publish_resource(output, identity, nonce_ready=generation is not None)


def _publish_resource(output, scope_identity, *, nonce_ready, resolver=False):
    context = F.load(output / "watcher-context.json")
    if (set(context) != {"watcher_pid", "timeout_pid", "sample_id"}
            or type(context["watcher_pid"]) is not int or type(context["timeout_pid"]) is not int
            or not re.fullmatch(r"(?:prestart|loop-[1-9][0-9]*)", context["sample_id"])):
        raise ValueError("fixed watcher runtime context missing")
    timeout_pid, sample_id = context["timeout_pid"], context["sample_id"]
    directory = output / "resource-receipts"
    if not directory.exists():
        directory.mkdir(mode=0o700)
    F.safe(directory, directory=True)
    token = F.read(output / "deadline.stdout").decode("ascii").rstrip("\n")
    deadline_ns = seconds_ns(token)
    stamp = uuid.uuid4().hex
    ps_descriptor, rows = capture_ps(directory / (stamp + "-ps"), deadline_ns)
    parent = rows[os.getppid()]
    if parent["name"] != "bash" or parent["pgid"] != os.getpgrp():
        raise ValueError("resource publisher must inherit original watcher group")
    if parent["pid"] != context["watcher_pid"]:
        raise ValueError("runtime context not original watcher parent")
    identity = {"watcher_pid": parent["pid"], "timeout_pid": timeout_pid, "owned_pgid": timeout_pid}
    live_topology(rows, identity)
    identity["process_identities"] = {str(pid): {k: rows[pid][k] for k in
        ("start", "uid", "ppid", "pgid", "name")} for pid in (identity["watcher_pid"], timeout_pid)}
    initial, initial_value = sample_bundle(output, "initial", directory / (stamp + "-initial.json"), resolver=resolver)
    latest, latest_value = sample_bundle(output, sample_id, directory / (stamp + "-latest.json"), resolver=resolver)
    foreign = F.write(directory / (stamp + "-foreign.raw"), F.read(output / "foreign-rust-latest.txt"))
    if F.receipt(foreign):
        raise ValueError("foreign or unknown observation cannot issue receipt")
    foreign_started = int(F.read(output / "foreign-started-ns.txt"))
    foreign_finished = int(F.read(output / "foreign-finished-ns.txt"))
    clocks(foreign_started, foreign_finished, time.monotonic_ns())
    if F.read(output / "foreign-exit.txt") != b"0\n":
        raise ValueError("foreign observation failed")
    native_directory = Path(F.read(output / "foreign-current-dir.txt").decode("utf-8").rstrip("\n"))
    if native_directory.parent != output / "foreign-raw":
        raise ValueError("foreign native raw escaped current watcher")
    native_raw = [F.descriptor(p) for p in F.tree_files(native_directory)]
    foreign_receipt = F.dump(directory / (stamp + "-foreign.json"), {
        "started_monotonic_ns": foreign_started, "finished_monotonic_ns": foreign_finished,
        "ps_raw": F.write(directory / (stamp + "-foreign-ps.raw"), F.read(output / "foreign-ps-latest.raw")),
        "exit": F.write(directory / (stamp + "-foreign-exit.raw"), F.read(output / "foreign-exit.txt")),
        "native_lsof": native_raw,
        "raw": foreign, "classification": "no-foreign-rust",
        "classifications": F.write(directory / (stamp + "-classifications.raw"),
            F.read(output / "foreign-observation-classification.log")
            if (output / "foreign-observation-classification.log").exists() else b""),
        "foreign_observation_timeout_seconds": 0.5})
    receipt = {**identity, "frame_id": scope_identity["frame_id"],
               "run_id": scope_identity["run_id"],
               "deadline_ns": deadline_ns, "deadline_token": token,
               "deadline": F.descriptor(output / "deadline.stdout"),
               "sample_ns": latest_value["sample_ns"], "finished_ns": latest_value["finished_ns"],
               "initial_sample": initial, "latest_sample": latest,
               "watcher_context": F.dump(directory / (stamp + "-context.json"), context),
               "foreign_observation": foreign_receipt, "process_snapshot": ps_descriptor,
               "controller_sha256": F.canonical(scope_identity["controller_files"]),
               "published_ns": time.monotonic_ns()}
    clocks(receipt["sample_ns"], receipt["finished_ns"], receipt["published_ns"])
    if receipt["published_ns"] >= deadline_ns:
        raise ValueError("publication exceeded original deadline")
    if resolver:
        receipt["measurement_kind"] = "resolver-target-and-registry-v1"
    if nonce_ready and not (directory / "nonce.json").exists():
        F.dump(directory / "nonce.json", {"nonce": uuid.uuid4().hex,
               "frame_id": receipt["frame_id"], "run_id": receipt["run_id"],
               "watcher_pid": receipt["watcher_pid"], "timeout_pid": timeout_pid,
               "process_snapshot": ps_descriptor, "deadline": receipt["deadline"]})
    if nonce_ready:
        nonce = F.load(directory / "nonce.json")
        if any(nonce[k] != receipt[k] for k in ("frame_id", "run_id", "watcher_pid", "timeout_pid")):
            raise ValueError("controller nonce identity changed")
        receipt["nonce_receipt"] = F.descriptor(directory / "nonce.json")
    descriptor = F.dump(directory / (stamp + "-resource.json"), receipt)
    if not (directory / "ready.json").exists():
        atomic_index(directory, "ready.json", descriptor)
    atomic_index(directory, "index.json", descriptor)


def original_deadline(receipt, output):
    descriptor = receipt["deadline"]
    if descriptor["path"] != str(output / "deadline.stdout"):
        raise ValueError("original deadline path differs")
    token = F.receipt(descriptor).decode("ascii").rstrip("\n")
    deadline = seconds_ns(token)
    if token != receipt["deadline_token"] or deadline != receipt["deadline_ns"]:
        raise ValueError("original deadline differs")
    return deadline


def wait_ready(frame):
    from .acceptance import fixed
    output = fixed(frame)
    return _wait_ready(output)


def _wait_ready(output):
    deadline = seconds_ns(F.read(output / "deadline.stdout").decode("ascii").rstrip("\n"))
    resources = output / "resource-receipts"
    while not ((resources / "ready.json").exists() and (resources / "index.json").exists()):
        now = time.monotonic_ns()
        if now >= deadline:
            raise ValueError("Cargo startup ready missing at original deadline")
        os.kill(os.getpgrp(), 0)
        if os.getpgid(os.getpgrp()) != os.getpgrp():
            raise ValueError("startup timeout group leader changed")
        context = output / "watcher-context.json"
        if context.exists():
            os.kill(F.load(context)["watcher_pid"], 0)
        time.sleep(min(0.01, (deadline - now) / NS))
    descriptor = F.load(resources / "ready.json")
    receipt = F.receipt_json(descriptor)
    if original_deadline(receipt, output) != deadline or receipt["owned_pgid"] != os.getpgrp():
        raise ValueError("startup ready deadline/group differs")
    ps, rows = capture_ps(output / "startup-ready-ps", deadline)
    live_topology(rows, receipt, os.getpid())
    clocks(receipt["sample_ns"], receipt["finished_ns"], time.monotonic_ns())
    F.dump(output / "startup-ready-receipt.json", {"resource_receipt": descriptor, "process_snapshot": ps})


class FixedAdapter:
    def __init__(self, frame, binding, *, checkpoint_directory="adapter-checkpoints"):
        self.frame, self.binding = frame, dict(binding)
        self.last_mono = self.last_wall = None
        self.identity = None
        self.nonce_used = False
        self.sequence = 0
        if checkpoint_directory not in ("adapter-checkpoints", "bootstrap-checkpoints"):
            raise ValueError("unknown fixed checkpoint directory")
        self.directory = frame / checkpoint_directory
        self.directory.mkdir(mode=0o700)

    def policy(self):
        from .acceptance import ROOT
        return {"owned_root": str(ROOT / "tmp/acceptance/kle-owned-runtime-build-20261022"),
                "timeout_seconds": 600, "free_floor_bytes": 12 * 1024 ** 3,
                "growth_cap_bytes": 6 * 1024 ** 3, "du_df_sample_timeout_seconds": 1,
                "foreign_observation_timeout_seconds": 0.5, "ownership_verified": True,
                "measurement_active": True, "postflight_required": True, "frozen_source_complete": True,
                "raw_pending_verified": True, "plan_verified": True, "frame_consumed": True,
                "output_seal_verified": True}

    def bound(self, frame, binding):
        if frame != self.frame or binding != self.binding:
            raise ValueError("adapter frame/run changed")

    def freeze(self, frame, binding):
        self.bound(frame, binding)
        from .acceptance import complete_freeze
        return complete_freeze(frame, binding)

    def checkpoint(self, phase, frame, binding):
        self.bound(frame, binding)
        from . import acceptance as A
        self.freeze(frame, binding)
        plan = A.derive_plan(frame, binding)
        if plan != F.load(frame / "msrv-plan.json"):
            raise ValueError("independent plan changed")
        if A.classify(F.load(frame / "raw-audit/receipt.json"), plan, binding,
                      A.input_map(frame, A.K.load_contract()), A.raw_argv(frame)) != "awaiting_msrv":
            raise ValueError("producer requires exact pending raw")
        observed = {**self.policy(), **self.resource_checkpoint(phase, frame, binding)}
        F.dump(self.directory / (str(self.sequence - 1) + ".json"), {"phase": phase, "observed": observed})
        return observed

    def resource_checkpoint(self, phase, frame, binding):
        # 本体checkpointのfreeze/plan/raw検査後に呼ぶ同一resource経路を有限fixtureでも検証する。
        self.bound(frame, binding)
        resources = frame.parent / "resource-receipts"
        deadline = (self.identity["deadline_ns"] if self.identity is not None else
                    seconds_ns(F.read(frame.parent / "deadline.stdout").decode("ascii").rstrip("\n")))
        # ready 公開前は観測子を起動しない。元期限と自身の生存だけで条件待ちする。
        while not (resources / "ready.json").exists():
            if time.monotonic_ns() >= deadline:
                raise ValueError("ready not published before original deadline")
            os.kill(os.getppid(), 0)
            os.kill(os.getpgrp(), 0)
            if os.getpgrp() != os.getpgid(os.getppid()):
                raise ValueError("bootstrap owned group changed")
            time.sleep(min(0.01, max(0, (deadline - time.monotonic_ns()) / NS)))
        ready = F.receipt_json(F.load(resources / "ready.json"))
        if original_deadline(ready, frame.parent) != deadline:
            raise ValueError("ready original deadline differs")
        stable_keys = ("watcher_pid", "timeout_pid", "owned_pgid", "process_identities", "deadline_ns")
        if self.identity is not None and {k: ready[k] for k in stable_keys} != self.identity:
            raise ValueError("ready watcher identity changed")
        index_before = F.read(resources / "index.json")
        descriptor = F.decode(index_before)
        receipt = F.receipt_json(descriptor)
        if index_before != F.read(resources / "index.json"):
            raise ValueError("resource index changed while reading")
        now, wall = time.monotonic_ns(), time.time_ns()
        if ((self.last_mono is not None and now < self.last_mono)
                or (self.last_wall is not None and wall < self.last_wall)):
            raise ValueError("clock reversed across checkpoints")
        if (receipt["frame_id"] != binding["frame_id"] or receipt["run_id"] != binding["run_id"]
                or original_deadline(receipt, frame.parent) != deadline or now >= deadline
                or receipt["deadline"] != ready["deadline"]
                or {k: receipt[k] for k in stable_keys} != {k: ready[k] for k in stable_keys}
                or receipt["controller_sha256"] != binding["controller_sha256"]):
            raise ValueError("resource frame/run/deadline/controller mismatch")
        clocks(receipt["sample_ns"], receipt["finished_ns"], now)
        self.last_mono, self.last_wall = now, wall
        samples = {key: F.receipt_json(receipt[key]) for key in
                   ("initial_sample", "latest_sample", "foreign_observation")}
        for sample in samples.values():
            F.refs(sample)
        initial = samples["initial_sample"]["values"]
        latest = samples["latest_sample"]["values"]
        target = Path(self.policy()["owned_root"])
        target_id = f"{F.safe(target, directory=True).stat().st_dev}:{target.stat().st_ino}"
        if (any(type(v[k]) is not int or v[k] < 0 for v in (initial, latest) for k in ("free_kib", "target_kib"))
                or min(initial["free_kib"], latest["free_kib"]) < 12582912
                or latest["target_kib"] > initial["target_kib"] + 6291456
                or latest["target_identity"] != target_id
                or initial["target_identity"] not in ("absent", target_id)):
            raise ValueError("resource floor/growth/target identity mismatch")
        foreign = samples["foreign_observation"]
        clocks(foreign["started_monotonic_ns"], foreign["finished_monotonic_ns"], time.monotonic_ns())
        if foreign["classification"] != "no-foreign-rust" or F.receipt(foreign["raw"]) != b"":
            raise ValueError("foreign observation not clear")
        ps_descriptor, rows = capture_ps(self.directory / (str(self.sequence) + "-ps"), deadline)
        live_topology(rows, receipt, os.getpid())
        ps_receipt = F.receipt_json(ps_descriptor)
        read_mono, read_wall = time.monotonic_ns(), time.time_ns()
        clocks(ps_receipt["started_monotonic_ns"], ps_receipt["finished_monotonic_ns"], read_mono)
        clocks(ps_receipt["started_ns"], ps_receipt["finished_ns"], read_wall)
        if ps_receipt["started_monotonic_ns"] < self.last_mono or ps_receipt["started_ns"] < self.last_wall:
            raise ValueError("clock reversed before process capture")
        self.last_mono, self.last_wall = read_mono, read_wall
        stable = {k: receipt[k] for k in ("watcher_pid", "timeout_pid", "owned_pgid", "process_identities", "deadline_ns")}
        if self.identity is not None and stable != self.identity:
            raise ValueError("watcher identity changed")
        self.identity = stable
        clocks(receipt["sample_ns"], receipt["finished_ns"], read_mono)
        validation_only = {"frozen_source_complete", "raw_pending_verified", "plan_verified", "frame_consumed", "output_seal_verified"}
        resource_policy = {k: v for k, v in self.policy().items() if k not in validation_only}
        observed = {**resource_policy, **{k: receipt[k] for k in ("frame_id", "run_id", "watcher_pid", "timeout_pid",
                    "owned_pgid", "deadline_ns", "sample_ns")}, "process_snapshot": ps_descriptor,
                    "resource_receipt": descriptor}
        self.sequence += 1
        return observed

    def child_nonce(self, frame, binding):
        self.bound(frame, binding)
        if self.nonce_used:
            raise ValueError("child nonce already consumed")
        observed = self.checkpoint("nonce-issuance", frame, binding)
        receipt_path = frame.parent / "resource-receipts/nonce.json"
        resource = F.receipt_json(observed["resource_receipt"])
        descriptor = resource.get("nonce_receipt")
        if descriptor is None or descriptor["path"] != str(receipt_path):
            raise ValueError("nonce not bound to consumed controller receipt")
        receipt = F.receipt_json(descriptor)
        if (receipt["frame_id"] != binding["frame_id"] or receipt["run_id"] != binding["run_id"]
                or any(receipt[k] != self.identity[k] for k in ("watcher_pid", "timeout_pid"))
                or not re.fullmatch(r"[0-9a-f]{32}", receipt["nonce"])):
            raise ValueError("nonce different run or malformed")
        self.nonce_used = True
        issued = {"nonce": receipt["nonce"], "receipt": descriptor}
        F.dump(self.directory / "nonce-consumed.json", issued)
        return issued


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


def resolver_publish_resource(scope):
    scope.verify_sources_configs_plan()
    scope.verify_lock_for_current_role()
    return _publish_resource(scope.output, scope.identity, nonce_ready=True, resolver=True)


def resolver_wait_ready(scope):
    scope.verify_sources_configs_plan()
    scope.verify_lock_for_current_role()
    return _wait_ready(scope.output)


class ResolverResourceAdapter(FixedAdapter):
    def __init__(self, scope):
        self.scope = scope
        super().__init__(scope.frame, scope.binding)

    def policy(self):
        return self.scope.resource_policy

    def freeze(self, frame, binding):
        raise ValueError("SDK freeze is not a resolver operation")

    def child_nonce(self, frame, binding):
        raise ValueError("resolver has no MSRV child nonce")

    def checkpoint(self, phase, frame, binding):
        self.bound(frame, binding)
        self.scope.verify_sources_configs_plan()
        self.scope.verify_lock_for_current_role()
        observed = self.resource_checkpoint(phase, frame, binding)
        receipt = F.receipt_json(observed["resource_receipt"])
        if receipt.get("measurement_kind") != "resolver-target-and-registry-v1":
            raise ValueError("SDK sample cannot satisfy resolver measurement")
        initial, latest = (F.receipt_json(receipt[k]) for k in ("initial_sample", "latest_sample"))
        resolver_sample_values(initial["values"], latest["values"])
        self.scope.retain_checkpoint(phase, observed)
        return observed
