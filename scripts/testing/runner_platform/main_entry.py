"""Recognize only the five reviewed main-only entry structures."""

import ast

from .common import ALIASES, InventoryError


def main_entry(tree, rel, modules, require_collection_hook=False):
    if rel not in ALIASES:
        if require_collection_hook:
            raise InventoryError(f"unknown main-only collection script: {rel}")
        return None
    mixin, wrapper = ALIASES[rel]
    guards = [node for node in tree.body if isinstance(node, ast.If) and
              ast.dump(node.test) == ast.dump(ast.parse("__name__ == '__main__'", mode="eval").body)]
    if len(guards) != 1 or guards[0].orelse or len(guards[0].body) != 4:
        raise InventoryError(f"main-only guard changed: {rel}")
    guard = guards[0]
    definition = next((node for node in tree.body if isinstance(node, ast.ClassDef) and node.name == mixin), None)
    if definition is None or definition.lineno >= guard.lineno:
        raise InventoryError(f"main-only mixin not defined before entry: {rel}")
    for module in modules:
        if not any(isinstance(node, ast.Import) and node.lineno < definition.lineno
                   and any(alias.name == "unittest" and (alias.asname or "unittest") == module
                           for alias in node.names) for node in tree.body):
            raise InventoryError(f"main-only unittest binding not defined before entry: {rel}")
    import_node, platform_call, cls, main_call = guard.body
    expected_import = ast.parse(
        "from workspace_content_oracle_producer.platforms import require_controller_platform").body[0]
    expected_call = ast.parse("require_controller_platform()").body[0]
    if ast.dump(import_node) != ast.dump(expected_import) or ast.dump(platform_call) != ast.dump(expected_call):
        raise InventoryError(f"main-only platform binding changed: {rel}")
    if not isinstance(cls, ast.ClassDef) or cls.name != wrapper or cls.decorator_list or cls.keywords:
        raise InventoryError(f"main-only wrapper changed: {rel}")
    expected_bases = [[ast.dump(ast.Name(id=mixin, ctx=ast.Load())),
                       ast.dump(ast.parse(f"{module}.TestCase", mode="eval").body)] for module in modules]
    if [ast.dump(base) for base in cls.bases] not in expected_bases or any(
            not isinstance(node, ast.Pass) and not (isinstance(node, ast.Expr)
            and isinstance(node.value, ast.Constant) and isinstance(node.value.value, str)) for node in cls.body):
        raise InventoryError(f"main-only inheritance/body changed: {rel}")
    expected_main = [ast.dump(ast.parse(f"{module}.main()").body[0]) for module in modules]
    hook = ast.dump(main_call) == ast.dump(ast.parse("run_main_suite()").body[0])
    if require_collection_hook and not hook:
        raise InventoryError(f"mandatory collection hook missing before launch: {rel}")
    if hook:
        expected_hook = ast.dump(ast.parse("from runner_platform.reporter import run_main_suite").body[0])
        bindings = [node for node in tree.body if isinstance(node, ast.ImportFrom)
                    and ast.dump(node) == expected_hook and node.lineno < definition.lineno]
        imports = [node for node in ast.walk(tree) if isinstance(node, (ast.Import, ast.ImportFrom))
                   and any((alias.asname or alias.name.split(".")[0]) == "run_main_suite"
                           for alias in node.names)]
        if len(bindings) != 1 or imports != bindings or any(
                isinstance(node, (ast.FunctionDef, ast.ClassDef)) and node.name == "run_main_suite"
                or isinstance(node, ast.Name) and isinstance(node.ctx, (ast.Store, ast.Del))
                and node.id == "run_main_suite" for node in ast.walk(tree)):
            raise InventoryError(f"collection helper binding changed: {rel}")
    elif ast.dump(main_call) not in expected_main:
        raise InventoryError(f"main-only runnable entry changed: {rel}")
    calls = [node for node in ast.walk(tree) if isinstance(node, ast.Call)
             and isinstance(node.func, ast.Attribute) and node.func.attr == "main"
             and isinstance(node.func.value, ast.Name) and node.func.value.id in modules]
    if calls != ([] if hook else [main_call.value]):
        raise InventoryError(f"main-only duplicate or unreachable main: {rel}")
    hook_calls = [node for node in ast.walk(tree) if isinstance(node, ast.Call)
                  and isinstance(node.func, ast.Name) and node.func.id == "run_main_suite"]
    if hook_calls != ([main_call.value] if hook else []):
        raise InventoryError(f"duplicate collection hook: {rel}")
    if any(isinstance(node, ast.ClassDef) and node.name == wrapper and node is not cls for node in ast.walk(tree)):
        raise InventoryError(f"main-only duplicate wrapper: {rel}")
    for node in tree.body:
        if node is guard or isinstance(node, (ast.Import, ast.ImportFrom, ast.ClassDef,
                                               ast.FunctionDef, ast.AsyncFunctionDef, ast.Assign, ast.AnnAssign)):
            continue
        if isinstance(node, ast.Expr) and isinstance(node.value, ast.Constant):
            continue
        raise InventoryError(f"unsupported main-only module control flow: {rel}")
    return cls
