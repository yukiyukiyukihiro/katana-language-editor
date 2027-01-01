"""実行中のイベントと実際の発生元を照合する。"""
import sys
import threading

from .common import InventoryError
from .event_shapes import _event
from .native_reporter_anchors import (
    _ADD_HOLDER_CODE, _GETPROFILE, _HANDLERS, _HOLDER, _SUB, stdlib_identity,
)
from .native_reporter_binding import verify_binding, verify_suite
from .native_reporter_subtests import SubtestTrace
from .native_reporter_values import Snapshot, json_cost


class _Recorder(SubtestTrace):
    def __init__(self, inventory, policy, plan, bindings, root, unit, limits):
        self.inventory, self.policy, self.plan = inventory, policy, plan
        self.bindings, self.root, self.unit, self.limits = bindings, root, unit, limits
        self.by_case = {id(binding.case): binding for binding in bindings}
        self.events, self.errors, self.helpers, self.constructors = [], [], [], {}
        self.pending = {}
        self.overflow = False
        self.complete = True
        self.used_bytes, self.used_nodes, self.pending_peak = 2, 1, 0
        self.owner_frames_peak = 0
        self.constructor_total = 0
        self.thread = threading.get_ident()
        self.snapshot = Snapshot(limits)
        self.profile = self.trace
        self.observed = set()
        self.callback_counts = {}
        self.durations = []
        self.duration_nodes, self.duration_bytes = 1, 2
        self.durations_complete = True
        self.super_callback_counts = {}
        self.super_completed_counts = {}
        self.suites = []

    def error(self, code):
        self.complete = False
        if len(self.errors) < self.limits["diagnostics"]:
            self.errors.append(code)
        else:
            self.overflow = True

    def entry(self, name):
        self.callback_counts[name] = self.callback_counts.get(name, 0) + 1
        if threading.get_ident() != self.thread:
            self.error("callback_thread")
        if _GETPROFILE() is not self.profile:
            self.error("profile_ownership")
        if not stdlib_identity():
            self.error("stdlib_identity")
        for suite in self.suites:
            try:
                verify_suite(suite)
            except InventoryError:
                self.error("suite_dispatch_changed")
        self.prune()

    def append(self, kind, **fields):
        if not self.complete:
            return
        item = dict(seq=len(self.events), kind=kind, **fields)
        try:
            _event(item)
            nodes, size = json_cost(item, self.limits)
            size += bool(self.events)
            if (len(self.events) >= self.limits["events"]
                    or self.used_nodes + nodes > self.limits["json_nodes"]
                    or self.used_bytes + size > self.limits["raw_bytes"]):
                raise ValueError("event_budget")
        except (ValueError, TypeError, UnicodeError, OverflowError):
            self.error("event_budget_or_shape")
            return
        self.used_nodes += nodes
        self.used_bytes += size
        self.events.append(item)

    def bound(self, case, check=False):
        binding = self.by_case.get(id(case))
        if binding is None or binding.case is not case:
            raise ValueError("unbound_callback")
        if check:
            verify_binding(binding, self.root)
        return binding


    def owner(self, holder, result):
        if type(holder) is not _HOLDER:
            raise ValueError("not_standard_holder")
        frame = sys._getframe(1)
        found = False
        try:
            for index in range(self.limits["owner_frames"]):
                if frame is None:
                    break
                self.owner_frames_peak = max(self.owner_frames_peak, index + 1)
                local = frame.f_locals
                if frame.f_code is _ADD_HOLDER_CODE:
                    if local.get("error") is not holder or local.get("result") is not result or not any(local.get("self") is suite for suite in self.suites):
                        raise ValueError("holder_frame_identity")
                    found = True
                elif found and any(frame.f_code is code for code, _, _ in _HANDLERS):
                    if local.get("result") is not result or not any(local.get("self") is suite for suite in self.suites):
                        raise ValueError("handler_frame_identity")
                    scope, key = next((scope, key) for code, scope, key in _HANDLERS if frame.f_code is code)
                    if scope == "class":
                        owner = local.get(key)
                        matches = {binding.source_id.rsplit(".", 1)[0] for binding in self.bindings if binding.cls is owner}
                    else:
                        owner, name = local.get("module"), local.get(key)
                        matches = {binding.definition_file for binding in self.bindings if binding.module is owner
                                   and sys.modules.get(name) is owner and binding.module.__name__ == name}
                    if len(matches) != 1:
                        raise ValueError("holder_owner_unbound")
                    return scope, next(iter(matches))
                frame = frame.f_back
        finally:
            del frame
        raise ValueError("holder_owner_frame_missing")

    def outcome(self, test, outcome, detail, result):
        if type(test) is _HOLDER:
            scope, owner = self.owner(test, result)
            self.append("harness", scope=scope, owner=owner, outcome=outcome, detail=detail)
        elif type(test) is _SUB:
            self.subtest(test.test_case, test, outcome, detail)
        else:
            self.append("outcome", source_id=self.bound(test).source_id, outcome=outcome, detail=detail)
