"""標準呼び出しの命令位置と関数の同一性。"""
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


def anchor_payload():
    return [dict(function=function.__qualname__, filename=code.co_filename,
                 firstline=code.co_firstlineno,
                 calls=[dict(offset=offset, target=value[0], call_offset=value[1], opcode=value[2])
                        for offset, value in sorted(TABLES[id(code)].items())])
            for function, code in CODES]
