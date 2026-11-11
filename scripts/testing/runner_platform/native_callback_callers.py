"""Exact CPython callback edges for the finite, cooperative fixture candidate."""

import ast
import contextlib
import dis
import inspect
import sys
import textwrap
from types import FunctionType
import unittest

from runner_platform import native_reporter as legacy


CASE = unittest.TestCase
SUITE = unittest.TestSuite
OUTCOME = unittest.case._Outcome
GENERATOR = OUTCOME.testPartExecutor.__wrapped__
ANCHORS = (
    (CASE, "run"), (CASE, "__call__"), (CASE, "doCleanups"),
    (CASE, "_addDuration"), (CASE, "_addExpectedFailure"), (CASE, "_addUnexpectedSuccess"),
    (CASE, "_callCleanup"), (CASE, "doClassCleanups"),
    (SUITE, "run"), (SUITE, "__call__"),
    (SUITE, "_addClassOrModuleLevelException"), (SUITE, "_createClassOrModuleLevelException"),
    (SUITE, "_handleClassSetUp"), (SUITE, "_tearDownPreviousClass"),
    (SUITE, "_handleModuleFixture"), (SUITE, "_handleModuleTearDown"),
    (OUTCOME, "testPartExecutor"), (contextlib._GeneratorContextManager, "__exit__"),
    (OUTCOME, "__init__"), (unittest, "skip"),
    (unittest.case, "_addSkip"), (unittest.case, "_addError"),
    (unittest.case, "doModuleCleanups"),
)
BASELINES = tuple((owner, name, inspect.getattr_static(owner, name)) for owner, name in ANCHORS)
FUNCTIONS = tuple(function for _, _, function in BASELINES if type(function) is FunctionType) + (GENERATOR,)
CODES = tuple((function, function.__code__) for function in FUNCTIONS)
GETFRAME = sys._getframe
GETIDENT = legacy.threading.get_ident


def identity():
    return (sys.version_info[:3] == (3, 14, 3) and legacy.stdlib_identity()
            and sys._getframe is GETFRAME and legacy.threading.get_ident is GETIDENT
            and all(inspect.getattr_static(owner, name) is function for owner, name, function in BASELINES)
            and all(function.__code__ is code for function, code in CODES)
            and OUTCOME.testPartExecutor.__wrapped__ is GENERATOR and unittest.case._Outcome is OUTCOME)


def call_table(function):
    lines, first = inspect.getsourcelines(function)
    indent = len(lines[0]) - len(lines[0].lstrip())
    tree = ast.parse(textwrap.dedent("".join(lines)))
    spans = {}
    contexts = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Call):
            span = (first + node.lineno - 1, indent + node.col_offset,
                    first + node.end_lineno - 1, indent + node.end_col_offset)
            spans[span] = ast.unparse(node.func)
        if isinstance(node, ast.With) and any(
                isinstance(item.context_expr, ast.Call)
                and ast.unparse(item.context_expr.func) == "outcome.testPartExecutor" for item in node.items):
            contexts.add((first + node.lineno - 1, indent + node.col_offset,
                          first + node.end_lineno - 1, indent + node.end_col_offset))
            for item in node.items:
                expr = item.context_expr
                contexts.add((first + expr.lineno - 1, indent + expr.col_offset,
                              first + expr.end_lineno - 1, indent + expr.end_col_offset))
    table = {}
    last_call = None
    for instruction in dis.get_instructions(function, show_caches=True):
        pos = instruction.positions
        span = (pos.lineno, pos.col_offset, pos.end_lineno, pos.end_col_offset)
        if instruction.opname in ("CALL", "CALL_KW", "CALL_FUNCTION_EX") and span in spans:
            last_call = (spans[span], instruction.offset, instruction.opname)
            table[instruction.offset] = last_call
        elif instruction.opname == "CACHE" and last_call is not None:
            table[instruction.offset] = last_call
        else:
            last_call = None
        if instruction.opname == "WITH_EXCEPT_START" and span in contexts:
            table[instruction.offset] = ("outcome.__exit__", instruction.offset, instruction.opname)
    return table


TABLES = {id(function.__code__): call_table(function) for function in FUNCTIONS}


def edge(frame, function, targets):
    if frame is None or frame.f_code is not function.__code__:
        raise ValueError("caller_exact_code")
    site = TABLES[id(function.__code__)].get(frame.f_lasti)
    if site is None or site[0] not in targets:
        raise ValueError("caller_exact_call_offset:" + function.__qualname__ + ":" + str(frame.f_lasti))
    return dict(code=function.__qualname__, call=site[0], call_offset=site[1],
                frame_offset=frame.f_lasti, opcode=site[2])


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


def anchor_payload():
    return [dict(function=function.__qualname__, filename=code.co_filename,
                 firstline=code.co_firstlineno,
                 calls=[dict(offset=offset, target=value[0], call_offset=value[1], opcode=value[2])
                        for offset, value in sorted(TABLES[id(code)].items())])
            for function, code in CODES]
