"""Regression checks for mandatory SDK discovery and policy admission."""

import unittest
from pathlib import Path

from runner_platform.common import InventoryError, read_json
from runner_platform.definition_paths import SDK as SDK_PREFIX, source_id
from runner_platform.inventory import build_inventory, validate_policy


ROOT = Path(__file__).resolve().parents[2]


def flatten(suite):
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            yield from flatten(item)
        else:
            yield item


class MandatoryDiscoveryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inventory = build_inventory(ROOT)
        cls.policy_path = ROOT / "scripts/testing/runner_platform/policy.json"
        cls.policy = read_json(cls.policy_path)
        cls.rows = {row["source_id"]: row for row in cls.inventory["rows"]}

    def test_unittest_discover_finds_each_sdk_test_once_and_unskipped(self):
        suite = unittest.TestLoader().discover(str(ROOT / "scripts/testing"), pattern="test_*.py")
        sdk_tests = [test for test in flatten(suite)
                     if test.__class__.__module__.startswith("git_object_sdk.")]
        names = [source_id(f"scripts/testing/{test.__class__.__module__.replace('.', '/')}.py",
                           f"{test.__class__.__name__}.{test._testMethodName}") for test in sdk_tests]
        expected = sorted(source for source in self.rows if source.startswith(SDK_PREFIX))
        self.assertEqual(sorted(names), expected)
        self.assertEqual(len(names), len(set(names)))
        self.assertFalse([test.id() for test in sdk_tests
                          if getattr(test.__class__, "__unittest_skip__", False)
                          or getattr(getattr(test, test._testMethodName), "__unittest_skip__", False)])

    def test_policy_must_keep_every_sdk_id_and_obligation(self):
        validate_policy(self.inventory, self.policy)
        sdk_id = next(source for source, row in self.rows.items()
                      if source.startswith(SDK_PREFIX) and row["subtest_obligations"])
        missing_id = {**self.policy, "sources": dict(self.policy["sources"])}
        del missing_id["sources"][sdk_id]
        with self.assertRaisesRegex(InventoryError, "policy ID domain differs"):
            validate_policy(self.inventory, missing_id)

        disconnected = {**self.policy, "sources": dict(self.policy["sources"])}
        disconnected["sources"][sdk_id] = dict(disconnected["sources"][sdk_id])
        disconnected["sources"][sdk_id]["subtest_obligations"] = []
        with self.assertRaisesRegex(InventoryError, "subTest callsite domain differs"):
            validate_policy(self.inventory, disconnected)


if __name__ == "__main__":
    unittest.main()
