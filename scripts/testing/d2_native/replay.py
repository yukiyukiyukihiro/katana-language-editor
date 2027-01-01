"""Join raw runtime inventories/results without deriving required IDs from them."""

from .contract import HOST_TARGET, NATIVE, ROOT_TARGET, join, require
from .d08_policy import listed as d08_listed, observed as d08_observed
from .docs import observed as docs_observed
from .output import inventory, passed
from .supplement_policy import observed as supplemental_observed
from .units import unit_ids, unit_passed
from .native_cases import APP_TARGET, PAIRS, partition as native_partition
from .case_replay import case_for_label, exact, headers
from .target_metadata import parse as metadata


def listed(scope, raw, code, system):
    rows = set(inventory(raw, code))
    if scope in ("host", "all", "coverage"):
        d08_listed(system, rows)
    if scope != "doc":
        headers(raw)
        rows = native_partition(list(rows), system, scope)
    targets = {"root": ROOT_TARGET, "host": HOST_TARGET, "app": APP_TARGET}
    if scope in targets:
        require(all(target == targets[scope] for target, _ in rows), "wrong component target")
    return rows


def collect(records, raws, system):
    lists, results, case_inventories = {}, {}, {}
    metadata_count = 0
    for record, raw in zip(records, raws):
        label, code = record["label"], record["exit_code"]
        if label == "python-units":
            unit_passed(raw, code, unit_ids())
        elif label == "target-metadata":
            require(not lists and not results, "metadata must precede runtime target evidence")
            metadata(raw, code)
            metadata_count += 1
        elif label.endswith("-list"):
            scope = label.removesuffix("-list")
            case_inventories[scope] = set(inventory(raw, code))
            lists[scope] = listed(scope, raw, code, system)
        elif case_for_label(label):
            case = case_for_label(label)
            results[label] = exact(raw, code, case, case_inventories[case["scope"]])
        else:
            results[label] = passed(raw, code, lists[label])
    require(metadata_count == 1, "one fixed metadata record required")
    return lists, results


def replay(mode, records, raws, base, required, absent, system, docs2):
    lists, results = collect(records, raws, system)
    normal = set().union(*(rows for scope, rows in results.items() if scope not in ("doc", "native", "native-app")))
    runtime_list = set().union(*(rows for scope, rows in lists.items() if scope != "doc"))
    native = results.get("native", set()) | results.get("native-app", set())
    supplemental_observed(required, absent, runtime_list, normal)
    d08_observed(system, runtime_list, normal)
    if mode == "native":
        require(native == PAIRS and not normal & native, "both exact native cases required")
        join(base, normal, native & base, required)
    else:
        require(base - {(ROOT_TARGET, NATIVE)} <= normal, "base24 missing from ordinary inventory")
    if mode == "base-tests":
        docs_observed(docs2, lists["doc"], results["doc"])
    return normal, native, lists.get("doc", set()), results.get("doc", set())
