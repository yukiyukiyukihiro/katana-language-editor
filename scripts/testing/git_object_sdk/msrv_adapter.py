"""監視プロセスを置き換えず、検証時に同一の観測結果を使う。"""

import os
from pathlib import Path
import re
import time

from . import msrv_files as F
from .msrv_process_snapshot import (
    NS, PROCESS_ARGV, atomic_index, capture_ps, clocks, live_topology, process_rows, seconds_ns, topology,
)
from .msrv_resource_publication import (
    _publish_resource, _wait_ready, original_deadline, publish_resource, sample_bundle, wait_ready,
)
from .msrv_resource_samples import resolver_sample_records, resolver_sample_values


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
