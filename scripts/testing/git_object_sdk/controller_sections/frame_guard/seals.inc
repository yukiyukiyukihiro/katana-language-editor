

def verify_live_controller(frame):
    candidate = frame.parent / "controller"
    for name in (*CONTROLLERS, "frame_guard.py"):
        if digest(regular(candidate / name)) != digest(regular(frame / "controller" / name)):
            raise ValueError(f"executed controller differs from frozen copy: {name}")


OWNER_TEST_NAME = "workspace_owner::tests::transitions::create_group_with_members_opens_first_and_queues_the_rest"
OWNER_STAGE_LOG_LIMIT = 128 * 1024 * 1024


def verify_owner_stage_log(log_path):
    path = regular(log_path)
    with path.open("rb") as stream:
        raw = stream.read(OWNER_STAGE_LOG_LIMIT + 1)
    if len(raw) > OWNER_STAGE_LOG_LIMIT:
        raise ValueError("owner stage log exceeds bounded read limit")
    text = raw.decode("utf-8")
    lines = text.splitlines()
    if sum(line == "running 1 test" for line in lines) != 1:
        raise ValueError("owner stage must report exactly one running test")
    if sum(line == f"test {OWNER_TEST_NAME} ... ok" for line in lines) != 1:
        raise ValueError("owner stage expected test did not pass exactly once")
    if sum(bool(re.fullmatch(r"test .* \.\.\. (?:ok|FAILED|ignored)", line)) for line in lines) != 1:
        raise ValueError("owner stage must report exactly one test result")
    summaries = [line for line in lines if line.startswith("test result:")]
    pattern = (r"test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; "
               r"(0|[1-9][0-9]*) filtered out; finished in "
               r"(0|[1-9][0-9]*)(?:\.([0-9]+))?s")
    match = re.fullmatch(pattern, summaries[0]) if len(summaries) == 1 else None
    if match is None:
        raise ValueError("owner stage summary is not exactly one passing test")
    elapsed = float(match.group(2) + ("." + match.group(3) if match.group(3) else ""))
    if not math.isfinite(elapsed):
        raise ValueError("owner stage summary has non-finite elapsed time")


def verify_owner_stage(frame, repo, log_path):
    verify(frame, repo)
    verify_owner_stage_log(log_path)


def verify(frame, repo):
    frame = regular(frame / "freeze.json").parent
    repo = regular(repo / "Cargo.toml").parent
    verify_live_controller(frame)
    freeze = json.loads((frame / "freeze.json").read_text(encoding="utf-8"))
    if freeze.get("schema") != "kle-sdk-freeze-v1":
        raise ValueError("freeze schema mismatch")
    actual = expected_paths(frame, repo)
    expected = freeze.get("source_files")
    if not isinstance(expected, dict) or set(expected) != set(actual):
        raise ValueError("required source/input set mismatch")
    for key, path in actual.items():
        if digest(regular(path)) != expected[key]:
            raise ValueError(f"source/input SHA mismatch: {key}")
    controllers = freeze.get("controller_files")
    require_controller_set(controllers)
    for name in (*CONTROLLERS, "frame_guard.py"):
        key = f"controller/{name}"
        if digest(regular(frame / key)) != controllers[key]:
            raise ValueError(f"current controller SHA mismatch: {key}")
    baseline = json.loads((frame / "baseline.json").read_text(encoding="utf-8"))
    observation = json.loads((frame / "parent-observation.json").read_text(encoding="utf-8"))
    selection = json.loads((frame / "sdk-pin-selection.json").read_text(encoding="utf-8"))
    for value in (baseline, observation, selection):
        if value.get("frame_id") != freeze.get("frame_id"):
            raise ValueError("parent observation/baseline frame identity mismatch")
    require_actual_lock_receipt(baseline)
    before_sha = digest(regular(frame / "before.toml"))
    if digest(regular(repo / "Cargo.lock")) != digest(regular(frame / "after.toml")):
        raise ValueError("actual Cargo.lock differs from parent-supplied after lock")
    data = json.loads(regular(require_actual_engine(repo) / "contracts" / CONTRACT_FILE).read_text(encoding="utf-8"))
    if baseline.get("schema") != "kle-sdk-baseline-v1" or baseline.get("lock_sha256") != before_sha:
        raise ValueError("baseline does not identify the saved actual before lock")
    require_parent_observation(observation, before_sha, freeze.get("frame_id"))
    require_pin_selection(selection, freeze.get("frame_id"), data["targets"])
    if freeze.get("source17") != data["manifest17_after"]:
        raise ValueError("source17 freeze differs from fixed engine data")
    actual["frame/freeze.json"] = frame / "freeze.json"
    return {key: digest(regular(path)) for key, path in actual.items()}


def seal_frame(frame, repo):
    frame = regular(frame / "before.toml").parent
    repo = regular(repo / "Cargo.toml").parent
    require_actual_engine(repo)
    paths = expected_paths(frame, repo)
    for path in paths.values():
        regular(path)
    baseline = json.loads((frame / "baseline.json").read_text(encoding="utf-8"))
    observation = json.loads((frame / "parent-observation.json").read_text(encoding="utf-8"))
    selection = json.loads((frame / "sdk-pin-selection.json").read_text(encoding="utf-8"))
    before_sha = digest(regular(frame / "before.toml"))
    require_actual_lock_receipt(baseline)
    if baseline.get("lock_sha256") != before_sha:
        raise ValueError("parent baseline does not identify actual saved before lock")
    if len({baseline.get("frame_id"), observation.get("frame_id"), selection.get("frame_id")}) != 1:
        raise ValueError("parent observation, baseline, and pin selection frame IDs differ")
    if digest(regular(repo / "Cargo.lock")) != digest(regular(frame / "after.toml")):
        raise ValueError("actual Cargo.lock differs from parent-supplied after lock")
    verify_live_controller(frame)
    source_files = {key: digest(regular(path)) for key, path in paths.items()}
    package = require_actual_engine(repo)
    fixed_data = json.loads(regular(package / "contracts" / CONTRACT_FILE).read_text(encoding="utf-8"))
    require_parent_observation(observation, before_sha, baseline.get("frame_id"))
    require_pin_selection(selection, baseline.get("frame_id"), fixed_data["targets"])
    for relative, checksum in fixed_data["manifest17_after"].items():
        if source_files.get(relative) != checksum:
            raise ValueError(f"source17 differs from fixed contract: {relative}")
    freeze = {"schema": "kle-sdk-freeze-v1", "frame_id": observation["frame_id"],
              "source17": fixed_data["manifest17_after"], "source_files": source_files,
              "controller_files": {f"controller/{name}": digest(regular(frame / "controller" / name)) for name in (*CONTROLLERS, "frame_guard.py")}}
    with (frame / "freeze.json").open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(freeze, sort_keys=True, indent=2) + "\n")
