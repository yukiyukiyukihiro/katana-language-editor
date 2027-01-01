"""Acquire lease, run the fixed plan, and publish only reconstructed receipts."""

from .contract import JOB, REPO, STEPS, base_ids, qualify, require, strict_json
from .docs import receipt_rows
from .output import inventory, passed
from .process import plan, run
from .receipt import SCHEMA, validate
from .replay import listed, replay
from .runtime import provenance, unchanged, validation_args
from .source import digest, packed
from .supplement_policy import select
from .units import unit_ids, unit_passed
from .case_execution import execute_case
from .case_replay import case_for_label, exact
from .native_cases import MANIFEST_SHA256, partition_record
from .target_metadata import parse as metadata


def output_path(path):
    path = path.absolute()
    require(not path.exists() and not path.is_symlink(), "receipt already exists")
    path.parent.mkdir(parents=True, exist_ok=True)
    require(path.parent.resolve(strict=True) == path.parent, "symlink receipt parent")
    (path.parent / "raw").mkdir(mode=0o700)
    (path.parent / "evidence").mkdir(mode=0o700)
    return path


def replay_context(context, mode, records, raws):
    base = base_ids(context["base"])
    system = context["compile_context"]["host_os"]
    required, absent = select(context["extra"], base, system)
    return replay(mode, records, raws, base, required, absent, system, context["docs_required"])


def run_plan(context, directory, env):
    args = context["args"]
    records, raws, inventories, case_inventories, cases = [], [], {}, {}, []
    threshold = args.fail_under_lines if args.mode == "coverage" else 64
    for label, command in plan(args.mode, args.jobs, threshold):
        if label == "native":
            replay_context(context, "component-base", records, raws)
        case = case_for_label(label)
        if case:
            record, raw, child = execute_case(context, directory, case, command, env, case_inventories)
            cases.append(child)
        else:
            record, raw = run(context["root"], directory, label, command, env)
        records.append(record)
        raws.append(raw)
        check_record(context, record, raw, inventories, case_inventories)
    return records, raws, cases


def check_record(context, record, raw, inventories, case_inventories):
    label, code = record["label"], record["exit_code"]
    if label == "python-units":
        unit_passed(raw, code, unit_ids())
    elif label == "target-metadata":
        metadata(raw, code)
    elif label.endswith("-list"):
        scope = label.removesuffix("-list")
        case_inventories[scope] = set(inventory(raw, code))
        inventories[scope] = listed(scope, raw, code, context["compile_context"]["host_os"])
    elif case_for_label(label):
        case = case_for_label(label)
        exact(raw, code, case, case_inventories[case["scope"]])
    else:
        passed(raw, code, inventories[label])


def build_receipt(context, records, raws, frame_value, record, cases=()):
    args, sources = context["args"], context["sources"]
    native, system = args.mode == "native", context["compile_context"]["host_os"]
    normal, native_ids, doc_list, doc_pass = replay_context(context, args.mode, records, raws)
    required, absent = select(context["extra"], base_ids(context["base"]), system)
    return dict(schema=SCHEMA, mode=args.mode, repo=REPO, checkout_sha=context["checkout"],
                github_sha=context["checkout"] if native else None,
                source_manifest=sources, source_sha256=digest(packed(sources)),
                base_manifest_sha256=digest(packed(context["base"])),
                supplement_manifest_sha256=digest(packed(context["extra"])),
                docs_manifest_sha256=digest(packed(context["docs_manifest"])),
                run_id=record["run_id"] if native else None, run_attempt=record["run_attempt"] if native else None,
                runner_os="macOS" if system == "Darwin" else system,
                runner_environment="github-hosted" if native else "local-quality",
                job=JOB if native else None, steps=list(STEPS) if native else [], jobs=args.jobs,
                threshold=args.fail_under_lines if args.mode == "coverage" else 64,
                records=records, normal_ids=sorted(normal), native_ids=sorted(native_ids),
                python_unit_ids=sorted(unit_ids()), frames=frame_value, compile_context=context["compile_context"],
                supplement_partition=dict(required_ids=sorted(required), compile_absent_ids=sorted(absent)),
                docs2=receipt_rows(context["docs_required"], doc_list, doc_pass, args.mode == "base-tests"),
                native_case_manifest_sha256=MANIFEST_SHA256, native_cases=list(cases),
                native_partition=partition_record(system),
                checkout_provenance=record)


def execute(context):
    args, env = context["args"], context["env"]
    native, checkout = args.mode == "native", context["checkout"]
    run_id, attempt = qualify(env, context["compile_context"]["host_os"], checkout) if native else (None, None)
    record = provenance(context) if native else None
    path = output_path(args.receipt)
    records, raws, cases = run_plan(context, path.parent, env)
    frame_value = cases[0]["child"] if native else None
    unchanged(context)
    require(not native or provenance(context) == record, "event/provenance changed during native run")
    value = strict_json(packed(build_receipt(context, records, raws, frame_value, record, cases)))
    validate(value, path.parent, checkout, context["sources"], context["base"], context["extra"],
             **validation_args(context, record))
    with path.open("xb") as stream:
        stream.write(packed(value) + b"\n")
    if native:
        from .case_proof import MARKER, marker_value
        print(MARKER + packed(marker_value(value)).decode("ascii"))
    print("D2 evidence captured; local quality/native component is not formal remote/release proof")
