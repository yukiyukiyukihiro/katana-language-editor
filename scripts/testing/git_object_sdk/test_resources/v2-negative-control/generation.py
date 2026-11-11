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


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def canonical_sha(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def load(path):
    def pairs(items):
        value = {}
        for key, item in items:
            if key in value:
                raise ValueError("duplicate JSON key in generation/frame receipt")
            value[key] = item
        return value

    def invalid(value):
        raise ValueError(f"invalid JSON constant: {value}")

    return json.loads(Path(path).read_text(), object_pairs_hook=pairs, parse_constant=invalid)


def commands(target):
    base = ["cargo", "metadata", "--locked", "--format-version", "1"]
    return {"full": base + ["--all-features"], "target": base + ["--filter-platform", target]}


def validate(receipt, frame, root, data, contract_sha, freeze, selection):
    if not all(isinstance(value, dict) for value in (receipt, freeze, selection)):
        raise ValueError("generation receipt/freeze/selection must be objects")
    frame_id = freeze.get("frame_id")
    run_id = receipt.get("run_id")
    target = receipt.get("target")
    if (not isinstance(frame_id, str) or not frame_id or receipt.get("frame_id") != frame_id
            or selection.get("frame_id") != frame_id):
        raise ValueError("generation receipt frame disagreement")
    if (not isinstance(run_id, str) or not re.fullmatch(r"[0-9a-f]{32}", run_id)
            or receipt.get("schema") != SCHEMA or target not in data["targets"]
            or selection.get("selection") != "adopted"
            or selection.get("observation_kind") != "parent_assistant_tool_observation"
            or selection.get("target") != target):
        raise ValueError("generation receipt run/parent target disagreement")
    common = {"frame_id": frame_id, "run_id": run_id, "cwd": str(root.resolve()),
              "target": target, "locked": True,
              "before_sha256": sha(frame / "before.toml"), "after_sha256": sha(frame / "after.toml"),
              "contract_sha256": contract_sha, "source17_sha256": canonical_sha(data["manifest17_after"]),
              "freeze_sha256": sha(frame / "freeze.json"),
              "selection_sha256": sha(frame / "sdk-pin-selection.json")}
    toolchain = receipt.get("toolchain")
    if not isinstance(toolchain, str) or not re.fullmatch(r"\d+\.\d+\.\d+", toolchain):
        raise ValueError("generation receipt exact toolchain required")
    common["toolchain"] = toolchain
    common.update(cfg_sha256=sha(frame / CFG_OUTPUT), context_sha256=sha(frame / CONTEXT_OUTPUT))
    expected_top = set(common) | {"schema", "graphs", "cfg", "command", "exit_code", "metadata_sha256"}
    if set(receipt) != expected_top:
        raise ValueError("generation receipt field set disagreement")
    if any(receipt.get(key) != value or type(receipt.get(key)) is not type(value) for key, value in common.items()):
        raise ValueError("generation receipt is not bound to locked inputs/source/frame")
    require_context(load(frame / CONTEXT_OUTPUT))
    cfg = {**common, "command": cfg_command(target), "output": CFG_OUTPUT, "exit_code": 0}
    record = receipt.get("cfg")
    if (not isinstance(record, dict) or set(record) != set(cfg)
            or any(record.get(key) != value or type(record.get(key)) is not type(value) for key, value in cfg.items())):
        raise ValueError("rustc cfg receipt command/exit/hash/run/source/target disagreement")
    cfg_facts((frame / CFG_OUTPUT).read_text())
    distinct_graphs(frame)
    records = receipt.get("graphs")
    if not isinstance(records, dict) or set(records) != set(OUTPUTS):
        raise ValueError("generation receipt requires both full and target metadata")
    for role, filename in OUTPUTS.items():
        record = records[role]
        if not isinstance(record, dict):
            raise ValueError("generation receipt graph must be an object")
        expected = {**common, "role": role, "output": filename, "command": commands(target)[role],
                    "exit_code": 0, "metadata_sha256": sha(frame / filename)}
        if set(record) != set(expected) or any(record.get(key) != value or type(record.get(key)) is not type(value)
                                               for key, value in expected.items()):
            raise ValueError(f"{role} metadata generation receipt command/exit/hash/run/source disagreement")
        metadata = load(frame / filename)
        if not isinstance(metadata, dict) or metadata.get("workspace_root") != str(root.resolve()):
            raise ValueError("metadata workspace root differs from generating frame")
    target_record = records["target"]
    if (receipt.get("command") != target_record["command"]
            or type(receipt.get("exit_code")) is not int or receipt["exit_code"] != 0
            or receipt.get("metadata_sha256") != target_record["metadata_sha256"]):
        raise ValueError("generation receipt target summary disagreement")
    return target
