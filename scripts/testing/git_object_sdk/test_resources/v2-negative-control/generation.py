"""Shared, fail-closed dual metadata command/receipt contract; no execution."""

import hashlib
import io
import json
import os
from pathlib import Path
import re
import token
import tokenize

SCHEMA = "kle-sdk-generation-v2"
OUTPUTS = {"full": "metadata-full.json", "target": "metadata.json"}
CFG_OUTPUT = "target-cfg.txt"
CONTEXT_OUTPUT = "cargo-context.json"


def cfg_command(target):
    return ["rustc", "--print", "cfg", "--target", target]


def distinct_graphs(frame):
    if (frame / OUTPUTS["full"]).samefile(frame / OUTPUTS["target"]):
        raise ValueError("full/target metadata must be distinct file entities")


def cargo_context(root, environ):
    environment = {key: value for key, value in environ.items()
                   if key.startswith(("CARGO_", "RUSTC", "RUSTDOC", "RUSTFLAGS", "RUSTUP_TOOLCHAIN"))}
    directories = [root, *root.parents]
    directories.append(Path(environ.get("CARGO_HOME", str(Path.home() / ".cargo"))).resolve())
    candidates = [directory / ".cargo" / name for directory in directories[:-1] for name in ("config", "config.toml")]
    candidates.extend(directories[-1] / name for name in ("config", "config.toml"))
    candidates.extend(directory / name for directory in directories[:-1] for name in ("rust-toolchain", "rust-toolchain.toml"))
    configs = {str(path): sha(path) for path in candidates if os.path.lexists(path)}
    return {"environment": environment, "cargo_config_files": configs}


def require_context(context):
    if (not isinstance(context, dict) or set(context) != {"environment", "cargo_config_files"}
            or not isinstance(context["environment"], dict) or not isinstance(context["cargo_config_files"], dict)):
        raise ValueError("missing Cargo/cfg context evidence")
    if context["environment"] or context["cargo_config_files"]:
        raise ValueError("Cargo/Rust flags/config context unsupported; cfg equivalence unproven")


def parse_cfg(expression):
    try:
        tokens = [item for item in tokenize.generate_tokens(io.StringIO(expression).readline)
                  if item.type not in (tokenize.NEWLINE, tokenize.NL, tokenize.ENDMARKER)]
        if len(tokens) > 4096 or any(item.type not in (token.NAME, token.STRING, token.OP) for item in tokens):
            raise ValueError("unsupported cfg token")
        index = 0
        def take(value=None):
            nonlocal index
            if index == len(tokens) or value is not None and tokens[index].string != value:
                raise ValueError("malformed cfg expression")
            item = tokens[index]
            index += 1
            return item
        def predicate(depth=0):
            if depth > 64:
                raise ValueError("cfg expression nesting limit")
            name = take()
            if name.type != token.NAME or not name.string.isascii():
                raise ValueError("invalid cfg identifier")
            name = name.string
            if index < len(tokens) and tokens[index].string == "(":
                if name not in ("cfg", "all", "any", "not"):
                    raise ValueError("unknown cfg operator")
                take("(")
                args = []
                while index < len(tokens) and tokens[index].string != ")":
                    args.append(predicate(depth + 1))
                    if index < len(tokens) and tokens[index].string != ")":
                        take(",")
                take(")")
                if name in ("cfg", "not") and len(args) != 1:
                    raise ValueError("cfg/not requires one predicate")
                if name == "cfg" and depth != 0:
                    raise ValueError("nested cfg wrapper")
                return (name, args)
            value = None
            if index < len(tokens) and tokens[index].string == "=":
                take("=")
                quoted = take()
                if quoted.type != token.STRING or not quoted.string.startswith('"'):
                    raise ValueError("cfg requires a double quoted string")
                value = json.loads(quoted.string)
                if not isinstance(value, str):
                    raise ValueError("invalid cfg string")
            return ("atom", name, value)
        tree = predicate()
        if index != len(tokens):
            raise ValueError("trailing cfg tokens")
        return tree
    except (tokenize.TokenError, IndentationError, SyntaxError, json.JSONDecodeError) as exc:
        raise ValueError("malformed cfg expression") from exc


def cfg_facts(text):
    facts = set()
    for line in text.splitlines():
        item = parse_cfg(line)
        if item[0] != "atom" or (item[1], item[2]) in facts:
            raise ValueError("invalid/duplicate rustc cfg fact")
        facts.add((item[1], item[2]))
    required = {"target_arch", "target_os", "target_env", "target_vendor", "target_endian", "target_pointer_width"}
    if not required.issubset({name for name, value in facts if value is not None}):
        raise ValueError("incomplete rustc cfg facts")
    return facts


def active_target(expression, target, facts):
    if expression is None:
        return True
    if not isinstance(expression, str):
        raise ValueError("invalid Cargo target expression")
    if re.fullmatch(r"[A-Za-z0-9_]+(?:-[A-Za-z0-9_]+){2,}", expression):
        return expression == target
    tree = parse_cfg(expression)
    if tree[0] != "cfg":
        raise ValueError("Cargo target requires cfg wrapper or exact triple")
    booleans = {"unix", "windows"}
    keys = {"target_arch", "target_os", "target_env", "target_vendor", "target_endian", "target_pointer_width",
            "target_family", "target_feature", "target_has_atomic", "target_abi", "panic"}
    def evaluate(item):
        if item[0] == "atom":
            _, name, value = item
            if value is None and name not in booleans or value is not None and name not in keys:
                raise ValueError(f"unknown/unsupported Cargo cfg predicate: {name}")
            return (name, value) in facts
        values = [evaluate(arg) for arg in item[1]]
        if item[0] in ("cfg", "all"):
            return all(values)
        if item[0] == "any":
            return any(values)
        return not values[0]
    return evaluate(tree)
