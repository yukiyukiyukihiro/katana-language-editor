"""Retained loader evidence and preflight joins for reviewed tiny fixtures."""

import ast
import dis
import inspect
from pathlib import Path
import unittest

from .collection_join import candidate_source
from .common import InventoryError, digest, packed
from .inventory import build_inventory, plan_native
from .subtests import obligations
from .native_reporter_values import text
from .native_reporter_identity import (
    Binding, DISPATCH, LoadedModule, bind_case, code_members,
    direct_method_code, verify_binding, verify_suite,
)
from .schema import validate_schema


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
