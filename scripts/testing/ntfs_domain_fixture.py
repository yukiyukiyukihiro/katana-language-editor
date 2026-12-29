import contextlib
import copy
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

from runner_platform import normal_unit as normal
from runner_platform import windows_ntfs_unit as windows
from runner_platform.common import InventoryError, digest, packed

ROOT = Path(__file__).resolve().parents[2]


def assignment():
    return dict(windows.ASSIGNMENT)


def fixture():
    rows, sources, observed, cases = [], {}, [], []
    for number in range(2):
        source = f"scripts/testing/test_old_{number}.py::OldTests.test_case_{number}"
        runtime = f"test_old_{number}.OldTests.test_case_{number}"
        rows.append(dict(source_id=source, definition_hash="0" * 64, collection_mode="discover",
                         runtime_aliases=[], subtest_obligations=[]))
        sources[source] = dict(classification="P", required_os=["linux", "macos", "windows"],
                               positive_os=["linux", "macos", "windows"], negative_os=[], subtest_obligations=[])
        observed.append(dict(definition_file=source.split("::")[0], definition_qualname=source.split("::")[1],
                             definition_hash="0" * 64, method=source.rsplit(".", 1)[1], runtime_id=runtime,
                             skipped=False, expected_failure=False))
        case = unittest.FunctionTestCase(lambda: None)
        case.id = lambda value=runtime: value
        cases.append(case)
    rows.append(dict(source_id=windows.SOURCE_ID, definition_hash="0" * 64, collection_mode="discover",
                     runtime_aliases=[], subtest_obligations=[]))
    sources[windows.SOURCE_ID] = assignment()
    runtime = "test_kle_host_workflow_fs." + windows.SOURCE_ID.split("::", 1)[1]
    observed.append(dict(definition_file=windows.FILE, definition_qualname=windows.SOURCE_ID.split("::", 1)[1],
                         definition_hash="0" * 64, method=windows.METHOD, runtime_id=runtime,
                         skipped=False, expected_failure=False))
    case = unittest.FunctionTestCase(lambda: None)
    case.id = lambda value=runtime: value
    cases.append(case)
    manifest = [dict(path=path, sha256="0" * 64) for path in sorted({row["source_id"].split("::")[0] for row in rows})]
    return (dict(schema_version=1, rows=rows, source_manifest=manifest, source_digest=digest(packed(manifest))),
            dict(schema_version=1, sources=sources), observed, cases)


class NtfsDomainFixture:
    def setUp(self):
        self.inventory, self.policy, self.observed, self.cases = fixture()

    def split(self, system="macos"):
        with patch.object(normal, "candidates", return_value=self.observed):
            return windows.split(self.inventory, self.policy, self.cases, ROOT, system)


    def record(self, system="windows"):
        domain, *_rest = self.split(system)
        record = {key: domain[key] for key in ("host_os", "required_pairs", "selected", "not_required")}
        record.update(kind="windows-ntfs-domain-only" if domain["selected"] else "windows-ntfs-not-required",
                      success=True, tests_run=len(domain["selected"]), skips=0,
                      completed_pairs=[[source, system] for source in domain["selected"]],
                      started=[self.cases[-1].id()] if domain["selected"] else [],
                      failures=[], errors=[], subtests=[], dynamic_groups=[], pending_subtest_obligations=[],
                      subtest_binding_complete=True, native=False, e2e=False)
        return domain, record

    def reject_fields(self, mutations):
        for system in ("windows", "macos", "linux"):
            domain, record = self.record(system)
            windows._verify_record(domain, record)
            for field, value in mutations:
                with self.subTest(system=system, field=field, value=value):
                    malformed = copy.deepcopy(record)
                    malformed[field] = value
                    with self.assertRaises(InventoryError):
                        windows._verify_record(domain, malformed)
