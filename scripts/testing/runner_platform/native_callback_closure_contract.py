"""Closed finite fixture contract, not an arbitrary source approval mechanism."""

import ast
import builtins
from dataclasses import dataclass
import inspect
import marshal
from pathlib import Path
import sys
import threading
from types import CodeType, FunctionType, ModuleType
import unittest

from runner_platform import native_reporter as legacy
from runner_platform.common import InventoryError, digest, packed
from runner_platform.collection_contract import host_os
from runner_platform.native_reporter_binding import Binding, input_digests, prepare, verify_binding
from runner_platform.native_reporter_values import DEFAULT_LIMITS

from . import native_callback_fixture_catalog as catalog

from .native_callback_paths import is_fixture_root
INNER_SOURCES = {
    key: {"scripts/testing/test_inner.py": digest(catalog.CATALOG[key]["test_tiny"].encode())}
    for key in ("plain", "inner_remove_profile", "inner_restore_refusal")
}
MODULE_CLEANUPS = unittest.case._module_cleanups
CASE_FIELDS = {"_testMethodName", "_testMethodDoc", "_outcome", "_subtest", "_cleanups", "_type_equality_funcs"}
EQUALITY = {dict: "assertDictEqual", list: "assertListEqual", tuple: "assertTupleEqual",
            set: "assertSetEqual", frozenset: "assertSetEqual", str: "assertMultiLineEqual"}
STANDARD_HELPERS = tuple((name, value, getattr(value.__func__ if type(value) in (classmethod, staticmethod) else value, "__code__", None))
                         for name, value in vars(unittest.TestCase).items()
                         if type(value) in (FunctionType, classmethod, staticmethod))
BUNDLE_KEYS = {"inventory", "policy", "plan", "suite", "bindings", "root", "unit", "limits"}
_INNER_LEASES = []
IMPORTS = {"unittest": unittest, "sys": sys, "FunctionType": FunctionType, "threading": threading}
MODULE_CALLABLES = tuple((module, name, value, value.__code__ if type(value) is FunctionType else None)
    for module, name in (
        (unittest, "TestCase"), (unittest, "SkipTest"), (unittest, "skip"),
        (unittest, "expectedFailure"), (unittest, "addModuleCleanup"),
        (unittest.case, "_addSkip"), (sys, "setprofile"), (sys, "getprofile"),
        (threading, "Thread"),
    ) for value in (vars(module)[name],))
UNITTEST_CASE = unittest.case


def module_callables():
    if vars(unittest).get("case") is not UNITTEST_CASE:
        refuse("stdlib_module_callable_identity")
    for module, name, value, code in MODULE_CALLABLES:
        if vars(module).get(name) is not value:
            refuse("stdlib_module_callable_identity")
        if type(value) is FunctionType and value.__code__ is not code:
            refuse("stdlib_module_callable_code")


@dataclass(eq=False)
class _OuterOwner:
    frame: object
    nonce: object
    thread: int
    active: bool = False


def _owner(owner=None, *, direct=False):
    from . import native_callback_unit as callback_unit
    current = callback_unit._OWNER
    if owner is None:
        owner = current
    if (type(owner) is not _OuterOwner or current is not owner or not owner.active
            or owner.thread != threading.get_ident()):
        refuse("inner_outer_owner_inactive")
    frame = sys._getframe(1)
    if direct:
        frame = frame.f_back
    else:
        while frame is not None and frame is not owner.frame:
            frame = frame.f_back
    if (frame is not owner.frame or frame is None
            or frame.f_code is not callback_unit.observe_callback_unit.__code__
            or frame.f_locals.get("owner") is not owner):
        refuse("inner_outer_owner_invocation")
    return owner


def _begin_outer(owner):
    from . import native_callback_unit as callback_unit
    frame = sys._getframe(1)
    if (type(owner) is not _OuterOwner or callback_unit._OWNER is not owner
            or owner.active or frame is not owner.frame
            or frame.f_code is not callback_unit.observe_callback_unit.__code__
            or frame.f_locals.get("owner") is not owner):
        refuse("inner_outer_owner_issue")
    owner.active = True


def _end_outer(owner):
    _owner(owner, direct=True)
    if _INNER_LEASES:
        refuse("inner_outer_owner_live_lease")
    owner.active = False
    owner.frame = None


def compiled_digest(code):
    # v0は参照共有フラグを使わず、exec後の参照数差をsource不一致と誤認しない。
    return digest(marshal.dumps(code, 0))


def refuse(reason):
    raise InventoryError("v2_" + reason)


def function_matches(value, code, module, flags=None):
    if (type(value) is not FunctionType or value.__code__ is not code
            or value.__globals__ is not module.__dict__ or value.__name__ != code.co_name
            or value.__qualname__ != code.co_qualname or value.__defaults__ is not None
            or value.__kwdefaults__ is not None or value.__closure__ is not None
            or value.__dict__ != ({} if flags is None else flags)):
        refuse("helper_direct_code_or_state")


def helpers(binding, review, *, initial):
    # ASTの対象はmanifest一致済みliteralだけ。未知sourceの可否判定へ一般化しない。
    loaded, module = binding.loader, binding.module
    if type(module) is not ModuleType:
        refuse("module_type")
    if module.__dict__.get("__builtins__") is not builtins.__dict__:
        refuse("module_builtins_identity")
    # bytesとの対応はdigestで再計算し、runtimeのexact code is検査とは別々に維持する。
    if compiled_digest(loaded.compiled) != compiled_digest(compile(loaded.raw, loaded.filename, "exec", dont_inherit=True)):
        refuse("loader_compiled_source_digest")
    tree = ast.parse(loaded.raw)
    allowed = {"__name__", "__doc__", "__package__", "__loader__", "__spec__", "__file__", "__builtins__"}
    allowed.update(catalog.EXTRA_GLOBALS.get(review, set()))
    if review == "inner_restore_refusal":
        allowed.add("STATE")
        if initial:
            state = module.__dict__.get("STATE")
            if type(state) is not dict or set(state) != {"armed", "refused"} or any(value is not False for value in state.values()):
                refuse("restore_state_initial")
    direct = {code.co_name: code for code in loaded.compiled.co_consts if type(code) is CodeType}
    for node in tree.body:
        if isinstance(node, (ast.Import, ast.ImportFrom)):
            for alias in node.names:
                name = alias.asname or alias.name.split(".")[0]
                allowed.add(name)
                if name not in IMPORTS or module.__dict__.get(name) is not IMPORTS[name]:
                    refuse("helper_import_identity")
        elif isinstance(node, ast.FunctionDef):
            allowed.add(node.name)
            function_matches(module.__dict__.get(node.name), direct[node.name], module)
        elif isinstance(node, ast.ClassDef):
            allowed.add(node.name)
            cls = module.__dict__.get(node.name)
            if type(cls) is not type or cls.__module__ != module.__name__ or cls.__name__ != node.name:
                refuse("class_namespace")
            class_code = direct[node.name]
            methods = {code.co_name: code for code in class_code.co_consts if type(code) is CodeType}
            names = {"__module__", "__doc__", "__firstlineno__", "__static_attributes__", "__dict__", "__weakref__"}
            if issubclass(cls, unittest.TestCase):
                if cls.__bases__ != (unittest.TestCase,):
                    refuse("class_bases")
                names.update(("_class_cleanups", "_classSetupFailed"))
                if not initial:
                    names.add("tearDown_exceptions")
                if review == "class_skip":
                    names.update(("__unittest_skip__", "__unittest_skip_why__"))
                    if vars(cls).get("__unittest_skip__") is not True or vars(cls).get("__unittest_skip_why__") != "class":
                        refuse("class_skip_state")
                if initial and (type(vars(cls).get("_class_cleanups")) is not list
                                or vars(cls)["_class_cleanups"] or vars(cls).get("_classSetupFailed") is not False):
                    refuse("class_cleanup_initial")
            elif cls.__bases__ != (object,):
                refuse("helper_class_bases")
            for method in node.body:
                if not isinstance(method, ast.FunctionDef):
                    continue
                names.add(method.name)
                value = vars(cls).get(method.name)
                decorators = [item.id for item in method.decorator_list if type(item) is ast.Name]
                if (("classmethod" in decorators) != (type(value) is classmethod)
                        or ("staticmethod" in decorators) != (type(value) is staticmethod)):
                    refuse("helper_descriptor")
                if type(value) in (classmethod, staticmethod):
                    value = value.__func__
                if review == "method_skip" and method.name == "test_one":
                    from .native_callback_binding import verify_binding as verify_skip
                    verify_skip(binding, Path(loaded.filename).parents[2])
                    value = binding.wrapped
                flags = {"__unittest_expecting_failure__": True} if review in ("expected", "unexpected") else None
                function_matches(value, methods[method.name], module, flags)
            if set(vars(cls)) - names:
                refuse("class_unapproved_attribute")
    if set(module.__dict__) - allowed:
        refuse("module_unapproved_attribute")


def initial_state(bindings, review):
    module_callables()
    if unittest.case._module_cleanups is not MODULE_CLEANUPS or type(MODULE_CLEANUPS) is not list or MODULE_CLEANUPS:
        refuse("module_cleanup_initial")
    for name, value, code in STANDARD_HELPERS:
        function = value.__func__ if type(value) in (classmethod, staticmethod) else value
        if inspect.getattr_static(unittest.TestCase, name) is not value or getattr(function, "__code__", None) is not code:
            refuse("stdlib_helper_initial")
    for binding in bindings:
        attributes = object.__getattribute__(binding.case, "__dict__")
        if (type(attributes) is not dict or set(attributes) != CASE_FIELDS
                or type(attributes["_testMethodName"]) is not str
                or attributes["_testMethodName"] != binding.source_id.rsplit(".", 1)[1]
                or attributes["_testMethodDoc"] is not None
                or attributes["_outcome"] is not None or attributes["_subtest"] is not None
                or type(attributes["_cleanups"]) is not list or attributes["_cleanups"]):
            refuse("instance_initial_or_helper_shadow")
        equality = attributes["_type_equality_funcs"]
        if (type(equality) is not dict or set(equality) != set(EQUALITY)
                or any(type(value) is not str or value != EQUALITY[key] for key, value in equality.items())):
            refuse("instance_equality_helpers_initial")
        helpers(binding, review, initial=True)


def inner_contract(bundle, *, initial):
    if type(bundle) is not dict or set(bundle) != BUNDLE_KEYS:
        refuse("inner_bundle_shape")
    root = bundle["root"]
    if type(root) is not type(Path()) or root != root.resolve(strict=True) or not is_fixture_root(root):
        refuse("inner_root")
    inventory, policy, plan = (bundle[key] for key in ("inventory", "policy", "plan"))
    if any(type(bundle[key]) is not dict for key in ("inventory", "policy", "plan", "unit", "limits")):
        refuse("inner_input_types")
    manifest = {row["path"]: row["sha256"] for row in inventory["source_manifest"]}
    reviews = [key for key, expected in INNER_SOURCES.items() if manifest == expected]
    if len(reviews) != 1:
        refuse("inner_unreviewed_manifest")
    review = reviews[0]
    bindings = bundle["bindings"]
    if type(bindings) not in (list, tuple) or len(bindings) != 1 or type(bindings[0]) is not Binding:
        refuse("inner_binding_domain")
    expected_unit = dict(mode="discover", script="", source_ids=["scripts/testing/test_inner.py::Sample.test_one"])
    expected_policy = dict(schema_version=1, sources={row["source_id"]:
        dict(classification="P", required_os=[host_os()], positive_os=[host_os()], negative_os=[],
             subtest_obligations=[]) for row in inventory["rows"]})
    if bundle["unit"] != expected_unit or policy != expected_policy or bundle["limits"] != DEFAULT_LIMITS:
        refuse("inner_unit_policy_limits")
    if initial:
        prepare(inventory, policy, plan, bundle["suite"], bindings, root, bundle["unit"])
        initial_state(bindings, review)
    else:
        verify_binding(bindings[0], root)
        helpers(bindings[0], review, initial=False)
    return review, dict(manifest=manifest, input_digests=input_digests(inventory, policy, plan),
                        unit_digest=digest(packed(bundle["unit"])), limits_digest=digest(packed(bundle["limits"])),
                        binding=dict(source_id=bindings[0].source_id, definition_hash=bindings[0].definition_hash,
                                     loader_sha256=digest(bindings[0].loader.raw),
                                     compiled_sha256=compiled_digest(bindings[0].loader.compiled)))


def references(bundle):
    binding = bundle["bindings"][0]
    return (binding, binding.loader, binding.loader.compiled, binding.loader.raw, binding.case, binding.cls,
            binding.module, binding.method, binding.function, binding.code)


def namespaces(bundle):
    binding = bundle["bindings"][0]
    return tuple((owner, tuple(vars(owner).items())) for owner in (binding.module, binding.cls))


@dataclass(frozen=True, eq=False)
class InnerSeal:
    owner: _OuterOwner
    nonce: object
    bundle: dict
    values: tuple
    refs: tuple
    namespaces: tuple
    review: str
    evidence: dict


def seal(bundle):
    owner = _owner()
    review, evidence = inner_contract(bundle, initial=True)
    return InnerSeal(owner, owner.nonce, bundle, tuple(bundle.items()), references(bundle), namespaces(bundle), review, evidence)


def verify_seal(approved, *, initial):
    owner = _owner(approved.owner)
    if approved.nonce is not owner.nonce:
        refuse("inner_seal_owner_nonce")
    bundle = approved.bundle
    if set(bundle) != BUNDLE_KEYS or any(bundle[key] is not value for key, value in approved.values):
        refuse("inner_seal_value_identity")
    if any(value is not expected for value, expected in zip(references(bundle), approved.refs)):
        refuse("inner_seal_binding_loader_identity")
    review, evidence = inner_contract(bundle, initial=initial)
    if review != approved.review or evidence != approved.evidence:
        refuse("inner_seal_digest")
    for owner, values in approved.namespaces:
        if any(vars(owner).get(key) is not value for key, value in values):
            refuse("inner_seal_helper_identity")


def enter(seals):
    owner = _owner()
    if _INNER_LEASES:
        refuse("inner_lease_reentry")
    if any(type(approved) is not InnerSeal or approved.owner is not owner
           or approved.nonce is not owner.nonce for approved in seals):
        refuse("inner_lease_owner")
    _INNER_LEASES.append((owner, tuple(seals), set()))


def leave():
    owner = _owner(direct=True)
    if len(_INNER_LEASES) != 1 or _INNER_LEASES[0][0] is not owner:
        refuse("inner_lease_owner_end")
    _INNER_LEASES.pop()


def invoke(bundle):
    if len(_INNER_LEASES) != 1:
        refuse("inner_bridge_without_outer_lease")
    owner, seals, consumed = _INNER_LEASES[0]
    _owner(owner)
    module_callables()
    matching = [approved for approved in seals if approved.bundle is bundle]
    if len(matching) != 1 or id(matching[0]) in consumed:
        refuse("inner_bridge_unsealed_or_repeated")
    approved = matching[0]
    verify_seal(approved, initial=True)
    consumed.add(id(approved))
    return legacy.observe_suite(**bundle)
