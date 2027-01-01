"""Guard-session state and immutable evidence retention for MSRV capture."""

import copy
import os
import time

from . import contract as K
from . import msrv_capture_context as C
from . import msrv_capture_io as IO


class GuardSession:
    def __init__(self, adapter, frame, binding, policy):
        self.adapter, self.frame, self.binding = adapter, frame, binding
        self.policy = policy
        self.identity = None
        self.process_files = {}
        self.process_observations = []
        self.guard_observations = []
        self.guard_files = {}
        self.last_wall_ns = None
        self.last_monotonic_ns = None
        self.last_ps_times = None
        self.nonce_receipt = None

    def retain_files(self, values):
        for path, digest in values.items():
            if path in self.guard_files and self.guard_files[path] != digest:
                raise ValueError("immutable guard receipt reused with different bytes")
            self.guard_files[path] = digest

    def retain_resource(self, observed):
        descriptor = observed["resource_receipt"]
        self.retain_files(IO.receipt_closure(descriptor, self.frame.parent))
        receipt = IO.loads(IO.safe_path(descriptor["path"]).read_bytes())
        for key in ("frame_id", "run_id", "deadline_ns", "sample_ns", "watcher_pid", "timeout_pid", "owned_pgid"):
            if type(receipt[key]) is not type(observed[key]) or receipt[key] != observed[key]:
                raise ValueError("resource receipt identity mismatch")
        for key in ("initial_sample", "latest_sample", "foreign_observation"):
            raw = receipt[key]
            if not isinstance(raw, dict) or set(raw) != {"path", "sha256"}:
                raise ValueError("missing resource sample descriptor")
            self.retain_files(IO.receipt_files(raw, self.frame.parent))
            sample = IO.loads(IO.safe_path(raw["path"]).read_bytes())
            retained = IO.receipt_files(sample, self.frame.parent)
            if not retained:
                raise ValueError("resource sample raw receipts missing")
            self.retain_files(retained)
        self.retain_files(IO.receipt_files(receipt, self.frame.parent))
        self.retain_files(IO.receipt_closure(observed, self.frame.parent))

    def child_nonce(self):
        issued = self.adapter.child_nonce(self.frame, dict(self.binding))
        if not isinstance(issued, dict) or set(issued) != {"nonce", "receipt"}:
            raise ValueError("nonce issuance receipt required")
        self.retain_files(IO.receipt_closure(issued["receipt"], self.frame.parent))
        receipt = IO.loads(IO.safe_path(issued["receipt"]["path"]).read_bytes())
        for key, expected in (("nonce", issued["nonce"]), ("frame_id", self.binding["frame_id"]),
                              ("run_id", self.binding["run_id"])):
            if receipt.get(key) != expected:
                raise ValueError("nonce receipt binding mismatch")
        self.retain_files(IO.receipt_files(receipt, self.frame.parent))
        self.nonce_receipt = issued
        return issued["nonce"]

    def seal_evidence(self):
        if not self.guard_observations or not self.process_observations or self.nonce_receipt is None:
            raise ValueError("checkpoint/process/nonce evidence missing before seal")
        required = {}
        for observation in self.guard_observations:
            required.update(IO.receipt_closure(observation["observed"], self.frame.parent))
        required.update(IO.receipt_closure(self.nonce_receipt["receipt"], self.frame.parent))
        if required != self.guard_files:
            raise ValueError("guard receipt closure missing from final manifest")
        files = {**self.guard_files, **self.process_files}
        if any(IO.sha(path) != digest for path, digest in files.items()):
            raise ValueError("retained receipt changed before final seal")
        return {"guard_observations": copy.deepcopy(self.guard_observations),
                "process_observations": copy.deepcopy(self.process_observations),
                "nonce_receipt": copy.deepcopy(self.nonce_receipt),
                "guard_receipt_files": dict(self.guard_files)}

    def topology(self, observed):
        descriptor = observed["process_snapshot"]
        path = IO.safe_path(descriptor["path"])
        if not path.is_relative_to(self.frame.parent) or IO.sha(path) != descriptor["sha256"]:
            raise ValueError("process snapshot is outside current frame output or changed")
        IO.descriptor(path, IO.JSON_CAP)
        receipt = IO.loads(path.read_bytes())
        if (receipt["argv"] != C.PROCESS_ARGV or type(receipt["exit_code"]) is not int or
                receipt["exit_code"] != 0 or receipt["completed"] is not True):
            raise ValueError("missing actual fixed process-facts capture")
        rows = C.parse_processes(IO.read_observation(receipt))
        now = time.time_ns()
        IO.process_freshness(receipt, now)
        times = (receipt["started_ns"], receipt["finished_ns"])
        if self.last_ps_times is not None and any(a < b for a, b in zip(times, self.last_ps_times)):
            raise ValueError("process capture clock reversed between checkpoints")
        self.last_ps_times = times
        if self.last_wall_ns is not None and now < self.last_wall_ns:
            raise ValueError("wall clock reversed between checkpoints")
        self.last_wall_ns = now
        topology = C.bind_topology(rows, observed, {"pid": os.getpid(), "ppid": os.getppid(),
                                                   "pgid": os.getpgrp(), "uid": os.getuid()})
        for pid, row in topology.items():
            os.kill(pid, 0)
            if os.getpgid(pid) != row["pgid"]:
                raise ValueError("live kernel process group differs from snapshot")
        for raw in (descriptor, receipt["stdout"], receipt["stderr"]):
            raw_path = IO.safe_path(raw["path"])
            if not raw_path.is_relative_to(self.frame.parent) or IO.sha(raw_path) != raw["sha256"]:
                raise ValueError("process facts raw receipt changed")
            self.process_files[str(raw_path)] = raw["sha256"]
        stable = {str(pid): row for pid, row in topology.items()}
        self.process_observations.append({"snapshot": descriptor, "topology": stable})
        return stable

    def checkpoint(self, phase):
        observed = self.adapter.checkpoint(phase, self.frame, dict(self.binding))
        for key, value in self.policy.items():
            if key not in observed or type(observed[key]) is not type(value) or observed[key] != value:
                raise ValueError("outer guard policy differs: " + key)
        if (observed.get("frame_id") != self.binding["frame_id"] or
                observed.get("run_id") != self.binding["run_id"]):
            raise ValueError("outer guard ownership/run mismatch")
        topology = self.topology(observed)
        if os.getpriority(os.PRIO_PROCESS, 0) < 19:
            raise ValueError("producer must inherit nice19")
        now = time.monotonic_ns()
        if self.last_monotonic_ns is not None and now < self.last_monotonic_ns:
            raise ValueError("monotonic clock reversed between checkpoints")
        self.last_monotonic_ns = now
        if (type(observed.get("sample_ns")) is not int or
                not 0 <= now - observed["sample_ns"] <= 2 * 10 ** 9 or
                type(observed.get("deadline_ns")) is not int or
                not now < observed["deadline_ns"] <= now + 600 * 10 ** 9):
            raise ValueError("outer guard measurement/deadline stale")
        identity = {key: observed[key] for key in (*self.policy, "watcher_pid", "timeout_pid", "owned_pgid",
                                                  "frame_id", "run_id", "deadline_ns")}
        identity["topology"] = topology
        if self.identity is not None and identity != self.identity:
            raise ValueError("outer guard identity changed")
        self.identity = identity
        self.retain_resource(observed)
        self.guard_observations.append({"phase": phase, "observed": copy.deepcopy(observed)})
        return observed

    def freeze(self):
        values = self.adapter.freeze(self.frame, dict(self.binding))
        required = {str(C.REPO / "Cargo.lock"), str(self.frame / "msrv-plan.json")}
        required.update(str(self.frame / name) for name in (
            "metadata-full.json", "metadata.json", "target-cfg.txt", "cargo-context.json",
            "before.toml", "after.toml", "baseline.json", "generation.json", "freeze.json",
            "sdk-pin-selection.json", "audit.json"))
        required.add(str(K.DATA_DIR / (K.ACTIVE + ".json")))
        required.update(str(C.REPO / "scripts/testing/git_object_sdk" / name)
                        for name in ("msrv_capture.py", "msrv_capture_context.py", "msrv_capture_io.py",
                                     "msrv_capture_session.py", "msrv_capture_observations.py",
                                     "msrv_capture_sources.py", "msrv_capture_source_plan.py",
                                     "msrv_observation_files.py", "msrv_capture_receipts.py"))
        if not isinstance(values, dict) or not required.issubset(values):
            raise ValueError("outer guard source/frame/lock/contract/plan freeze incomplete")
        for path, digest in values.items():
            if IO.sha(path) != digest:
                raise ValueError("outer guard freeze observation differs")
        if values[str(C.REPO / "Cargo.lock")] != self.binding["lock_sha256"]:
            raise ValueError("actual lock differs from binding")
        bound_files = {"freeze.json": "freeze_sha256", "generation.json": "generation_sha256",
                       "sdk-pin-selection.json": "selection_sha256"}
        if any(values[str(self.frame / name)] != self.binding[key] for name, key in bound_files.items()):
            raise ValueError("frame files differ from binding")
        if self.binding["contract_sha256"] != K.EXPECTED_SHA256:
            raise ValueError("contract differs from fixed active contract")
        return dict(values)
