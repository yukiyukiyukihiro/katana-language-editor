"""Pure synthetic producer/consumer fixtures, with no process or network execution."""

from pathlib import Path
from types import SimpleNamespace

from .contract import HOST_TARGET, NATIVE, ROOT_TARGET, base_ids, strict_json
from .d08_replay_raw import expected, only_target, python_raw, raw
from .docs import mapping
from .process import plan
from .provenance import reconstruct
from .source import digest, packed
from .supplement_policy import select
from .test_support import frame_fixture
from .units import unit_ids
from .vtwo_test_support import CHECKOUT, docs_fixture, public_event
from .native_cases import APP_TARGET, CASES
from .case_unit_support import case_bundle, metadata_fixture, write_children
from .case_replay import case_for_label

DIRECTORY = Path(__file__).parent
COPY_ROOT = DIRECTORY.parents[2]


def context(system, mode="base-tests"):
    base = strict_json((DIRECTORY / "base25.json").read_bytes())
    extra = strict_json((DIRECTORY / "supplements.json").read_bytes())
    docs_manifest, docs_source = docs_fixture()
    paths = (DIRECTORY.parent / "host_d08_capability.json", DIRECTORY / "replay.py")
    sources = {p.relative_to(COPY_ROOT).as_posix(): digest(p.read_bytes()) for p in paths}
    return dict(args=SimpleNamespace(mode=mode, jobs=1, fail_under_lines=64),
                base=base, extra=extra, docs_manifest=docs_manifest,
                docs_required=mapping(docs_manifest, docs_source), sources=sources, checkout=CHECKOUT,
                compile_context=dict(host_os=system, all_features=True, cross_target=False))


def normal_rows(ctx):
    system = ctx["compile_context"]["host_os"]
    base = base_ids(ctx["base"])
    required, _ = select(ctx["extra"], base, system)
    return (base - {(ROOT_TARGET, NATIVE)}) | required | expected(system) | {(APP_TARGET, "synthetic_ordinary")}


def rows_for(ctx, scope, listing):
    rows = normal_rows(ctx)
    if scope == "host":
        return only_target(rows, HOST_TARGET)
    if scope == "root":
        rows = only_target(rows, ROOT_TARGET)
    elif scope == "app":
        rows = only_target(rows, APP_TARGET)
    elif scope == "doc":
        return ctx["docs_required"]
    if listing and ctx["compile_context"]["host_os"] == "Darwin":
        additions = {(row["target"], row["test_id"]) for row in CASES}
        rows = rows | {row for row in additions if scope not in ("root", "app") or
                       row[0] == (ROOT_TARGET if scope == "root" else APP_TARGET)}
    return rows


def bundle(ctx):
    records, raws = [], []
    for label, argv in plan(ctx["args"].mode, 1, 64):
        if label == "python-units":
            value = python_raw(unit_ids())
        elif label == "target-metadata":
            value = packed(metadata_fixture())
        elif case_for_label(label):
            case = case_for_label(label)
            target_rows = only_target(rows_for(ctx, case["scope"], True), case["target"])
            value = raw({(case["target"], case["test_id"])}, filtered=len(target_rows) - 1)
        else:
            listing = label.endswith("-list")
            value = raw(rows_for(ctx, label.removesuffix("-list"), listing), listing=listing)
        records.append(dict(label=label, argv=argv, exit_code=0, raw_path=f"raw/{label}.log",
                            raw_sha256=digest(value)))
        raws.append(value)
    return records, raws


def replace_raw(records, raws, label, value):
    index = next(i for i, row in enumerate(records) if row["label"] == label)
    records[index] = dict(records[index], raw_sha256=digest(value))
    raws[index] = value


def native_parts(ctx):
    if ctx["args"].mode != "native":
        return None, None
    env, event = public_event()
    return frame_fixture(), reconstruct(env, CHECKOUT, ctx["sources"], packed(event))


def receipt(ctx, records, raws):
    from .execution import build_receipt
    frames, provenance = native_parts(ctx)
    cases = case_bundle()[0] if ctx["args"].mode == "native" else []
    return strict_json(packed(build_receipt(ctx, records, raws, frames, provenance, cases)))


def validate(ctx, value, directory, raws):
    from .receipt import validate as consume
    (directory / "raw").mkdir()
    for record, value_raw in zip(value["records"], raws):
        (directory / record["raw_path"]).write_bytes(value_raw)
    if ctx["args"].mode == "native":
        write_children(directory)
    _, provenance = native_parts(ctx)
    return consume(value, directory, ctx["checkout"], ctx["sources"], ctx["base"], ctx["extra"],
                   context=ctx["compile_context"], docs_required=ctx["docs_required"],
                   docs_manifest=ctx["docs_manifest"], provenance=provenance)
