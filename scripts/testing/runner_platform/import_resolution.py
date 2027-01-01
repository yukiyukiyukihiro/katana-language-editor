"""Pure bounded lookup over declared ASTs; never load target modules."""

import ast
from importlib.util import resolve_name
from pathlib import PurePosixPath

from .common import InventoryError, safe_path

ROOT = PurePosixPath("scripts/testing")
SCOPES = (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda)


def module_path(module, rel, trees):
    if module.startswith("."):
        if not safe_path(rel) or not PurePosixPath(rel).is_relative_to(ROOT):
            raise InventoryError(f"invalid relative import source: {rel}")
        package = ".".join(PurePosixPath(rel).parent.relative_to(ROOT).parts)
        try:
            module = resolve_name(module, package)
        except (ImportError, ValueError) as exc:
            raise InventoryError(f"invalid relative import: {rel}: {module}") from exc
    parts = module.split(".")
    if not all(part.isidentifier() for part in parts):
        raise InventoryError(f"invalid import module: {rel}: {module}")
    path = ROOT.joinpath(*parts)
    for candidate in (path / "__init__.py", path.with_suffix(".py")):
        if candidate.as_posix() in trees:
            return candidate.as_posix()
    return None


def unique_class(tree, symbol, rel):
    matches = [node for node in tree.body
               if isinstance(node, ast.ClassDef) and node.name == symbol]
    if len(matches) > 1:
        raise InventoryError(f"ambiguous class binding: {rel}::{symbol}")
    return matches[0] if matches else None


def imported_class(binding, trees, rel):
    module, symbol = binding
    target = module_path(module, rel, trees)
    tree = trees.get(target)
    cls = unique_class(tree, symbol, target) if tree is not None else None
    return cls, tree, target


def base_class(base, tree, trees, rel, bindings):
    if isinstance(base, ast.Name):
        cls = unique_class(tree, base.id, rel)
        if cls is not None:
            return cls, tree, rel
        if base.id in bindings:
            return imported_class(bindings[base.id], trees, rel)
    raise InventoryError(f"unresolved class inheritance: {rel}")


def shadows_builtin(tree, name):
    pending = list(tree.body)
    while pending:
        node = pending.pop()
        if isinstance(node, SCOPES):
            if getattr(node, "name", None) == name:
                return True
            continue
        if isinstance(node, (ast.Import, ast.ImportFrom)):
            if any((alias.asname or alias.name.split(".")[0]) == name for alias in node.names):
                return True
        if isinstance(node, ast.Name) and isinstance(node.ctx, (ast.Store, ast.Del)) and node.id == name:
            return True
        pending.extend(ast.iter_child_nodes(node))
    return False


def passive_dataclass(cls, bindings, methods):
    if cls.bases or methods:
        return False
    for decorator in cls.decorator_list:
        call = decorator.func if isinstance(decorator, ast.Call) else decorator
        if not isinstance(call, ast.Name) or bindings.get(call.id) != ("dataclasses", "dataclass"):
            return False
    return True
