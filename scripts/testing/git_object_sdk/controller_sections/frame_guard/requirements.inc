def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def canonical_sha(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def regular(path):
    path = Path(os.path.abspath(path))
    for parent in (path, *path.parents):
        if parent.is_symlink():
            raise ValueError(f"symlink path forbidden: {parent}")
    if not path.is_file():
        raise ValueError(f"required regular file missing: {path}")
    return path


def require_actual_engine(repo):
    path = Path(os.path.abspath(repo / ENGINE))
    for parent in (path, *path.parents):
        if parent.is_symlink():
            raise ValueError(f"symlink engine path forbidden: {parent}")
    if not path.is_dir() or path.is_symlink():
        raise ValueError("adopted stable SDK engine is missing")
    return path


def expected_paths(frame, repo):
    engine = require_actual_engine(repo)
    package = engine
    paths = {f"frame/{name}": frame / name for name in FRAME_INPUTS}
    paths["controller/frame_guard.py"] = frame / "controller/frame_guard.py"
    paths.update({f"legacy/{relative}": repo / relative for relative in LEGACY_REQUIRED})
    for name in CONTROLLERS:
        paths[f"frame/controller/{name}"] = frame / "controller" / name
    for path in sorted(package.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlink source path forbidden: {path}")
        if path.is_file() and path.suffix == ".py":
            paths[path.relative_to(repo).as_posix()] = path
    for path in sorted((package / "contracts").rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlink source path forbidden: {path}")
        if path.is_file():
            paths[path.relative_to(repo).as_posix()] = path
    resources = package / "test_resources"
    for relative in ("actual-frame/metadata.json", "v2-negative-control/audit_core.py",
                     "v2-negative-control/generation.py", "provenance.json"):
        path = regular(resources / relative)
        paths[path.relative_to(repo).as_posix()] = path
    for path in sorted(resources.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlink source path forbidden: {path}")
        if path.is_file():
            paths[path.relative_to(repo).as_posix()] = path
    manifest_list = regular(package / "contracts" / MANIFEST_FILE)
    manifest_lines = manifest_list.read_text(encoding="utf-8").splitlines()
    entries = []
    for line in manifest_lines:
        checksum, relative = line.split(maxsplit=1)
        if not re.fullmatch(r"[0-9a-f]{64}", checksum):
            raise ValueError("malformed fixed source17 entry")
        entries.append(relative)
        paths[relative] = repo / relative
    if len(entries) != 17 or len(set(entries)) != 17:
        raise ValueError("fixed source17 must contain 17 unique paths")
    return paths


def require_actual_lock_receipt(baseline):
    checksum = baseline.get("lock_sha256")
    if not isinstance(checksum, str) or not re.fullmatch(r"[0-9a-f]{64}", checksum):
        raise ValueError("actual before-lock receipt is pending")


def require_controller_set(controller_files):
    required = {f"controller/{name}" for name in (*CONTROLLERS, "frame_guard.py")}
    if not isinstance(controller_files, dict) or set(controller_files) != required:
        raise ValueError("current controller set incomplete")


def require_niceness(value):
    if type(value) is not int or value < 19:
        raise ValueError("self niceness must be known and at least 19")


def start_if_low_priority(value, start):
    require_niceness(value)
    return start()


def require_parent_observation(observation, before_sha, frame_id):
    if (observation.get("observation_kind") != "parent_assistant_tool_observation"
            or observation.get("recorded") is not True or observation.get("before_sha256") != before_sha
            or observation.get("frame_id") != frame_id):
        raise ValueError("actual before-lock parent observation is missing or mismatched")


def require_pin_selection(selection, frame_id, targets):
    if (selection.get("observation_kind") != "parent_assistant_tool_observation"
            or selection.get("selection") != "adopted" or selection.get("frame_id") != frame_id
            or selection.get("target") not in targets):
        raise ValueError("parent SDK pin selection is pending or outside fixed targets")


def require_same_snapshot(expected, current):
    if current != expected:
        raise ValueError("fresh frame changed since controller start")
