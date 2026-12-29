"""Narrow extension for the real stdlib method-skip wrapper; no actual edits."""

import ast
from dataclasses import dataclass
import inspect
from pathlib import Path
import sys
from types import FunctionType, MethodType
import unittest

from runner_platform import native_reporter_binding as shared
from runner_platform.collection_join import candidate_source
from runner_platform.common import InventoryError, digest, packed
from runner_platform.inventory import build_inventory, plan_native
from runner_platform.reporter import definition
from runner_platform.sources import checked
from runner_platform.subtests import obligations

SKIP = unittest.skip
SKIP_CODE = SKIP.__code__
SKIP_WRAPPER_CODE = next(code for code in shared.code_members(SKIP_CODE) if code.co_name == "skip_wrapper")


@dataclass(frozen=True, slots=True, eq=False)
class SkipBinding:
    case: unittest.TestCase
    cls: type
    module: object
    method: MethodType
    function: FunctionType
    code: object
    source_id: str
    definition_file: str
    definition_hash: str
    runtime_id: str
    mode: str
    loader: shared.LoadedModule
    wrapped: FunctionType


def bind_case(case, loaded, root):
    function = inspect.getattr_static(type(case), case._testMethodName)
    if type(function) is not FunctionType or function.__code__ is not SKIP_WRAPPER_CODE:
        return shared.bind_case(case, loaded, root)
    original = function.__wrapped__
    node = definition(original, Path(loaded.filename), {})
    relative = Path(loaded.filename).relative_to(root).as_posix()
    return SkipBinding(case, type(case), loaded.module, function.__get__(case, type(case)),
        function, function.__code__, relative + "::" + original.__qualname__, relative,
        digest(ast.dump(node, include_attributes=False).encode()), unittest.TestCase.id(case), loaded.mode, loaded, original)


def verify_binding(binding, root):
    if type(binding) is not SkipBinding:
        return shared.verify_binding(binding, root)
    case, cls, loaded, function, original = binding.case, binding.cls, binding.loader, binding.function, binding.wrapped
    if (type(loaded) is not shared.LoadedModule or unittest.skip is not SKIP or SKIP.__code__ is not SKIP_CODE
            or type(case) is not cls or type(cls) is not type or not issubclass(cls, unittest.TestCase)
            or binding.module is not loaded.module or sys.modules.get(loaded.module.__name__) is not loaded.module
            or loaded.module.__dict__.get(cls.__name__) is not cls):
        raise InventoryError("skip_binding_class_loader")
    for name in shared.DISPATCH:
        if (inspect.getattr_static(cls, name, None) is not inspect.getattr_static(unittest.TestCase, name, None)
                or name in object.__getattribute__(case, "__dict__")):
            raise InventoryError("skip_binding_dispatch")
    # この有限追加経路はhookを持たないmethod decorator fixtureだけに限定する。
    for name in ("setUp", "tearDown", "setUpClass", "tearDownClass"):
        if (name in case.__dict__ or inspect.getattr_static(cls, name) is not inspect.getattr_static(unittest.TestCase, name)):
            raise InventoryError("skip_binding_hook")
    if any(name in loaded.module.__dict__ for name in ("setUpModule", "tearDownModule")):
        raise InventoryError("skip_binding_module_hook")
    if (inspect.getattr_static(cls, case._testMethodName) is not function or case._testMethodName in case.__dict__
            or function.__code__ is not binding.code or binding.code is not SKIP_WRAPPER_CODE
            or function.__globals__ is not unittest.case.__dict__ or function.__wrapped__ is not original
            or type(original) is not FunctionType or original.__globals__ is not loaded.module.__dict__
            or type(binding.method) is not MethodType or binding.method.__self__ is not case
            or binding.method.__func__ is not function or function.__unittest_skip__ is not True
            or len(function.__closure__ or ()) != 1 or function.__code__.co_freevars != ("reason",)
            or type(function.__closure__[0].cell_contents) is not str
            or function.__closure__[0].cell_contents != function.__unittest_skip_why__):
        raise InventoryError("skip_wrapper_exact_identity")
    path = checked(root, root / binding.definition_file)
    node = definition(original, path, {})
    if (str(path) != loaded.filename or path.read_bytes() != loaded.raw or binding.mode != loaded.mode
            or original.__code__ is not shared.direct_method_code(loaded, original, node)
            or digest(ast.dump(node, include_attributes=False).encode()) != binding.definition_hash
            or binding.runtime_id != unittest.TestCase.id(case)):
        raise InventoryError("skip_binding_source_identity")
    return node


def prepare(inventory, policy, plan, suite, bindings, root, unit):
    if not any(type(binding) is SkipBinding for binding in bindings):
        return shared.prepare(inventory, policy, plan, suite, bindings, root, unit)
    # 通常経路は既存prepareを使う。実skip wrapperだけ同じjoinを有界に再計算する。
    if (type(bindings) not in (list, tuple) or not bindings or type(unit) is not dict
            or set(unit) != {"mode", "script", "source_ids"}
            or unit["mode"] != "discover" or unit["script"] != ""
            or type(unit["source_ids"]) not in (list, tuple)
            or any(type(item) is not str for item in unit["source_ids"])):
        raise InventoryError("skip_unit_shape")
    if build_inventory(root) != inventory or packed(plan_native(inventory, policy, plan["host_os"])) != packed(plan):
        raise InventoryError("skip_inventory_policy_plan_recomputation")
    native = {source for source, _ in plan["required_pairs"]}
    selected = set(unit["source_ids"])
    retained = []
    actual = shared.leaves(suite, retained)
    if (not selected or len(selected) != len(unit["source_ids"]) or not selected <= native
            or len(actual) != len(bindings) or len({id(case) for case in actual}) != len(actual)
            or len({id(binding.case) for binding in bindings}) != len(bindings)
            or {binding.source_id for binding in bindings} != selected or len(selected) != len(bindings)):
        raise InventoryError("skip_binding_bijection")
    rows = {row["source_id"]: row for row in inventory["rows"]}
    callsites = {}
    for binding in bindings:
        if not any(binding.case is case for case in actual):
            raise InventoryError("skip_binding_case_identity")
        node = verify_binding(binding, root)
        row = rows[binding.source_id]
        if (row["definition_hash"] != binding.definition_hash or binding.mode != "discover"
                or row["collection_mode"] != binding.mode or obligations(node) != row["subtest_obligations"]):
            raise InventoryError("skip_ast_identity")
        observed = dict(definition_file=binding.definition_file, definition_qualname=binding.function.__qualname__,
            definition_hash=binding.definition_hash, method=binding.source_id.rsplit(".", 1)[1], runtime_id=binding.runtime_id,
            skipped=bool(inspect.getattr_static(binding.cls, "__unittest_skip__", False)
                or getattr(binding.function, "__unittest_skip__", False)),
            expected_failure=bool(getattr(binding.function, "__unittest_expecting_failure__", False)))
        if candidate_source(rows, unit, observed) != binding.source_id:
            raise InventoryError("skip_collection_identity")
        callsites[id(binding.case)] = list(row["subtest_obligations"])
    return root, native, retained, callsites, {}
