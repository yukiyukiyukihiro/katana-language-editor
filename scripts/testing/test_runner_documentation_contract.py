"""Documentation comparator units; not OS execution or native acceptance."""

import copy
import unittest

from runner_documentation_contract import SEALED_NTFS_SOURCE
from test_runner_platform_inventory import documented_policy_errors

ORDINARY = "scripts/testing/test_sample.py::Sample.test_portable"


def assignment(systems):
    return dict(classification="P", positive_os=list(systems), negative_os=[],
                required_os=list(systems), subtest_obligations=[])


def baseline():
    return {ORDINARY: assignment(["linux", "macos", "windows"]),
            SEALED_NTFS_SOURCE: assignment(["windows"])}


def errors(required, documented=None):
    if documented is None:
        documented = {ORDINARY: "P", SEALED_NTFS_SOURCE: "P"}
    return documented_policy_errors(documented, required, set())


def changed_ntfs(field, value):
    required = baseline()
    required[SEALED_NTFS_SOURCE][field] = value
    return required


class DocumentationContractTests(unittest.TestCase):
    def test_portable_three_os_and_exact_sealed_ntfs_windows_are_accepted(self):
        self.assertEqual(errors(baseline()), [])
        ordinary = {ORDINARY: assignment(["linux", "macos", "windows"])}
        self.assertEqual(errors(ordinary, {ORDINARY: "P"}), [])
        ntfs = {SEALED_NTFS_SOURCE: assignment(["windows"])}
        self.assertEqual(errors(ntfs, {SEALED_NTFS_SOURCE: "P"}), [])

    def test_narrowed_portable_and_missing_or_extended_ntfs_are_rejected(self):
        self.assertEqual(errors(baseline()), [])
        ordinary = baseline()
        ordinary[ORDINARY] = assignment(["windows"])
        self.assertTrue(errors(ordinary))
        self.assertTrue(errors(changed_ntfs("required_os", ["linux"])))
        self.assertTrue(errors(changed_ntfs("positive_os", ["macos"])))
        self.assertTrue(errors(changed_ntfs("required_os", ["linux", "macos", "windows"])))
        self.assertTrue(errors(changed_ntfs("negative_os", ["linux"])))
        self.assertTrue(errors(changed_ntfs("subtest_obligations", [{"invented": True}])))
        missing = baseline()
        del missing[SEALED_NTFS_SOURCE]["required_os"]
        self.assertTrue(errors(missing))
        self.assertTrue(errors({ORDINARY: baseline()[ORDINARY]}))
        self.assertTrue(errors(baseline(), {ORDINARY: "P"}))
        extended = changed_ntfs("extra", True)
        self.assertTrue(errors(extended))
        foreign = copy.deepcopy(baseline())
        foreign[SEALED_NTFS_SOURCE + "_foreign"] = foreign.pop(SEALED_NTFS_SOURCE)
        self.assertTrue(errors(foreign, {ORDINARY: "P", SEALED_NTFS_SOURCE + "_foreign": "P"}))


if __name__ == "__main__":
    unittest.main()
