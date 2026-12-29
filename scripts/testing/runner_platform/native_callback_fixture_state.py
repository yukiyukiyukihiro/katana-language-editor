"""実行前の標準関数、承認済みヘルパー、テストの初期状態を検査する。"""
import ast
import builtins
import inspect
import marshal
from pathlib import Path
import sys
import threading
from types import CodeType, FunctionType, ModuleType
import unittest

from runner_platform.common import InventoryError, digest
from . import native_callback_fixture_catalog as catalog


MODULE_CLEANUPS = unittest.case._module_cleanups
CASE_FIELDS = {"_testMethodName", "_testMethodDoc", "_outcome", "_subtest", "_cleanups", "_type_equality_funcs"}
EQUALITY = {dict: "assertDictEqual", list: "assertListEqual", tuple: "assertTupleEqual",
            set: "assertSetEqual", frozenset: "assertSetEqual", str: "assertMultiLineEqual"}
STANDARD_HELPERS = tuple((name, value, getattr(value.__func__ if type(value) in (classmethod, staticmethod) else value, "__code__", None))
                         for name, value in vars(unittest.TestCase).items()
                         if type(value) in (FunctionType, classmethod, staticmethod))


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
