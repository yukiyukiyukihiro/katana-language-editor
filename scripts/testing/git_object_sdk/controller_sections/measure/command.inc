

def main(argv: Sequence[str] | None = None) -> int:
    trace_phase("main-after-import")
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="operation", required=True)
    deadline_parser = subparsers.add_parser("deadline")
    deadline_parser.add_argument("--seconds", type=float, default=600.0)
    remaining_parser = subparsers.add_parser("remaining")
    remaining_parser.add_argument("--deadline", required=True)
    remaining_parser.add_argument("--maximum", required=True, type=float)
    init_parser = subparsers.add_parser("target-init")
    init_parser.add_argument("--deadline", required=True)
    init_parser.add_argument("--initial-identity", required=True)
    sample_parser = subparsers.add_parser("sample")
    sample_parser.add_argument("--deadline", required=True)
    sample_parser.add_argument("--output-dir", required=True)
    sample_parser.add_argument("--sample-id", required=True)
    sample_parser.add_argument("--initial", action="store_true")
    sample_parser.add_argument("--expected-identity")
    resolver_parser = subparsers.add_parser("resolver-sample")
    resolver_parser.add_argument("--deadline", required=True)
    resolver_parser.add_argument("--output-dir", required=True)
    resolver_parser.add_argument("--sample-id", required=True)
    resolver_parser.add_argument("--initial", action="store_true")
    resolver_parser.add_argument("--expected-identity")
    resolver_parser.add_argument("--expected-registry-identity")
    resolver_init_parser = subparsers.add_parser("resolver-init")
    resolver_init_parser.add_argument("--deadline", required=True)
    resolver_init_parser.add_argument("--initial-identity", required=True)
    resolver_init_parser.add_argument("--initial-registry-identity", required=True)
    args = parser.parse_args(argv)
    trace_phase("argparse-returned")
    if args.operation == "resolver-sample":
        return resolver_sample(args)
    if args.operation == "resolver-init":
        try:
            return resolver_init(args)
        except (MeasurementError, OSError, ValueError) as error:
            return emit_error(str(error))
    if args.operation == "deadline":
        if not math.isfinite(args.seconds) or args.seconds != 600.0:
            return emit_error("deadline duration is fixed at 600 seconds")
        print(f"{time.monotonic() + 600.0:.9f}")
        return 0
    if args.operation == "remaining":
        try:
            trace_phase("remaining-entry")
            return remaining(args)
        except MeasurementError as exc:
            return emit_error(str(exc))
    if args.operation == "target-init":
        try:
            return initialize_target(args)
        except (MeasurementError, OSError, ValueError) as exc:
            return emit_error(str(exc))
    return sample(args)


if __name__ == "__main__":
    trace_phase("main-entry")
    raise SystemExit(main())
