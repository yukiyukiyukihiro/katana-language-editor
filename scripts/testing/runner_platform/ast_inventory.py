"""Conservative TestCase resolution; unsupported generation fails closed."""

import ast

from .definition_paths import source_id
from .common import ALIASES, InventoryError, digest
from .import_resolution import base_class, module_path, passive_dataclass, shadows_builtin, unique_class
from .main_entry import main_entry
from .subtests import _obligations, obligations

FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)
SAFE_BASES = {"object", "bytes", "Exception", "BaseException", "RuntimeError", "ValueError",
              "TypeError", "OSError", "AssertionError", "LookupError", "KeyError"}


def imports(tree):
    modules, cases, bindings = set(), set(), {}
    for node in tree.body:
        if isinstance(node, ast.Import):
            for alias in node.names:
                name = alias.asname or alias.name.split(".")[0]
                modules.discard(name)
                cases.discard(name)
                bindings[name] = (alias.name, None)
                if alias.name == "unittest":
                    modules.add(name)
        elif isinstance(node, ast.ImportFrom):
            for alias in node.names:
                name = alias.asname or alias.name
                modules.discard(name)
                cases.discard(name)
                bindings[name] = ("." * node.level + (node.module or ""), alias.name)
                if node.module == "unittest" and node.level == 0 and alias.name == "TestCase":
                    cases.add(name)
    return modules, cases, bindings


def test_methods(cls):
    return [node for node in cls.body if isinstance(node, FUNCTIONS) and node.name.startswith("test_")]


def resolve(cls, tree, trees, rel, seen=()):
    identity = (rel, cls.name)
    modules, cases, bindings = imports(tree)
    plain_dataclass = passive_dataclass(cls, bindings, test_methods(cls))
    if identity in seen or cls.keywords or cls.decorator_list and not plain_dataclass:
        raise InventoryError(f"cyclic/dynamic class: {rel}::{cls.name}")
    proven, inherited = False, []
    for base in cls.bases:
        if isinstance(base, ast.Name) and base.id in cases or (
                isinstance(base, ast.Attribute) and base.attr == "TestCase"
                and isinstance(base.value, ast.Name) and base.value.id in modules):
            proven = True
            continue
        if isinstance(base, ast.Name) and base.id in SAFE_BASES and not shadows_builtin(tree, base.id):
            continue
        parent, parent_tree, parent_rel = base_class(base, tree, trees, rel, bindings)
        if parent is None:
            raise InventoryError(f"unresolved class inheritance: {rel}::{cls.name}")
        parent_proven, parent_tests = resolve(parent, parent_tree, trees, parent_rel, seen + (identity,))
        proven |= parent_proven
        inherited.extend(parent_tests)
    return proven, inherited + test_methods(cls)


def reject_dynamic(tree, rel, modules, cases, classes):
    parents = {id(child): node for node in ast.walk(tree) for child in ast.iter_child_nodes(node)}
    top = {id(cls) for cls in classes}
    protected = modules | cases | {cls.name for cls in classes}
    for node in ast.walk(tree):
        if isinstance(node, (ast.Import, ast.ImportFrom)) and any(
                (alias.asname or alias.name) in {"load_tests", "pytest_generate_tests", "__getattr__"}
                for alias in node.names):
            raise InventoryError(f"imported dynamic collector: {rel}")
        if isinstance(node, FUNCTIONS):
            if node in tree.body and node.name in protected:
                raise InventoryError(f"test/import binding replaced by function: {rel}")
            if node.name in {"load_tests", "pytest_generate_tests", "__getattr__"} and node in tree.body:
                raise InventoryError(f"dynamic module definitions: {rel}")
            if node.name.startswith("test_") and id(parents.get(id(node))) not in top:
                raise InventoryError(f"nested/module test definition: {rel}")
        if isinstance(node, ast.Name) and isinstance(node.ctx, (ast.Store, ast.Del)) and node.id in protected:
            raise InventoryError(f"test binding reassigned: {rel}:{node.id}")
        if isinstance(node, ast.Name) and isinstance(node.ctx, ast.Store) and node.id in {
                "load_tests", "pytest_generate_tests", "__getattr__"}:
            raise InventoryError(f"dynamic collector binding: {rel}")
        if isinstance(node, (ast.Assign, ast.AnnAssign, ast.AugAssign, ast.Delete)):
            targets = node.targets if isinstance(node, (ast.Assign, ast.Delete)) else [node.target]
            for target in targets:
                root = target
                while isinstance(root, (ast.Attribute, ast.Subscript)):
                    root = root.value
                if isinstance(target, (ast.Attribute, ast.Subscript)) and isinstance(root, ast.Name) and root.id in protected:
                    raise InventoryError(f"test/import attribute mutation: {rel}")
            if any(isinstance(target, ast.Attribute) and target.attr.startswith("test_")
                   or isinstance(target, ast.Name) and target.id.startswith("test_")
                   and isinstance(parents.get(id(node)), ast.ClassDef) for target in targets):
                raise InventoryError(f"dynamic test assignment: {rel}")
            if node in tree.body and isinstance(node, (ast.Assign, ast.AnnAssign)):
                value = node.value
                if value is not None and any(isinstance(child, ast.Name) and child.id in protected for child in ast.walk(value)):
                    raise InventoryError(f"unresolved test/class alias: {rel}")
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name):
            ancestor, in_function = node, False
            while id(ancestor) in parents:
                ancestor = parents[id(ancestor)]
                in_function |= isinstance(ancestor, FUNCTIONS)
            if (node.func.id in {"exec", "eval", "globals", "locals"} and not in_function
                    or node.func.id == "type" and len(node.args) != 1):
                raise InventoryError(f"dynamic test generation: {rel}")
            if node.func.id in {"setattr", "delattr"} and len(node.args) >= 2:
                name = node.args[1]
                target = node.args[0]
                if (isinstance(target, ast.Name) and target.id in protected
                        or not isinstance(name, ast.Constant) or not isinstance(name.value, str) or name.value.startswith("test_")):
                    raise InventoryError(f"dynamic test mutation: {rel}")
        if isinstance(node, ast.ClassDef) and id(node) not in top:
            _, methods = resolve(node, tree, {}, rel)
            if methods:
                raise InventoryError(f"nested inherited tests: {rel}")


def rows_for(tree, rel, trees):
    classes = [node for node in tree.body if isinstance(node, ast.ClassDef)]
    if len({cls.name for cls in classes}) != len(classes):
        raise InventoryError(f"duplicate class binding: {rel}")
    modules, cases, _ = imports(tree)
    for node in tree.body:
        if not isinstance(node, ast.ImportFrom):
            continue
        if any(alias.name == "*" for alias in node.names):
            raise InventoryError(f"unresolved wildcard test imports: {rel}")
        target = module_path("." * node.level + (node.module or ""), rel, trees)
        imported_tree = trees.get(target)
        if imported_tree is not None:
            for alias in node.names:
                imported = unique_class(imported_tree, alias.name, target)
                if imported is not None:
                    proven, _ = resolve(imported, imported_tree, trees, target)
                    if proven:
                        raise InventoryError(f"imported test classes require explicit runtime mapping: {rel}")
    wrapper = main_entry(tree, rel, modules)
    # main wrapperは専用の厳密検査済みなので、nested検査からだけ外す。
    validation_tree = ast.Module(body=[node for node in tree.body if not (
        isinstance(node, ast.If) and wrapper is not None and wrapper in node.body)], type_ignores=[])
    reject_dynamic(validation_tree, rel, modules, cases, classes)
    return [row for cls in classes for row in class_rows(cls, tree, trees, rel, modules)]


def class_rows(cls, tree, trees, rel, modules):
    proven, inherited = resolve(cls, tree, trees, rel)
    methods = test_methods(cls)
    if len(inherited) != len(methods):
        raise InventoryError(f"inherited tests require explicit runtime mapping: {rel}::{cls.name}")
    main_only = rel in ALIASES and cls.name == ALIASES[rel][0]
    if methods and not (proven or main_only):
        raise InventoryError(f"class is not a runnable TestCase: {rel}::{cls.name}")
    rows = []
    for method in methods:
        if isinstance(method, ast.AsyncFunctionDef):
            raise InventoryError(f"async TestCase body is not proven runnable: {rel}::{cls.name}.{method.name}")
        for decorator in method.decorator_list:
            call = decorator.func if isinstance(decorator, ast.Call) else decorator
            if not (isinstance(call, ast.Attribute) and isinstance(call.value, ast.Name)
                    and call.value.id in modules and call.attr in {"skip", "skipIf", "skipUnless", "expectedFailure"}):
                raise InventoryError(f"unresolved test decorator: {rel}::{cls.name}.{method.name}")
        rows.append({"source_id": source_id(rel, f"{cls.name}.{method.name}"),
                     "definition_hash": (context := digest(ast.dump(method, include_attributes=False).encode())),
                     "collection_mode": "main_only" if main_only else "discover",
                     "runtime_aliases": [f"__main__.{ALIASES[rel][1]}.{method.name}"] if main_only else [],
                     "subtest_obligations": _obligations(method, context)})
    return rows
