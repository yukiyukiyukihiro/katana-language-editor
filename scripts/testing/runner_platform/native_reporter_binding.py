"""Retained loader evidence and preflight joins for reviewed tiny fixtures."""

import ast
from dataclasses import dataclass
import dis
import inspect
from pathlib import Path
import sys
from types import CodeType, FunctionType, MethodType, ModuleType
import unittest

from .collection_join import candidate_source
from .common import InventoryError, digest, packed
from .inventory import build_inventory, plan_native
from .reporter import definition
from .sources import checked
from .subtests import obligations
from .native_reporter_values import text
from .schema import validate_schema


@dataclass(frozen=True, slots=True, eq=False)
class LoadedModule:
    module: ModuleType
    filename: str
    raw: bytes
    compiled: CodeType
    mode: str


@dataclass(frozen=True, slots=True, eq=False)
class Binding:
    case: unittest.TestCase
    cls: type
    module: ModuleType
    method: MethodType
    function: FunctionType
    code: CodeType
    source_id: str
    definition_file: str
    definition_hash: str
    runtime_id: str
    mode: str
    loader: LoadedModule


def code_members(code):
    yield code
    for item in code.co_consts:
        if type(item) is CodeType:
            yield from code_members(item)


def bind_case(case, loaded, root):
    """The reviewed fixture loader must retain its actual compile/exec record."""
    cls = type(case)
    name = object.__getattribute__(case, "_testMethodName")
    function = inspect.getattr_static(cls, name)
    if type(function) is not FunctionType:
        raise InventoryError("dynamic method descriptor")
    method = function.__get__(case, cls)
    node = definition(function, Path(loaded.filename), {})
    relative = Path(loaded.filename).relative_to(root).as_posix()
    return Binding(case, cls, loaded.module, method, function, function.__code__,
                   relative + "::" + function.__qualname__, relative,
                   digest(ast.dump(node, include_attributes=False).encode()),
                   unittest.TestCase.id(case), loaded.mode, loaded)


DISPATCH = ("run", "__call__", "subTest", "_callSetUp", "_callTestMethod", "_callTearDown",
            "doCleanups", "_callCleanup", "doClassCleanups", "_addError", "_addSkip",
            "_addExpectedFailure", "_addUnexpectedSuccess", "id", "__getattribute__",
            "__init__", "__iter__", "__next__", "__getattr__")

_SUITE_DISPATCH = tuple((name, inspect.getattr_static(unittest.TestSuite, name),
                        getattr(inspect.getattr_static(unittest.TestSuite, name), "__code__", None))
    for name in ("run", "__call__", "__iter__", "countTestCases", "_removeTestAtIndex",
                 "_handleClassSetUp", "_tearDownPreviousClass", "_handleModuleFixture",
                 "_handleModuleTearDown", "_addClassOrModuleLevelException",
                 "_createClassOrModuleLevelException", "_get_previous_module",
                 "__getattribute__"))


def verify_suite(suite):
    if type(suite) is not unittest.TestSuite:
        raise InventoryError("unknown suite implementation")
    attributes = object.__getattribute__(suite, "__dict__")
    if (type(attributes.get("_tests")) is not list
            or any(name in attributes or inspect.getattr_static(type(suite), name) is not expected
                   or getattr(expected, "__code__", None) is not code
                   for name, expected, code in _SUITE_DISPATCH)
            or "__getattr__" in attributes):
        raise InventoryError("suite dispatch override")


def direct_method_code(loaded, function, node):
    # 同じ行のlambdaを含む再帰探索ではなく、AST owner直下の定義codeだけを許可する。
    tree = ast.parse(loaded.raw, filename=loaded.filename)
    owner, name = function.__qualname__.split(".")
    owners = [item for item in tree.body if isinstance(item, ast.ClassDef) and item.name == owner]
    if len(owners) != 1:
        raise InventoryError("ambiguous direct AST owner")
    cls_node = owners[0]
    owner_line = min([cls_node.lineno] + [item.lineno for item in cls_node.decorator_list])
    classes = [code for code in loaded.compiled.co_consts if type(code) is CodeType
               and code.co_name == owner and code.co_qualname == owner
               and code.co_firstlineno == owner_line and code.co_filename == loaded.filename]
    if len(classes) != 1:
        raise InventoryError("ambiguous direct compiled owner")
    method_line = min([node.lineno] + [item.lineno for item in node.decorator_list])
    methods = [code for code in classes[0].co_consts if type(code) is CodeType
               and code.co_name == name and code.co_qualname == owner + "." + name
               and code.co_firstlineno == method_line and code.co_filename == loaded.filename]
    if len(methods) != 1:
        raise InventoryError("ambiguous direct compiled method")
    return methods[0]


def verify_binding(binding, root):
    if type(binding) is not Binding or type(binding.loader) is not LoadedModule:
        raise InventoryError("unknown binding record")
    case, cls, loaded = binding.case, binding.cls, binding.loader
    if (type(cls) is not type or type(case) is not cls or not issubclass(cls, unittest.TestCase)
            or binding.module is not loaded.module or type(loaded.module) is not ModuleType
            or sys.modules.get(loaded.module.__name__) is not loaded.module
            or loaded.module.__dict__.get(cls.__name__) is not cls):
        raise InventoryError("binding object/class/module mismatch")
    for name in DISPATCH:
        if inspect.getattr_static(cls, name, None) is not inspect.getattr_static(unittest.TestCase, name, None):
            raise InventoryError("unknown dispatch override: " + name)
        if name in object.__getattribute__(case, "__dict__"):
            raise InventoryError("instance dispatch override")
    for name in ("setUp", "tearDown", "setUpClass", "tearDownClass"):
        if name in object.__getattribute__(case, "__dict__"):
            raise InventoryError("instance fixture hook override")
        hook = inspect.getattr_static(cls, name)
        standard = inspect.getattr_static(unittest.TestCase, name)
        if hook is standard:
            continue
        if type(hook) in (classmethod, staticmethod):
            hook = hook.__func__
        if (type(hook) is not FunctionType or hook.__globals__ is not loaded.module.__dict__
                or not any(hook.__code__ is code for code in code_members(loaded.compiled))):
            raise InventoryError("unknown fixture hook descriptor/code")
    for name in ("setUpModule", "tearDownModule"):
        hook = loaded.module.__dict__.get(name)
        if hook is not None and (type(hook) is not FunctionType or hook.__globals__ is not loaded.module.__dict__
                or not any(hook.__code__ is code for code in code_members(loaded.compiled))):
            raise InventoryError("unknown module hook")
    name = object.__getattribute__(case, "_testMethodName")
    if name in object.__getattribute__(case, "__dict__"):
        raise InventoryError("instance method override")
    function = inspect.getattr_static(cls, name)
    if (type(function) is not FunctionType or function is not binding.function
            or function.__code__ is not binding.code or function.__globals__ is not loaded.module.__dict__
            or type(binding.method) is not MethodType or binding.method.__self__ is not case
            or binding.method.__func__ is not function
            or not any(binding.code is code for code in code_members(loaded.compiled))):
        raise InventoryError("method/function/code identity mismatch")
    path = checked(root, root / binding.definition_file)
    if (str(path) != loaded.filename or path.read_bytes() != loaded.raw
            or binding.code.co_filename != loaded.filename or binding.mode != loaded.mode):
        raise InventoryError("loader bytes mismatch")
    node = definition(function, path, {})
    if binding.code is not direct_method_code(loaded, function, node):
        raise InventoryError("AST/direct compiled method identity mismatch")
    if digest(ast.dump(node, include_attributes=False).encode()) != binding.definition_hash:
        raise InventoryError("method AST mismatch")
    if binding.runtime_id != unittest.TestCase.id(case):
        raise InventoryError("runtime identity changed")
    return node


def leaves(suite, retained=None):
    retained = [] if retained is None else retained
    if type(suite) is not unittest.TestSuite or any(suite is previous for previous in retained):
        raise InventoryError("unknown or recursive suite")
    verify_suite(suite)
    retained.append(suite)
    result = []
    for case in suite:
        if type(case) is unittest.TestSuite:
            result.extend(leaves(case, retained))
        elif isinstance(case, unittest.TestCase):
            result.append(case)
        else:
            raise InventoryError("unknown suite leaf")
    return result


def prepare(inventory, policy, plan, suite, bindings, root, unit):
    root = Path(root).resolve(strict=True)
    if type(bindings) not in (list, tuple) or not bindings:
        raise InventoryError("empty or unknown bindings")
    if type(unit) is not dict or set(unit) != {"mode", "script", "source_ids"}:
        raise InventoryError("unit shape")
    if unit["mode"] not in ("discover", "main_only") or type(unit["script"]) is not str:
        raise InventoryError("unit mode/script")
    if type(unit["source_ids"]) not in (list, tuple) or any(type(item) is not str for item in unit["source_ids"]):
        raise InventoryError("unit source domain")
    selected = set(unit["source_ids"])
    if not selected or len(selected) != len(unit["source_ids"]):
        raise InventoryError("empty/duplicate unit")
    if build_inventory(root) != inventory:
        raise InventoryError("inventory/source bytes mismatch")
    validate_schema(plan, "native_plan")
    if packed(plan_native(inventory, policy, plan["host_os"])) != packed(plan):
        raise InventoryError("plan differs from recomputation")
    native = {source for source, _ in plan["required_pairs"]}
    if not selected <= native:
        raise InventoryError("foreign/unknown unit source")
    retained_suites = []
    actual = leaves(suite, retained_suites)
    if len({id(case) for case in actual}) != len(actual) or len(actual) != len(bindings):
        raise InventoryError("duplicate or missing suite leaf")
    if (len({id(binding.case) for binding in bindings}) != len(bindings)
            or {binding.source_id for binding in bindings} != selected
            or len(selected) != len(bindings)):
        raise InventoryError("duplicate/missing binding source/object")
    rows = {row["source_id"]: row for row in inventory["rows"]}
    callsites, positions = {}, {}
    for binding in bindings:
        if not any(binding.case is case for case in actual):
            raise InventoryError("binding refers to different instance")
        node = verify_binding(binding, root)
        text(binding.source_id, 4096)
        text(binding.runtime_id, 4096)
        row = rows[binding.source_id]
        if row["definition_hash"] != binding.definition_hash or row["collection_mode"] != binding.mode or binding.mode != unit["mode"]:
            raise InventoryError("source definition/mode mismatch")
        if unit["mode"] == "main_only" and binding.definition_file != unit["script"]:
            raise InventoryError("unit script mismatch")
        if unit["mode"] == "discover" and unit["script"]:
            raise InventoryError("discover unit script must be empty")
        observed = dict(definition_file=binding.definition_file,
                        definition_qualname=binding.function.__qualname__,
                        definition_hash=binding.definition_hash,
                        method=binding.source_id.rsplit(".", 1)[1], runtime_id=binding.runtime_id,
                        skipped=bool(inspect.getattr_static(binding.cls, "__unittest_skip__", False)
                                     or getattr(binding.function, "__unittest_skip__", False)),
                        expected_failure=bool(getattr(binding.function, "__unittest_expecting_failure__", False)))
        if candidate_source(rows, unit, observed) != binding.source_id:
            raise InventoryError("binding source identity mismatch")
        calls = [call for call in ast.walk(node) if isinstance(call, ast.Call)
                 and isinstance(call.func, ast.Attribute) and call.func.attr == "subTest"]
        if obligations(node) != row["subtest_obligations"]:
            raise InventoryError("subtest AST inventory mismatch")
        for obligation in row["subtest_obligations"]:
            text(obligation["callsite"], 4096)
        callsites[id(binding.case)] = [((call.lineno, call.col_offset, call.end_lineno, call.end_col_offset), obligation)
                                     for call, obligation in zip(calls, row["subtest_obligations"])]
        positions[id(binding.case)] = {instruction.offset: (
            instruction.positions.lineno, instruction.positions.col_offset,
            instruction.positions.end_lineno, instruction.positions.end_col_offset)
            for instruction in dis.get_instructions(binding.code, show_caches=True)}
    return root, native, retained_suites, callsites, positions


def input_digests(inventory, policy, plan):
    return {name: digest(packed(value)) for name, value in (
        ("inventory", inventory), ("policy", policy), ("plan", plan))}
