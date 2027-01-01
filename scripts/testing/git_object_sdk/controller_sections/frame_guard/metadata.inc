

def record_command_output(frame, result, role="target"):
    prefix = "metadata-command" if role == "target" else "metadata-full-command"
    with (frame / (prefix + ".stderr.log")).open("xb") as stream:
        stream.write(result.stderr)
    if result.returncode != 0:
        with (frame / (prefix + ".failed.stdout.log")).open("xb") as stream:
            stream.write(result.stdout)


def generation_contract(repo):
    path = regular(require_actual_engine(repo) / "generation.py")
    spec = importlib.util.spec_from_file_location("kle_sdk_generation_contract", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def consume_attempt(frame, repo):
    run_id = uuid.uuid4().hex
    value = {"frame": str(frame), "repo": str(repo), "state": "consumed", "run_id": run_id}
    with (frame / "generation-attempt-consumed.json").open("x", encoding="utf-8") as stream:
        json.dump(value, stream, sort_keys=True)
    return run_id


def verify_consumed_attempt(frame, repo, generation):
    path = regular(frame / "generation-attempt-consumed.json")
    value = generation_contract(repo).load(path)
    expected = {"frame": str(frame), "repo": str(repo), "state": "consumed", "run_id": generation["run_id"]}
    if value != expected or not re.fullmatch(r"[0-9a-f]{32}", generation["run_id"]):
        raise ValueError("generation attempt marker/run binding disagreement")
    return digest(path)


def generate_metadata(frame, repo):
    require_niceness(os.getpriority(os.PRIO_PROCESS, 0))
    frame = regular(frame / "before.toml").parent
    repo = regular(repo / "Cargo.toml").parent
    shared = generation_contract(repo)
    shared.bound_controller_root(repo, frame)
    marker = shared.load(regular(frame / "generation-attempt-consumed.json"))
    run_id = marker["run_id"]
    verify_consumed_attempt(frame, repo, {"run_id": run_id})
    with (frame / "metadata-generation-started.json").open("x", encoding="utf-8") as stream:
        json.dump({"run_id": run_id, "state": "started-once"}, stream, sort_keys=True)
    snapshot = verify(frame, repo)
    if digest(regular(repo / "Cargo.lock")) != digest(regular(frame / "after.toml")):
        raise ValueError("actual Cargo.lock differs from the parent-supplied after lock")
    for name in ("metadata-full.json", "metadata.json", "generation.json", "target-cfg.txt", "cargo-context.json", "cfg-failure.json"):
        if os.path.lexists(frame / name):
            raise ValueError(f"metadata output already exists: {name}")
    selection = shared.load(regular(frame / "sdk-pin-selection.json"))
    package = require_actual_engine(repo)
    data = json.loads(regular(package / "contracts" / CONTRACT_FILE).read_text(encoding="utf-8"))
    target = selection.get("target")
    if selection.get("selection") != "adopted" or target not in data["targets"]:
        raise ValueError("parent SDK pin selection is pending or outside fixed targets")
    freeze = shared.load(regular(frame / "freeze.json"))
    require_pin_selection(selection, freeze["frame_id"], data["targets"])
    common = {"frame_id": selection["frame_id"], "run_id": run_id,
              "cwd": str(repo.resolve()), "toolchain": shared.TOOLCHAIN,
              "target": target, "locked": True,
              "before_sha256": digest(frame / "before.toml"), "after_sha256": digest(frame / "after.toml"),
              "contract_sha256": digest(package / "contracts" / CONTRACT_FILE),
              "source17_sha256": canonical_sha(data["manifest17_after"]),
              "freeze_sha256": digest(frame / "freeze.json"),
              "selection_sha256": digest(frame / "sdk-pin-selection.json")}
    binding = shared.context_binding(common, frame)
    context = shared.bind_context(shared.cargo_context(repo, os.environ), binding)
    with (frame / shared.CONTEXT_OUTPUT).open("x") as stream:
        stream.write(json.dumps(context, sort_keys=True))
    shared.require_context(context, binding)
    toolchain_result = subprocess.run(["rustc", "--version", "--verbose"], cwd=repo,
                                      stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False, text=True)
    match = re.search(r"^release: (\d+\.\d+\.\d+)$", toolchain_result.stdout, re.MULTILINE)
    if toolchain_result.returncode or not match or match.group(1) != shared.TOOLCHAIN:
        raise ValueError("actual Rust toolchain observation failed")
    common["context_sha256"] = digest(frame / shared.CONTEXT_OUTPUT)
    require_same_snapshot(snapshot, verify(frame, repo))
    require_same_snapshot(context, shared.bind_context(shared.cargo_context(repo, os.environ), binding))
    cfg_command = shared.cfg_command(target)
    cfg_result = subprocess.run(cfg_command, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    with (frame / "target-cfg.stderr.log").open("xb") as stream:
        stream.write(cfg_result.stderr)
    cfg_record = {**common, "command": cfg_command, "output": shared.CFG_OUTPUT, "exit_code": cfg_result.returncode,
                  "cfg_sha256": hashlib.sha256(cfg_result.stdout).hexdigest()}
    if cfg_result.returncode != 0:
        with (frame / "target-cfg.failed.stdout.log").open("xb") as stream:
            stream.write(cfg_result.stdout)
        with (frame / "cfg-failure.json").open("x") as stream:
            json.dump(cfg_record, stream, sort_keys=True)
        raise ValueError("actual rustc target cfg observation failed")
    with (frame / shared.CFG_OUTPUT).open("xb") as stream:
        stream.write(cfg_result.stdout)
    shared.cfg_facts(cfg_result.stdout.decode("utf-8"))
    common["cfg_sha256"] = digest(frame / shared.CFG_OUTPUT)
    require_same_snapshot(snapshot, verify(frame, repo))
    require_same_snapshot(context, shared.bind_context(shared.cargo_context(repo, os.environ), binding))
    records = {}
    for role, filename in shared.OUTPUTS.items():
        require_same_snapshot(snapshot, verify(frame, repo))
        require_same_snapshot(context, shared.bind_context(shared.cargo_context(repo, os.environ), binding))
        require_same_snapshot(common["cfg_sha256"], digest(frame / shared.CFG_OUTPUT))
        command = shared.commands(target)[role]
        result = subprocess.run(command, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
        record_command_output(frame, result, role)
        record = {**common, "role": role, "output": filename, "command": command, "exit_code": result.returncode}
        if result.returncode == 0:
            with (frame / filename).open("xb") as stream:
                stream.write(result.stdout)
            record["metadata_sha256"] = digest(frame / filename)
        records[role] = record
        require_same_snapshot(snapshot, verify(frame, repo))
        require_same_snapshot(context, shared.bind_context(shared.cargo_context(repo, os.environ), binding))
        require_same_snapshot(common["cfg_sha256"], digest(frame / shared.CFG_OUTPUT))
    target_record = records["target"]
    receipt = {**common, "schema": shared.SCHEMA, "graphs": records, "cfg": cfg_record,
               "command": target_record["command"], "exit_code": target_record["exit_code"],
               "metadata_sha256": target_record.get("metadata_sha256")}
    with (frame / "generation.json").open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(receipt, sort_keys=True, indent=2) + "\n")
    if any(record["exit_code"] != 0 for record in records.values()):
        raise ValueError("dual cargo metadata generation failed; both exits are recorded")
    shared.validate(receipt, frame, repo, data, common["contract_sha256"], freeze, selection)
