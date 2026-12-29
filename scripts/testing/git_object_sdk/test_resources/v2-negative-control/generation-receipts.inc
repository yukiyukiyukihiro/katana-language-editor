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
