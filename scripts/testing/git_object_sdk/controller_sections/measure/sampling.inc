
def run_measurement(
    kind: str,
    command: Sequence[str],
    attempt: int,
    block_deadline: float,
    original_deadline: float,
    sample_id: str,
) -> tuple[int | None, dict[str, object]]:
    started_utc = utc_now()
    started_mono = time.monotonic()
    remaining = min(block_deadline, original_deadline) - started_mono
    record: dict[str, object] = {
        "sample_id": sample_id,
        "kind": kind,
        "attempt": attempt,
        "started_utc": started_utc,
        "started_monotonic": started_mono,
        "command": list(command),
        "status": "not_run_deadline_exhausted",
        "exit_code": None,
    }
    value: int | None = None
    validation = "not_run_deadline_exhausted"
    if remaining > 0:
        trace_phase(f"native-before-spawn-{kind}-{attempt}")
        try:
            completed = subprocess.run(
                command,
                cwd=ROOT,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                timeout=remaining,
                check=False,
            )
        except subprocess.TimeoutExpired as exc:
            trace_phase(f"native-timed-out-{kind}-{attempt}")
            record["status"] = "timed_out"
            record.update(capture_fields(exc.stdout, exc.stderr))
            record["exit_code"] = None
            validation = "timed_out"
        except OSError as exc:
            trace_phase(f"native-spawn-failed-{kind}-{attempt}")
            record["status"] = "spawn_failed"
            record["spawn_error"] = f"{type(exc).__name__}: {exc}"
            record["exit_code"] = None
            validation = "spawn_failed"
        else:
            trace_phase(f"native-returned-{kind}-{attempt}")
            record.update(capture_fields(completed.stdout, completed.stderr))
            record["exit_code"] = completed.returncode
            record["status"] = "completed"
            if kind == "du" and completed.returncode == 0:
                value, validation = parse_du(completed.stdout)
            elif kind == "df" and completed.returncode == 0:
                value, validation = parse_df(completed.stdout)
            else:
                validation = "nonzero_exit" if completed.returncode != 0 else "not_parsed"
    record["ended_utc"] = utc_now()
    record["ended_monotonic"] = time.monotonic()
    record["validation"] = validation
    record["accepted"] = value is not None
    return value, record


def sample(args: argparse.Namespace) -> int:
    try:
        original_deadline = validate_deadline(args.deadline)
        if not SAMPLE_ID.fullmatch(args.sample_id):
            raise MeasurementError("invalid sample id")
        output_dir = Path(args.output_dir)
        if not output_dir.is_absolute():
            output_dir = ROOT / output_dir
        if not output_dir.is_dir() or output_dir.is_symlink():
            raise MeasurementError("output directory must be an existing non-symlink directory")
        block_deadline = min(time.monotonic() + SAMPLE_BUDGET_SECONDS, original_deadline)
        if args.initial:
            if args.sample_id != "initial" or args.expected_identity is not None:
                raise MeasurementError("initial sample must use initial id without an expected identity")
            expected_identity = None
        else:
            if args.expected_identity is None:
                raise MeasurementError("non-initial sample requires the initialized target identity")
            expected_identity = validate_identity(args.expected_identity)
        trace_phase("target-validation-before-initial")
        state, identity = target_state(args.initial, expected_identity=expected_identity)
        trace_phase("target-validation-after-initial")

        if state == "initial_absent":
            du_value = 0
            absent_record: dict[str, object] = {
                "sample_id": args.sample_id,
                "kind": "du",
                "attempt": 0,
                "started_utc": utc_now(),
                "started_monotonic": time.monotonic(),
                "ended_utc": utc_now(),
                "ended_monotonic": time.monotonic(),
                "status": "not_run_initial_target_absent",
                "validation": "explicit_initial_zero",
                "accepted": True,
                "target_state": "initial_absent",
            }
            write_json_exclusive(output_dir, args.sample_id, "du", 0, absent_record)
            require_within_deadlines(block_deadline, original_deadline)
        else:
            du_value = None
            for attempt in range(1, MAX_DU_ATTEMPTS + 1):
                # du の走査中に target の構造が変わっていないか、各起動直前に確認する。
                trace_phase(f"target-validation-before-du-pre-{attempt}")
                target_state(initial=False, expected_identity=identity)
                trace_phase(f"target-validation-after-du-pre-{attempt}")
                value, record = run_measurement("du", ("du", "-sk", str(TARGET)), attempt, block_deadline, original_deadline, args.sample_id)
                accepted = value is not None and record["exit_code"] == 0
                record["accepted"] = accepted
                write_json_exclusive(output_dir, args.sample_id, "du", attempt, record)
                trace_phase(f"target-validation-before-du-post-{attempt}")
                target_state(initial=False, expected_identity=identity)
                trace_phase(f"target-validation-after-du-post-{attempt}")
                require_within_deadlines(block_deadline, original_deadline)
                if accepted:
                    du_value = value
                    break
                if time.monotonic() >= block_deadline or time.monotonic() >= original_deadline:
                    break
            if du_value is None:
                raise MeasurementError("du measurement failed")

        free_value, df_record = run_measurement("df", ("df", "-k", "."), 1, block_deadline, original_deadline, args.sample_id)
        df_record["accepted"] = free_value is not None and df_record["exit_code"] == 0
        write_json_exclusive(output_dir, args.sample_id, "df", 1, df_record)
        require_within_deadlines(block_deadline, original_deadline)
        if free_value is None or not df_record["accepted"]:
            raise MeasurementError("df measurement failed")
        trace_phase("target-validation-before-final")
        target_state(initial=(state == "initial_absent"), expected_identity=identity)
        trace_phase("target-validation-after-final")
        require_within_deadlines(block_deadline, original_deadline)
        trace_phase("sample-before-response")
        print(json.dumps({"sample_id": args.sample_id, "target_kib": du_value, "free_kib": free_value, "target_identity": identity}, sort_keys=True))
        return 0
    except (MeasurementError, OSError, ValueError) as exc:
        return emit_error(str(exc))


REGISTRY = Path("/Users/hiroyuki_furuno/.cargo/registry")
