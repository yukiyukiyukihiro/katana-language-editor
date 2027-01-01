"""Original AST-only normalization helpers, outside runnable test classes."""

import ast


class RestoreInventoryCalls(ast.NodeTransformer):
    def visit_Call(self, node):
        self.generic_visit(node)
        if isinstance(node.func, ast.Name) and node.func.id == 'git_inventory':
            node.args = []
        return node


class RestoreCallerAPI(ast.NodeTransformer):
    def visit_Call(self, node):
        self.generic_visit(node)
        if isinstance(node.func, ast.Attribute) and node.func.attr == 'git_inventory':
            node.args = []
        if isinstance(node.func, ast.Name) and node.func.id == 'probe' and len(node.args) == 1 \
                and isinstance(node.args[0], ast.Lambda) and isinstance(node.args[0].body, ast.Call) \
                and isinstance(node.args[0].body.func, ast.Attribute) \
                and node.args[0].body.func.attr == 'git_inventory':
            node.args[0] = node.args[0].body.func
        return node
