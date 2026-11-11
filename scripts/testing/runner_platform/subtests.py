"""Bounded literal interpretation, never eval or execution of test code."""

import ast

from .common import digest, packed


def _replace(node, env, seen=()):
    if isinstance(node, ast.Name) and node.id in env:
        if node.id in seen:
            raise ValueError("cyclic literal binding")
        return _replace(env[node.id], env, seen + (node.id,))
    return node


def _literal(node, env):
    node = _replace(node, env)
    if isinstance(node, ast.Constant):
        return node.value
    if isinstance(node, (ast.List, ast.Tuple)):
        return [_literal(item, env) for item in node.elts]
    if isinstance(node, ast.Dict):
        return {_literal(key, env): _literal(value, env) for key, value in zip(node.keys, node.values)}
    if isinstance(node, ast.JoinedStr):
        return "".join(str(_literal(item.value, env)) if isinstance(item, ast.FormattedValue)
                       else item.value for item in node.values)
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        return -_literal(node.operand, env)
    if isinstance(node, ast.BinOp):
        left, right = _literal(node.left, env), _literal(node.right, env)
        if isinstance(node.op, ast.Mult) and type(right) is int and 0 <= right <= 8192:
            return left * right
        if isinstance(node.op, ast.Add):
            return left + right
        if isinstance(node.op, ast.Pow) and type(left) is int and type(right) is int and 0 <= right <= 1024:
            return left ** right
    if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id == "len" and len(node.args) == 1:
        return len(_literal(node.args[0], env))
    raise ValueError("not a literal")


def _elements(node, env):
    node = _replace(node, env)
    if isinstance(node, (ast.List, ast.Tuple)):
        return node.elts
    if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id == "range" and not node.keywords:
        values = range(*[_literal(arg, env) for arg in node.args])
        if len(values) <= 256:
            return [ast.Constant(value=value) for value in values]
    raise ValueError("unresolved iterable")


def _bind(target, value, env):
    if isinstance(target, ast.Name):
        env[target.id] = value
    elif isinstance(target, (ast.Tuple, ast.List)):
        values = _elements(value, env)
        if len(values) != len(target.elts):
            raise ValueError("destructuring mismatch")
        for child, item in zip(target.elts, values):
            _bind(child, item, env)
    else:
        raise ValueError("unsupported binding")


def _jsonable(value):
    if isinstance(value, bytes):
        return {"$bytes": value.hex()}
    if isinstance(value, list):
        return [_jsonable(item) for item in value]
    if isinstance(value, dict):
        return {str(key): _jsonable(item) for key, item in value.items()}
    return value


def obligations(method):
    return _obligations(method)


def _obligations(method, context=None):
    if context is None:
        parents = {id(child): node for node in ast.walk(method) for child in ast.iter_child_nodes(node)}
        calls = [node for node in ast.walk(method) if isinstance(node, ast.Call)
                 and isinstance(node.func, ast.Attribute) and node.func.attr == "subTest"]
        context = digest(ast.dump(method, include_attributes=False).encode())
    else:
        calls = [node for node in ast.walk(method) if isinstance(node, ast.Call)
                 and isinstance(node.func, ast.Attribute) and node.func.attr == "subTest"]
        if not calls:
            return []
        parents = {id(child): node for node in ast.walk(method) for child in ast.iter_child_nodes(node)}
    result = []
    for index, call in enumerate(calls):
        loops, parent = [], call
        while id(parent) in parents:
            parent = parents[id(parent)]
            if isinstance(parent, (ast.For, ast.AsyncFor)):
                loops.append(parent)
        env = {node.targets[0].id: node.value for node in method.body
               if isinstance(node, ast.Assign) and len(node.targets) == 1
               and isinstance(node.targets[0], ast.Name) and node.lineno < call.lineno}
        cases = []
        try:
            for node in ast.walk(method):
                if getattr(node, "lineno", call.lineno) >= call.lineno:
                    continue
                if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and isinstance(node.func.value, ast.Name):
                    if node.func.value.id in env and node.func.attr in {
                            "append", "extend", "insert", "remove", "pop", "clear", "sort", "reverse", "update", "setdefault"}:
                        raise ValueError("literal iterable mutated")
                if isinstance(node, (ast.AugAssign, ast.AnnAssign)) and isinstance(node.target, ast.Name) and node.target.id in env:
                    raise ValueError("literal iterable rebound")
            environments = [env]
            for loop in reversed(loops):
                expanded = []
                for binding in environments:
                    for value in _elements(loop.iter, binding):
                        updated = dict(binding)
                        _bind(loop.target, value, updated)
                        expanded.append(updated)
                if not expanded or len(expanded) > 256:
                    raise ValueError("empty or unbounded subTest iterable")
                environments = expanded
            if call.args or any(keyword.arg is None for keyword in call.keywords):
                raise ValueError("dynamic subTest arguments")
            for binding in environments:
                parameters = {keyword.arg: _jsonable(_literal(keyword.value, binding)) for keyword in call.keywords}
                cases.append(packed(parameters).decode())
            if not cases or len(set(cases)) != len(cases):
                raise ValueError("ambiguous repeated subTest parameters")
        except (ValueError, TypeError, KeyError, OverflowError):
            cases = []
        result.append({"callsite": f"{index}:{ast.unparse(call)}", "context_hash": context,
                       "cases": sorted(cases), "resolution": "literal" if cases else "unresolved"})
    return result
