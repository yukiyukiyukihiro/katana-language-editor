"""Exact CPython callback edges for the finite, cooperative fixture candidate."""

import contextlib
import unittest
from runner_platform import native_reporter as legacy
from .native_callback_edges import (
    CASE, OUTCOME, GENERATOR, GETFRAME, SUITE, anchor_payload, call_table, edge, identity,
)


class CallerGuard:
    def __init__(self, recorder):
        self.recorder = recorder
        self.rows = []
        self.nodes, self.bytes = 1, 2

    def require(self, condition, reason):
        if not condition:
            raise ValueError(reason)

    def suite_tail(self, frame, result, rows):
        for _ in range(self.recorder.limits["owner_frames"]):
            rows.append(edge(frame, SUITE.run, {"test", "self._handleClassSetUp",
                "self._tearDownPreviousClass", "self._handleModuleFixture", "self._handleModuleTearDown"}))
            suite = frame.f_locals.get("self")
            self.require(any(suite is item for item in self.recorder.suites)
                         and frame.f_locals.get("result") is result, "suite_result_identity")
            frame = frame.f_back
            if frame is not None and frame.f_code is self.recorder.driver_code:
                site = self.recorder.driver_sites.get(frame.f_lasti)
                self.require(site is not None and site[0] == "suite.run"
                             and frame.f_locals.get("suite") is suite
                             and frame.f_locals.get("result") is result
                             and frame.f_locals.get("recorder") is self.recorder, "driver_identity")
                rows.append(dict(code="observe_callback_unit", call=site[0], call_offset=site[1],
                                 frame_offset=frame.f_lasti, opcode=site[2]))
                return
            rows.append(edge(frame, SUITE.__call__, {"self.run"}))
            self.require(frame.f_locals.get("self") is suite, "nested_suite_identity")
            frame = frame.f_back
        raise ValueError("caller_frame_budget")

    def run_tail(self, frame, case, result, rows, target):
        rows.append(edge(frame, CASE.run, target))
        self.require(frame.f_locals.get("self") is case and frame.f_locals.get("result") is result,
                     "run_case_result_identity")
        call = frame.f_back
        rows.append(edge(call, CASE.__call__, {"self.run"}))
        self.require(call.f_locals.get("self") is case
                     and type(call.f_locals.get("args")) is tuple
                     and len(call.f_locals["args"]) == 1 and call.f_locals["args"][0] is result
                     and type(call.f_locals.get("kwds")) is dict and not call.f_locals["kwds"],
                     "call_case_result_identity")
        parent = call.f_back
        self.require(parent is not None and parent.f_locals.get("test") is case, "suite_case_identity")
        self.suite_tail(parent, result, rows)

    def outcome_tail(self, frame, case, result, rows):
        rows.append(edge(frame, GENERATOR, {"_addSkip", "_addError"}))
        outcome = frame.f_locals.get("self")
        self.require(type(outcome) is OUTCOME and outcome.result is result
                     and frame.f_locals.get("test_case") is case
                     and frame.f_locals.get("subTest") is False
                     and case._outcome is outcome, "outcome_case_result_identity")
        exit_frame = frame.f_back
        rows.append(edge(exit_frame, contextlib._GeneratorContextManager.__exit__, {"self.gen.throw"}))
        manager = exit_frame.f_locals.get("self")
        self.require(type(manager) is contextlib._GeneratorContextManager
                     and manager.gen.gi_frame is frame and manager.gen.gi_code is GENERATOR.__code__,
                     "outcome_context_identity")
        parent = exit_frame.f_back
        if parent is not None and parent.f_code is CASE.doCleanups.__code__:
            rows.append(edge(parent, CASE.doCleanups, {"outcome.__exit__"}))
            self.require(parent.f_locals.get("self") is case and parent.f_locals.get("outcome") is outcome,
                         "cleanup_outcome_identity")
            self.run_tail(parent.f_back, case, result, rows, {"self.doCleanups"})
        else:
            self.require(parent is not None and parent.f_locals.get("outcome") is outcome,
                         "run_outcome_identity")
            self.run_tail(parent, case, result, rows, {"outcome.__exit__"})

    def holder_tail(self, frame, holder, result, name, rows):
        rows.append(edge(frame, SUITE._addClassOrModuleLevelException,
                         {"addSkip"} if name == "addSkip" else {"result.addError"}))
        suite = frame.f_locals.get("self")
        self.require(frame.f_locals.get("error") is holder and frame.f_locals.get("result") is result
                     and any(suite is item for item in self.recorder.suites), "holder_exact_identity")
        parent = frame.f_back
        rows.append(edge(parent, SUITE._createClassOrModuleLevelException,
                         {"self._addClassOrModuleLevelException"}))
        self.require(parent.f_locals.get("self") is suite and parent.f_locals.get("result") is result,
                     "holder_creator_identity")
        parent = parent.f_back
        handlers = (SUITE._handleClassSetUp, SUITE._tearDownPreviousClass,
                    SUITE._handleModuleFixture, SUITE._handleModuleTearDown)
        matching = [handler for handler in handlers if parent is not None and parent.f_code is handler.__code__]
        self.require(len(matching) == 1, "holder_handler_exact_code")
        handler = matching[0]
        rows.append(edge(parent, handler, {"self._createClassOrModuleLevelException"}))
        self.require(parent.f_locals.get("self") is suite and parent.f_locals.get("result") is result,
                     "holder_handler_identity")
        # 旧ownerとmodule identityの結合は既存の有界実装をそのまま使う。
        self.recorder.owner(holder, result)
        parent = parent.f_back
        if handler is SUITE._handleModuleTearDown and parent is not None and parent.f_code is SUITE._handleModuleFixture.__code__:
            rows.append(edge(parent, SUITE._handleModuleFixture, {"self._handleModuleTearDown"}))
            self.require(parent.f_locals.get("self") is suite and parent.f_locals.get("result") is result,
                         "module_transition_identity")
            parent = parent.f_back
        self.suite_tail(parent, result, rows)

    def validate(self, name, callback, result):
        case = callback.f_locals.get("test")
        self.require(callback.f_code is getattr(legacy._ObservedResult, name).__code__
                     and callback.f_locals.get("self") is result, "callback_exact_code")
        self.require(type(case) is not legacy._SUB and name != "addSubTest", "outer_subtest_forbidden")
        frame = callback.f_back
        rows = []
        if type(case) is legacy._HOLDER:
            self.require(name in ("addError", "addSkip"), "holder_callback_kind")
            self.holder_tail(frame, case, result, name, rows)
            route = "holder_" + name
        else:
            self.recorder.bound(case)
            if name in ("startTest", "stopTest", "addSuccess"):
                self.run_tail(frame, case, result, rows, {"result." + name})
                route = "run_" + name
            elif name in ("addDuration", "addExpectedFailure", "addUnexpectedSuccess"):
                helper = {"addDuration": CASE._addDuration, "addExpectedFailure": CASE._addExpectedFailure,
                          "addUnexpectedSuccess": CASE._addUnexpectedSuccess}[name]
                rows.append(edge(frame, helper, {name}))
                self.require(frame.f_locals.get("self") is case and frame.f_locals.get("result") is result,
                             "helper_case_result_identity")
                self.run_tail(frame.f_back, case, result, rows, {"self._" + name})
                route = "helper_" + name
            elif name == "addSkip":
                rows.append(edge(frame, unittest.case._addSkip, {"addSkip"}))
                self.require(frame.f_locals.get("test_case") is case and frame.f_locals.get("result") is result,
                             "skip_case_result_identity")
                parent = frame.f_back
                if parent is not None and parent.f_code is CASE.run.__code__:
                    self.run_tail(parent, case, result, rows, {"_addSkip"})
                    route = "decorator_skip_run_addSkip"
                else:
                    self.outcome_tail(parent, case, result, rows)
                    route = "outcome_skip"
            elif name in ("addError", "addFailure"):
                rows.append(edge(frame, unittest.case._addError, {"result." + name}))
                self.require(frame.f_locals.get("test") is case and frame.f_locals.get("result") is result,
                             "error_case_result_identity")
                self.outcome_tail(frame.f_back, case, result, rows)
                route = "outcome_" + name
            else:
                raise ValueError("unknown_callback")
        self.require(len(rows) <= self.recorder.limits["owner_frames"], "caller_frame_budget")
        if len(self.rows) >= self.recorder.limits["events"]:
            raise ValueError("caller_evidence_budget")
        record = dict(callback=name, route=route, edges=rows)
        from runner_platform.native_reporter_values import json_cost
        nodes, size = json_cost(record, self.recorder.limits)
        if self.nodes + nodes > self.recorder.limits["json_nodes"] or self.bytes + size > self.recorder.limits["raw_bytes"]:
            raise ValueError("caller_evidence_budget")
        self.nodes += nodes
        self.bytes += size
        self.rows.append(record)
