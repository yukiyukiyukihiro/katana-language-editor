

def resolver_root_state(path, initial=False, expected=None):
    uid, device = os.getuid(), ROOT.stat().st_dev
    for parent in reversed(path.parents):
        info = parent.lstat()
        if (not stat.S_ISDIR(info.st_mode) or parent.resolve() != parent
                or info.st_uid not in (0, uid) or info.st_mode & 0o022):
            raise MeasurementError("untrusted resolver root ancestor")
    try:
        info = path.lstat()
    except FileNotFoundError:
        if initial and expected in (None, "absent"):
            return "absent"
        raise MeasurementError("resolver root absent outside initial sample") from None
    if (not stat.S_ISDIR(info.st_mode) or info.st_uid != uid or info.st_mode & 0o022
            or path.resolve() != path or info.st_dev != device):
        raise MeasurementError("resolver root ownership/device/type")
    identity = validate_identity(f"{info.st_dev}:{info.st_ino}")
    if expected is not None and identity != expected:
        raise MeasurementError("resolver root identity changed")
    return identity


def parse_resolver_du(raw, roots):
    if len(raw) > MAX_OUTPUT_BYTES:
        raise MeasurementError("resolver du raw cap")
    lines = raw.splitlines()
    if len(lines) != len(roots):
        raise MeasurementError("resolver du record count")
    values = []
    for line, root in zip(lines, roots):
        match = re.fullmatch(rb"([0-9]{1,19})\t" + re.escape(os.fsencode(root)), line)
        if match is None or int(match[1]) > MAX_FIELD:
            raise MeasurementError("resolver du fixed path/number")
        values.append(int(match[1]))
    return values


def resolver_init(args):
    original = validate_deadline(args.deadline)
    end = min(original, time.monotonic() + SAMPLE_BUDGET_SECONDS)
    identities = []
    for path, expected in ((TARGET, args.initial_identity), (REGISTRY, args.initial_registry_identity)):
        validate_identity(expected, allow_absent=True)
        identity = resolver_root_state(path, initial=(expected == "absent"), expected=expected)
        if identity == "absent":
            parent = path.parent
            before = parent.stat()
            fd = os.open(parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
            try:
                if (os.fstat(fd).st_dev, os.fstat(fd).st_ino) != (before.st_dev, before.st_ino):
                    raise MeasurementError("resolver init parent changed")
                os.mkdir(path.name, mode=0o700, dir_fd=fd)
            finally:
                os.close(fd)
            identity = resolver_root_state(path)
        identities.append(identity)
    require_within_deadlines(end, original)
    print(*identities)
    return 0


def resolver_sample(args):
    try:
        original = validate_deadline(args.deadline)
        end = min(original, time.monotonic() + SAMPLE_BUDGET_SECONDS)
        if not SAMPLE_ID.fullmatch(args.sample_id):
            raise MeasurementError("invalid resolver sample id")
        directory = Path(args.output_dir)
        if directory != ROOT / "tmp/acceptance/dependency-owned-resolver-attempt-01/samples":
            raise MeasurementError("fixed resolver sample directory")
        if not directory.is_dir() or directory.resolve() != directory:
            raise MeasurementError("resolver sample directory missing/symlink")
        if args.initial:
            if args.sample_id != "initial" or args.expected_identity or args.expected_registry_identity:
                raise MeasurementError("initial resolver sample arguments")
        elif not args.expected_identity or not args.expected_registry_identity:
            raise MeasurementError("both resolver identities required")
        identities = [resolver_root_state(path, args.initial, expected) for path, expected in
                      ((TARGET, args.expected_identity), (REGISTRY, args.expected_registry_identity))]
        roots = [p for p, identity in zip((TARGET, REGISTRY), identities) if identity != "absent"]
        values = {}
        accepted_record = None
        if roots:
            for attempt in range(1, MAX_DU_ATTEMPTS + 1):
                for path, identity in zip((TARGET, REGISTRY), identities):
                    resolver_root_state(path, identity == "absent", identity)
                _unused, record = run_measurement("resolver-du", ("du", "-sk", *map(str, roots)),
                                                  attempt, end, original, args.sample_id)
                if record["exit_code"] == 0:
                    try:
                        numbers = parse_resolver_du(base64.b64decode(record["stdout_b64"], validate=True), roots)
                    except MeasurementError as error:
                        record["validation"] = str(error)
                    else:
                        values = dict(zip(roots, numbers))
                        record.update(accepted=True, validation="valid_fixed_roots")
                        accepted_record = record
                write_json_exclusive(directory, args.sample_id, "resolver-du", attempt, record)
                require_within_deadlines(end, original)
                if accepted_record:
                    break
            if accepted_record is None:
                raise MeasurementError("combined resolver du failed")
        for kind, path, identity in zip(("du", "registry-du"), (TARGET, REGISTRY), identities):
            if identity == "absent":
                now = time.monotonic()
                record = dict(sample_id=args.sample_id, kind=kind, attempt=0,
                              started_monotonic=now, ended_monotonic=now, accepted=True,
                              status="not_run_initial_target_absent", validation="explicit_initial_zero",
                              target_state="initial_absent")
                values[path] = 0
            else:
                record = dict(accepted_record, kind=kind)
            write_json_exclusive(directory, args.sample_id, kind, 0, record)
        free, record = run_measurement("df", ("df", "-k", "."), 1, end, original, args.sample_id)
        write_json_exclusive(directory, args.sample_id, "df", 1, record)
        if free is None or record["exit_code"] != 0:
            raise MeasurementError("resolver df failed")
        for path, identity in zip((TARGET, REGISTRY), identities):
            resolver_root_state(path, identity == "absent", identity)
        require_within_deadlines(end, original)
        print(json.dumps(dict(sample_id=args.sample_id, target_kib=values[TARGET], free_kib=free,
                              target_identity=identities[0], registry_kib=values[REGISTRY],
                              registry_identity=identities[1]), sort_keys=True))
        return 0
    except (MeasurementError, OSError, ValueError) as error:
        return emit_error(str(error))
