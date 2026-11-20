"""Static Windows NTFS domain for the prepared host workflow filesystem case."""

import ast
from pathlib import Path
import sys
import tempfile
import unittest

from . import normal_unit as normal
from .collection_admission import admission
from .collection_contract import host_os
from .collection_join import candidate_source
from .common import InventoryError, OS, digest, read_json
from .inventory import build_inventory, validate_policy

FILE = "scripts/testing/test_kle_host_workflow_fs.py"
METHOD = "test_windows_junction_ancestor_is_rejected_without_writes"
SOURCE_ID = FILE + "::WorkspaceFilesystemTests." + METHOD
SOURCE_SHA256 = "5ac12b868e19d9f5e44f82ede02013c4a94bb53503d9dccd2e87a4d7bcc942f2"
METHOD_AST_SHA256 = "323bbbbc442265d11c29b0bf37d5ffd574ab592e7971028fb28c0d913d3d0ccc"
ASSIGNMENT = dict(classification="P", required_os=["windows"], positive_os=["windows"],
                  negative_os=[], subtest_obligations=[])


def _verify_source(root):
    path = root / FILE
    raw = path.read_bytes()
    if digest(raw) != SOURCE_SHA256:
        raise InventoryError("Windows NTFS source bytes differ")
    tree = ast.parse(raw, filename=FILE)
    methods = [node for node in ast.walk(tree)
               if isinstance(node, ast.FunctionDef) and node.name == METHOD]
    if len(methods) != 1 or digest(ast.dump(methods[0], include_attributes=False).encode()) != METHOD_AST_SHA256:
        raise InventoryError("Windows NTFS method body differs")


def split(inventory, policy, suite, root, system):
    if system not in OS:
        raise InventoryError("unsupported Windows NTFS unit OS")
    _verify_source(root)
    assignments = validate_policy(inventory, policy)
    rows = {row["source_id"]: row for row in inventory["rows"]}
    if sum(row["source_id"] == SOURCE_ID for row in inventory["rows"]) != 1:
        raise InventoryError("Windows NTFS exact1 inventory domain differs")
    if assignments.get(SOURCE_ID) != ASSIGNMENT:
        raise InventoryError("Windows NTFS policy assignment differs")
    cases = list(normal.flatten(suite))
    observed = normal.candidates(suite, root)
    if len(cases) != len(observed):
        raise InventoryError("Windows NTFS discovery/case count differs")
    ids, runtimes = [], set()
    for item in observed:
        source = candidate_source(rows, {"mode": "discover"}, item)
        if source in ids or item["runtime_id"] in runtimes:
            raise InventoryError("duplicate Windows NTFS discovery ID")
        ids.append(source)
        runtimes.add(item["runtime_id"])
    if ids.count(SOURCE_ID) != 1:
        raise InventoryError("Windows NTFS exact1 discovered domain differs")
    index = ids.index(SOURCE_ID)
    item, case = observed[index], cases[index]
    if (item["runtime_id"] != "test_kle_host_workflow_fs." + SOURCE_ID.split("::", 1)[1] or
            item["skipped"] or item["expected_failure"] or
            getattr(case, "__unittest_skip__", False) or
            getattr(getattr(type(case), METHOD, None), "__unittest_skip__", False)):
        raise InventoryError("Windows NTFS static case identity or skip state differs")
    selected = [SOURCE_ID] if system == "windows" else []
    plan = dict(host_os=system, required_pairs=[[SOURCE_ID, "windows"]], selected=selected,
                not_required=[] if selected else [SOURCE_ID],
                new_suite=unittest.TestSuite([case] if selected else []),
                runtime_to_source={item["runtime_id"]: SOURCE_ID}, subtest_cases={SOURCE_ID: []},
                subtest_obligations={SOURCE_ID: []})
    remainder = unittest.TestSuite(candidate for source, candidate in zip(ids, cases) if source != SOURCE_ID)
    remaining_inventory = dict(inventory, rows=[row for row in inventory["rows"]
                                                if row["source_id"] != SOURCE_ID])
    remaining_policy = dict(policy, sources={source: entry for source, entry in assignments.items()
                                             if source != SOURCE_ID})
    return plan, remaining_inventory, remaining_policy, remainder


def _verify_record(domain, record):
    if any(record.get(key) != domain[key] for key in
           ("host_os", "required_pairs", "selected", "not_required")):
        raise InventoryError("Windows NTFS child/parent plan differs")
    if type(record.get("completed_pairs")) is not list:
        raise InventoryError("Windows NTFS completed pairs shape differs")
    normal.verify_completed(domain, record["completed_pairs"])
    expected_kind = "windows-ntfs-domain-only" if domain["selected"] else "windows-ntfs-not-required"
    started = ["test_kle_host_workflow_fs." + SOURCE_ID.split("::", 1)[1]] if domain["selected"] else []
    if (record.get("kind") != expected_kind or record.get("success") is not True or
            type(record.get("skips")) is not int or record["skips"] != 0 or
            type(record.get("tests_run")) is not int or record["tests_run"] != len(domain["selected"]) or
            record.get("started") != started or
            any(type(record.get(key)) is not list or record[key] != [] for key in
                ("failures", "errors", "subtests", "dynamic_groups", "pending_subtest_obligations")) or
            record.get("subtest_binding_complete") is not True or
            record.get("native") is not False or record.get("e2e") is not False):
        raise InventoryError("Windows NTFS domain outcome differs")


def child(root, output):
    system = host_os()
    if system != "windows":
        raise InventoryError("Windows NTFS child requires a Windows host")
    before = admission(root)
    inventory = build_inventory(root)
    policy = read_json(root / normal.POLICY)
    suite = normal.discover(root, Path(FILE).name)
    domain, _inventory, _policy, _remainder = split(inventory, policy, suite, root, system)
    record = normal.run_selected(domain, domain["new_suite"], output,
                                 kind="windows-ntfs-domain-only")
    _verify_record(domain, record)
    if admission(root) != before:
        raise InventoryError("Windows NTFS child source drift")
    return record


def run_domain(root, directory, system, domain):
    selected = [SOURCE_ID] if system == "windows" else []
    not_required = [] if selected else [SOURCE_ID]
    if (system not in OS or domain["host_os"] != system or domain["selected"] != selected or
            domain["not_required"] != not_required):
        raise InventoryError("Windows NTFS plan/host differs")
    if system != "windows":
        record = normal.run_selected(domain, domain["new_suite"], directory / "windows-ntfs-result.json",
                                     kind="windows-ntfs-not-required")
    else:
        child_directory = directory / "windows-ntfs-child"
        child_directory.mkdir()
        record = normal.launch_bounded(root, child_directory, system,
                                       "runner_platform.windows_ntfs_unit",
                                       "--windows-ntfs-child",
                                       "windows-ntfs-result.json")
    _verify_record(domain, record)
    return record


def main():
    root = Path(__file__).resolve().parents[3]
    if len(sys.argv) == 3 and sys.argv[1] == "--windows-ntfs-child":
        directory = Path(sys.argv[2]).resolve(strict=True)
        if not directory.is_relative_to(root / "tmp/acceptance"):
            raise InventoryError("Windows NTFS output outside ignored acceptance root")
        child(root, directory / "windows-ntfs-result.json")
        return 0
    if len(sys.argv) != 1:
        raise InventoryError("unknown Windows NTFS domain arguments")
    system = host_os()
    if system != "windows":
        raise InventoryError("Windows NTFS standalone requires a Windows host")
    before = admission(root)
    inventory = build_inventory(root)
    policy = read_json(root / normal.POLICY)
    suite = normal.discover(root, Path(FILE).name)
    domain, _inventory, _policy, _remainder = split(inventory, policy, suite, root, system)
    directory = Path(tempfile.mkdtemp(prefix="windows-ntfs-domain-",
                                      dir=root / "tmp/acceptance"))
    record = run_domain(root, directory, system, domain)
    if admission(root) != before:
        raise InventoryError("Windows NTFS standalone source drift")
    print(record["kind"] + " tests_run=" + str(record["tests_run"]), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
