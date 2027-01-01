"""Enumerate real suites without invoking case/suite execution."""

import ast
import inspect
from pathlib import Path
import sys
import unittest

from .collection_contract import SENTINEL, load_context
from .common import InventoryError, digest

_active = None


def definition(function, path, parsed):
    parts = function.__qualname__.split(".")
    if len(parts) != 2:
        raise InventoryError("unknown runtime method qualification")
    owner, method = parts
    if path not in parsed:
        parsed[path] = ast.parse(path.read_bytes(), filename=str(path))
    tree = parsed[path]
    matches = [node for cls in tree.body if isinstance(cls, ast.ClassDef) and cls.name == owner
               for node in cls.body if isinstance(node, ast.FunctionDef) and node.name == method
               and min([node.lineno] + [item.lineno for item in node.decorator_list])
               == function.__code__.co_firstlineno]
    if len(matches) != 1:
        raise InventoryError("unknown runtime method definition")
    return matches[0]


def candidates(suite, root, parsed=None):
    parsed = {} if parsed is None else parsed
    observed = []
    if type(suite) is not unittest.TestSuite:
        raise InventoryError("unknown suite implementation")
    for case in suite:
        if type(case) is unittest.TestSuite:
            observed.extend(candidates(case, root, parsed))
            continue
        if not isinstance(case, unittest.TestCase) or type(case).__name__ == "_FailedTest":
            raise InventoryError("import error or unknown collected object")
        method = case._testMethodName
        function = inspect.unwrap(getattr(type(case), method))
        path = Path(inspect.getsourcefile(function)).resolve(strict=True)
        relative = path.relative_to(root).as_posix()
        node = definition(function, path, parsed)
        observed.append(dict(
            definition_file=relative, definition_qualname=function.__qualname__,
            definition_hash=digest(ast.dump(node, include_attributes=False).encode()),
            method=method, runtime_id=case.id(),
            skipped=bool(getattr(case, "__unittest_skip__", False) or
                         getattr(getattr(type(case), method), "__unittest_skip__", False)),
            expected_failure=bool(getattr(getattr(type(case), method), "__unittest_expecting_failure__", False))))
    return observed


class CollectionRunner:
    def run(self, suite):
        if _active is None or _active["seen"]:
            raise InventoryError("missing or repeated collection runner context")
        _active["candidates"] = candidates(suite, Path(_active["context"]["root"]))
        _active["seen"] = True
        return unittest.TestResult()


def run_main_suite():
    requested = any(arg.startswith("--kle-collect") for arg in sys.argv[1:])
    if not requested and _active is None:
        return unittest.main()
    if len(sys.argv) != 2 or not sys.argv[1].startswith(SENTINEL) or not sys.argv[1][len(SENTINEL):]:
        raise InventoryError("invalid collection argv; refusing normal execution")
    context = load_context(sys.argv[1][len(SENTINEL):])
    if (_active is None or context != _active["context"] or context["mode"] != "main_only"
            or Path(sys.argv[0]) != Path(context["root"]) / context["script"]):
        raise InventoryError("unbound collection hook context")
    # testsRunは0のまま保持し、stdlibの「0件実行」exitを成功receiptに読み替えない。
    unittest.TestProgram(module=sys.modules["__main__"], argv=[sys.argv[0]],
                         testLoader=unittest.TestLoader(), testRunner=CollectionRunner(), exit=False)
