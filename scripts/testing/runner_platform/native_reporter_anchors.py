"""観測中に置き換えを許さない標準ライブラリの参照。"""
import contextlib
import inspect
import sys
from types import FunctionType
import unittest


_CASE = unittest.TestCase
_SUITE = unittest.TestSuite
_RESULT = unittest.TestResult
_SUB = unittest.case._SubTest
_CHAIN = unittest.case._OrderedChainMap
_HOLDER = unittest.suite._ErrorHolder
_WRAPPER = _CASE.subTest
_GENERATOR = _WRAPPER.__wrapped__
_CONSTRUCTOR = _SUB.__init__
_GETPROFILE = sys.getprofile
_SETPROFILE = sys.setprofile
_BASELINES = tuple((owner, name, inspect.getattr_static(owner, name)) for owner, names in (
    (_CASE, ("run", "__call__", "subTest", "_callTestMethod", "_callSetUp", "_callTearDown", "doCleanups")),
    (_SUITE, ("run", "__call__", "_addClassOrModuleLevelException", "_createClassOrModuleLevelException",
              "_handleClassSetUp", "_tearDownPreviousClass", "_handleModuleFixture", "_handleModuleTearDown")),
    (_SUB, ("__init__",)),
    (_RESULT, ("startTest", "stopTest", "addSuccess", "addFailure", "addError", "addSkip",
               "addExpectedFailure", "addUnexpectedSuccess", "addSubTest", "addDuration")),
    (contextlib._GeneratorContextManager, ("__enter__", "__exit__"))) for name in names)
_CODES = tuple((function, function.__code__) for _, _, function in _BASELINES if type(function) is FunctionType) + ((_GENERATOR, _GENERATOR.__code__),)
_HANDLERS = tuple((getattr(_SUITE, name).__code__, scope, local) for name, scope, local in (
    ("_handleClassSetUp", "class", "currentClass"), ("_tearDownPreviousClass", "class", "previousClass"),
    ("_handleModuleFixture", "module", "currentModule"), ("_handleModuleTearDown", "module", "previousModule")))
_ADD_HOLDER_CODE = _SUITE._addClassOrModuleLevelException.__code__
_WRAPPER_CODE, _GENERATOR_CODE, _CONSTRUCTOR_CODE = _WRAPPER.__code__, _GENERATOR.__code__, _CONSTRUCTOR.__code__


def stdlib_identity():
    return (all(inspect.getattr_static(owner, name) is function for owner, name, function in _BASELINES)
            and all(function.__code__ is code for function, code in _CODES)
            and _WRAPPER.__wrapped__ is _GENERATOR and unittest.case._SubTest is _SUB
            and unittest.case._OrderedChainMap is _CHAIN and unittest.suite._ErrorHolder is _HOLDER
            and sys.getprofile is _GETPROFILE and sys.setprofile is _SETPROFILE)
