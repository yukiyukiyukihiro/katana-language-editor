"""Bounded runnable-class checks, in addition to reviewed source fingerprints."""

import ast
from pathlib import Path

from .ast_inventory import SAFE_BASES, imports, resolve
from .common import ALIASES, InventoryError
from .import_resolution import base_class, shadows_builtin

FORBIDDEN = {"id", "run", "debug", "runTest", "__init__", "__new__", "__call__",
             "__getattribute__", "__getattr__", "__init_subclass__", "__mro_entries__"}


def check(cls, tree, trees, rel, seen):
    key = (rel, cls.name)
    if key in seen:
        return
    seen.add(key)
    if cls.decorator_list:
        raise InventoryError(f"unapproved runnable decorated MRO: {rel}::{cls.name}")
    for node in cls.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and (
                node.name in FORBIDDEN or node.name.startswith("__") and node.name.endswith("__")):
            raise InventoryError(f"unapproved runnable constructor/magic hook: {rel}::{cls.name}.{node.name}")
    _, cases, bindings = imports(tree)
    for base in cls.bases:
        if not isinstance(base, ast.Name) or base.id in cases:
            continue
        if base.id in SAFE_BASES and not shadows_builtin(tree, base.id):
            continue
        parent, parent_tree, target = base_class(base, tree, trees, rel, bindings)
        if parent is None:
            raise InventoryError(f"unresolved class inheritance: {rel}::{cls.name}")
        check(parent, parent_tree, trees, target, seen)


def case_boundaries(root, files):
    trees = {item["path"]: ast.parse((root / item["path"]).read_bytes())
             for item in files if item["path"].startswith("scripts/testing/")
             and item["path"].endswith(".py")}

    for rel, tree in trees.items():
        if not Path(rel).name.startswith("test_"):
            continue
        for cls in (node for node in tree.body if isinstance(node, ast.ClassDef)):
            proven, methods = resolve(cls, tree, trees, rel)
            if proven or rel in ALIASES and cls.name == ALIASES[rel][0]:
                check(cls, tree, trees, rel, set())
