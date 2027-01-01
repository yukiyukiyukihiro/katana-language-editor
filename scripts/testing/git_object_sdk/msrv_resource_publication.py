"""ウォッチャーの観測値を発行し、期限と所有者を確認する。"""

import os
from pathlib import Path
import re
import time
import uuid

from . import msrv_files as F
from .msrv_process_snapshot import NS, atomic_index, capture_ps, clocks, live_topology, seconds_ns
from .msrv_resource_samples import resolver_sample_records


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
