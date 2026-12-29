

@contextmanager
def owned_dispatch_budget():
    def expired(_number, _frame):
        raise TimeoutError("owned dispatch exceeded one-second budget; pending, no signal authority")

    previous_handler = signal.getsignal(signal.SIGALRM)
    observed = time.monotonic()
    previous_timer = signal.getitimer(signal.ITIMER_REAL)
    previous_deadline = observed + previous_timer[0] if previous_timer[0] else None
    deadline = observed + 1
    if previous_deadline is not None:
        deadline = min(deadline, previous_deadline)
        if previous_deadline <= time.monotonic():
            raise TimeoutError("existing watcher budget expired before owned dispatch")

    handler_attempted = False
    timer_attempted = False
    try:
        handler_attempted = True
        signal.signal(signal.SIGALRM, expired)
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("owned dispatch deadline expired before timer setup")
        timer_attempted = True
        signal.setitimer(signal.ITIMER_REAL, remaining)
        if deadline - time.monotonic() <= 0:
            raise TimeoutError("owned dispatch deadline expired during timer setup")
        yield
    finally:
        cleanup_error = None
        if timer_attempted:
            try:
                signal.setitimer(signal.ITIMER_REAL, 0)
            except BaseException as error:
                cleanup_error = error
        if handler_attempted:
            try:
                signal.signal(signal.SIGALRM, previous_handler)
            except BaseException as error:
                cleanup_error = cleanup_error or error
        if timer_attempted and previous_deadline is not None:
            now = time.monotonic()
            restore_deadline = previous_deadline
            if previous_timer[1] and restore_deadline <= now:
                periods = int((now - restore_deadline) / previous_timer[1]) + 1
                restore_deadline += periods * previous_timer[1]
            remaining = restore_deadline - now
            if remaining > 0:
                try:
                    signal.setitimer(signal.ITIMER_REAL, remaining, previous_timer[1])
                except BaseException as error:
                    cleanup_error = cleanup_error or error
        if cleanup_error is not None:
            raise cleanup_error


def main(argv=None):
    arguments = sys.argv[1:] if argv is None else argv
    if arguments == ["check-priority"]:
        start_if_low_priority(os.getpriority(os.PRIO_PROCESS, 0), lambda: None)
        return
    parser = argparse.ArgumentParser()
    parser.add_argument("operation", choices=("verify", "snapshot", "compare", "seal", "consume-run", "generate", "seal-output", "verify-output", "publish-resource", "wait-ready", "verify-acceptance", "postflight-owned", "stop-owned", "interrupt-owned", "bootstrap-owned", "ack-owned", "verify-owner-stage"))
    parser.add_argument("--frame", required=True, type=Path)
    parser.add_argument("--repo", required=True, type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--output-seal", type=Path)
    parser.add_argument("--timeout-pid", type=int)
    parser.add_argument("--log", type=Path)
    args = parser.parse_args(arguments)
    if args.operation in ("bootstrap-owned", "stop-owned", "interrupt-owned", "ack-owned", "postflight-owned"):
        # 停止権限はsource/resource/fixed(frame)から独立した起動記録に限定する。
        with owned_dispatch_budget():
            spec = importlib.util.spec_from_file_location("owned_control", Path(__file__).with_name("owned_control.py"))
            owned = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(owned)
            output = owned.safe_output(args.frame.parent)
            if args.operation == "bootstrap-owned":
                owned.bootstrap(output, args.timeout_pid)
                return
            if args.operation == "ack-owned":
                raise SystemExit(owned.acknowledge(output))
            if args.operation == "postflight-owned":
                raise SystemExit(owned.postflight(output))
            raise SystemExit(owned.stop(output, args.operation == "interrupt-owned"))
    if args.operation in ("consume-run", "publish-resource"):
        watcher_budget()
    if args.operation == "consume-run":
        require_niceness(os.getpriority(os.PRIO_PROCESS, 0))
        generation_contract(args.repo).bound_controller_root(args.repo, args.frame)
        verify(args.frame, args.repo)
        consume_attempt(args.frame, args.repo)
    elif args.operation == "wait-ready":
        fixed_acceptance(args.frame, args.repo)
        from scripts.testing.git_object_sdk import msrv_adapter
        msrv_adapter.wait_ready(args.frame)
    elif args.operation == "verify-acceptance":
        fixed_acceptance(args.frame, args.repo).verify_final(args.frame)
    elif args.operation == "verify-owner-stage":
        if args.log is None:
            parser.error("verify-owner-stage requires --log")
        verify_owner_stage(args.frame, args.repo, args.log)
    elif args.operation == "publish-resource":
        publish_resource(args.frame, args.repo)
    elif args.operation == "verify":
        verify(args.frame, args.repo)
    elif args.operation == "seal":
        seal_frame(args.frame, args.repo)
    elif args.operation == "generate":
        generate_metadata(args.frame, args.repo)
    elif args.operation == "seal-output":
        if args.output_seal is None:
            parser.error("seal-output requires --output-seal")
        seal_output(args.frame, args.repo, args.output_seal)
    elif args.operation == "verify-output":
        if args.output_seal is None:
            parser.error("verify-output requires --output-seal")
        verify_output(args.frame, args.repo, args.output_seal)
    elif args.operation == "snapshot":
        if args.output is None:
            parser.error("snapshot requires --output")
        value = verify(args.frame, args.repo)
        with args.output.open("x", encoding="utf-8") as stream:
            stream.write(json.dumps(value, sort_keys=True, indent=2) + "\n")
    else:
        if args.baseline is None:
            parser.error("compare requires --baseline")
        expected = json.loads(args.baseline.read_text(encoding="utf-8"))
        require_same_snapshot(expected, verify(args.frame, args.repo))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError, subprocess.SubprocessError) as error:
        print(f"fresh frame {type(error).__name__}: {error}", file=sys.stderr)
        raise SystemExit(1)
