"""Explicit negative-fixture mutations; never used by the observer."""

import builtins
from types import FunctionType
import unittest

from .native_reporter_binding import code_members


def replace_method(binding, function):
    setattr(binding.cls, binding.source_id.rsplit(".", 1)[1], function)


def replace_suite_dispatch(suite, name, function):
    setattr(suite, name, function)


def main_alias(module, compiled, mixin, wrapper):
    class_code = next(code for code in code_members(compiled) if code.co_name == wrapper)
    module.__name__ = "__main__"
    cls = builtins.__build_class__(FunctionType(class_code, module.__dict__), wrapper,
                                  module.__dict__[mixin], unittest.TestCase)
    module.__dict__[wrapper] = cls
    return cls


def cloned_teardown(result):
    original = unittest.TestSuite._tearDownPreviousClass
    code = original.__code__.replace()
    function = FunctionType(code, original.__globals__)
    function(result.recorder.suites[0], None, result)
