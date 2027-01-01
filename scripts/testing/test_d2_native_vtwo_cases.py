"""Fixed Cargo target spelling and native inventory-bound exact output."""

import copy
import unittest

from d2_native.case_replay import exact
from d2_native.case_unit_support import metadata_fixture
from d2_native.d08_replay_fixtures import context, rows_for
from d2_native.d08_replay_raw import only_target, raw
from d2_native.native_cases import CASES
from d2_native.source import packed
from d2_native.target_metadata import parse as metadata


class NativeCaseContractTests(unittest.TestCase):
    def test_filtered_count_matches_complete_target_inventory(self):
        for case in CASES:
            filtered = len(only_target(rows_for(context("Darwin", "native"), case["scope"], True),
                                      case["target"])) - 1
            rows = {(case["target"], case["test_id"])} | {
                (case["target"], "inventory_" + str(index)) for index in range(filtered)}
            good = raw({(case["target"], case["test_id"])}, filtered=filtered)
            self.assertEqual(exact(good, 0, case, rows), {(case["target"], case["test_id"])})
            with self.assertRaises(ValueError):
                exact(good.replace(f"{filtered} filtered out".encode(), b"999999 filtered out"), 0, case, rows)
            with self.assertRaises(ValueError):
                exact(good, 0, case, rows | {(case["target"], "inventory_extra")})

    def test_hyphen_cargo_target_is_not_underscore_alias(self):
        good = metadata_fixture()
        self.assertEqual(metadata(packed(good), 0), good)
        changed = copy.deepcopy(good)
        changed["packages"][0]["targets"][1]["name"] = "kle_storybook"
        with self.assertRaises(ValueError):
            metadata(packed(changed), 0)
