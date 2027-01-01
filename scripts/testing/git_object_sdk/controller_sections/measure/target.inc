

def parse_du(stdout: bytes) -> tuple[int | None, str]:
    if len(stdout) > MAX_OUTPUT_BYTES:
        return None, "stdout_too_large"
    match = DU_LIMIT.fullmatch(stdout)
    if match is None:
        return None, "invalid_du_record"
    value = int(match.group(1))
    if value > MAX_FIELD:
        return None, "du_value_out_of_range"
    return value, "valid"


def parse_df(stdout: bytes) -> tuple[int | None, str]:
    if len(stdout) > MAX_OUTPUT_BYTES:
        return None, "stdout_too_large"
    lines = stdout.splitlines()
    if len(lines) != 2 or tuple(lines[0].split()) not in DF_HEADERS:
        return None, "invalid_df_header_or_record_count"
    fields = lines[1].split(None, 5)
    if len(fields) != 6 or not fields[0] or not fields[5]:
        return None, "invalid_df_record"
    available = fields[3]
    if not re.fullmatch(rb"[0-9]{1,19}", available):
        return None, "invalid_df_available_field"
    value = int(available)
    if value > MAX_FIELD:
        return None, "df_available_out_of_range"
    return value, "valid"


def trusted_target_parent() -> tuple[int, int]:
    # 固定パスの全親を検査し、初期化は検査済み親の fd に限定する。
    uid = os.getuid()
    root_device = ROOT.lstat().st_dev
    for path in (*reversed(ROOT.parents), ROOT, ROOT / "tmp", TARGET.parent):
        info = path.lstat()
        allowed_owners = {uid} if path == ROOT or ROOT in path.parents else {0, uid}
        if not stat.S_ISDIR(info.st_mode) or info.st_uid not in allowed_owners or info.st_mode & 0o022:
            raise MeasurementError(f"untrusted target ancestor: {path}")
        if path.resolve(strict=True) != path:
            raise MeasurementError(f"noncanonical target ancestor: {path}")
        if (path == ROOT or ROOT in path.parents) and info.st_dev != root_device:
            raise MeasurementError(f"target ancestor is on a different device: {path}")
    before = TARGET.parent.lstat()
    fd = os.open(TARGET.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    opened = os.fstat(fd)
    if (before.st_dev, before.st_ino) != (opened.st_dev, opened.st_ino):
        os.close(fd)
        raise MeasurementError("target parent changed while opening")
    return fd, root_device


def validate_identity(token: str, allow_absent: bool = False) -> str:
    if allow_absent and token == "absent":
        return token
    if not IDENTITY_TOKEN.fullmatch(token) or any(int(value) > MAX_FIELD for value in token.split(":")):
        raise MeasurementError("invalid target identity")
    return token


def target_state(initial: bool, expected_identity: str | None = None) -> tuple[str, str]:
    parent_fd, root_device = trusted_target_parent()
    try:
        try:
            info = os.stat(TARGET.name, dir_fd=parent_fd, follow_symlinks=False)
        except FileNotFoundError:
            if initial and expected_identity in (None, "absent"):
                return "initial_absent", "absent"
            raise MeasurementError("target is absent outside initial sample") from None
        if not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o022:
            raise MeasurementError("target must be an owned non-symlink directory without group/other write")
        if info.st_dev != root_device or TARGET.resolve(strict=True) != TARGET:
            raise MeasurementError("target must be canonical and on the repo device")
        current = TARGET.lstat()
        if (info.st_dev, info.st_ino) != (current.st_dev, current.st_ino):
            raise MeasurementError("target changed during validation")
        identity = validate_identity(f"{info.st_dev}:{info.st_ino}")
        if expected_identity is not None and identity != expected_identity:
            raise MeasurementError("target identity changed or appeared after initial absence")
        return "present", identity
    finally:
        os.close(parent_fd)


def initialize_target(args: argparse.Namespace) -> int:
    original_deadline = validate_deadline(args.deadline)
    block_deadline = min(time.monotonic() + SAMPLE_BUDGET_SECONDS, original_deadline)
    expected_identity = validate_identity(args.initial_identity, allow_absent=True)
    state, identity = target_state(initial=(expected_identity == "absent"), expected_identity=expected_identity)
    if state == "initial_absent":
        parent_fd, _ = trusted_target_parent()
        try:
            require_within_deadlines(block_deadline, original_deadline)
            os.mkdir(TARGET.name, mode=0o700, dir_fd=parent_fd)
            created = os.stat(TARGET.name, dir_fd=parent_fd, follow_symlinks=False)
            identity = validate_identity(f"{created.st_dev}:{created.st_ino}")
        finally:
            os.close(parent_fd)
    target_state(initial=False, expected_identity=identity)
    require_within_deadlines(block_deadline, original_deadline)
    print(identity)
    return 0
