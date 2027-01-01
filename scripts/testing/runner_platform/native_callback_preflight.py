"""承認したテストとイベント発生元を結び付ける。"""
import ast
import sys
from pathlib import Path
import threading
from types import FunctionType
import unittest

from runner_platform import native_reporter as legacy
from runner_platform.common import InventoryError
from runner_platform.native_reporter_binding import verify_suite
from runner_platform.native_reporter_retention import CHANNELS

from . import native_callback_callers as callers
from . import native_callback_fixture_catalog as catalog
from .native_callback_binding import verify_binding
from .native_callback_paths import is_fixture_root


def closure_gate(root, inventory, bindings, review, policy):
    if (type(review) is not str or review not in catalog.CATALOG
            or not is_fixture_root(root)):
        raise InventoryError("unreviewed_closure")
    expected = catalog.hashes(review)
    actual = {row["path"]: row["sha256"] for row in inventory["source_manifest"]}
    if actual != expected or len(bindings) > 8 or sum(len(binding.loader.raw) for binding in bindings) > 65536:
        raise InventoryError("closure_source_or_finite_domain")
    if not all(function.__code__ is code for function, code in catalog.DEPENDENCY_CODES):
        raise InventoryError("closure_dependency_code_changed")
    globals_before = []
    for binding in bindings:
        tree = ast.parse(binding.loader.raw)
        if any(isinstance(node, ast.Attribute) and node.attr == "subTest" for node in ast.walk(tree)):
            # 未enter aliasも、この有限候補のreview済み外側closureには入れない。
            if review != "placeholder":
                raise InventoryError("closure_subtest_attribute")
        module = binding.module
        if (module.__dict__.get("unittest") is not unittest or module.__dict__.get("sys") is not sys
                or module.__dict__.get("FunctionType") is not FunctionType):
            raise InventoryError("closure_import_bindings")
        for name in catalog.EXTRA_GLOBALS.get(review, set()):
            value = module.__dict__.get(name)
            if name == "CHANNEL" and (type(value) is not str or value not in CHANNELS):
                raise InventoryError("closure_channel_value")
            if name == "MUTABLE_POLICY" and value is not policy:
                raise InventoryError("closure_policy_identity")
            if name in catalog.DEPENDENCIES and value is not catalog.DEPENDENCIES[name]:
                raise InventoryError("closure_unknown_helper")
            if name.endswith("OUTPUT") and type(value) is not list:
                raise InventoryError("closure_output_type")
            if name.endswith("BUNDLE"):
                if type(value) is not dict or not is_fixture_root(Path(value["root"]).resolve()):
                    raise InventoryError("closure_bundle_root")
            globals_before.append((module, name, value))
        # 実loaderが保持した全ローカル関数を比較し、同値別codeも拒否する。
        from runner_platform.native_reporter_binding import code_members
        compiled = tuple(code_members(binding.loader.compiled))
        for value in module.__dict__.values():
            if type(value) is FunctionType and value.__module__ == module.__name__:
                if value.__globals__ is not module.__dict__ or not any(value.__code__ is code for code in compiled):
                    raise InventoryError("closure_helper_loader_identity")
        for value in vars(binding.cls).values():
            if type(value) in (classmethod, staticmethod):
                value = value.__func__
            if type(value) is FunctionType:
                if getattr(value, "__wrapped__", None) is not None and value.__code__ is not binding.code:
                    raise InventoryError("closure_unknown_decorator")
                if value.__code__ is binding.code:
                    continue
                if value.__globals__ is not module.__dict__ or not any(value.__code__ is code for code in compiled):
                    raise InventoryError("closure_class_helper_identity")
    return expected, globals_before


class _CallbackRecorder(legacy._Recorder):
    def __init__(self, *args):
        super().__init__(*args)
        self.none_checks = []
        self.guard = callers.CallerGuard(self)

    def check_none(self, phase):
        value = legacy._GETPROFILE() is None
        if len(self.none_checks) < self.limits["events"]:
            self.none_checks.append(dict(phase=phase, is_none=value))
        else:
            self.error("profile_check_budget")
        if not value:
            self.error("profile_not_none_" + phase)
        return value

    def entry(self, name):
        self.callback_counts[name] = self.callback_counts.get(name, 0) + 1
        if threading.get_ident() != self.thread:
            self.error("callback_thread")
        self.check_none(name)
        if not callers.identity():
            self.error("stdlib_identity")
        for suite in self.suites:
            try:
                verify_suite(suite)
            except InventoryError:
                self.error("suite_dispatch_changed")

    def subtest(self, *args):
        raise ValueError("outer_subtest_forbidden")

    def bound(self, case, check=False):
        binding = super().bound(case, check=False)
        if check:
            verify_binding(binding, self.root)
        return binding


class _CallbackResult(legacy._ObservedResult):
    def _capture(self, name, action):
        self.recorder.entry(name)
        frame = callers.GETFRAME(1)
        try:
            self.recorder.guard.validate(name, frame, self)
            action()
        except (ValueError, TypeError, AttributeError, KeyError, OSError, UnicodeError) as error:
            self.recorder.error("callback_refused:" + str(error))
            return False
        finally:
            del frame
        return True
