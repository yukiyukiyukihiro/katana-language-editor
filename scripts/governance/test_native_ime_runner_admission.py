"""Unit tests for the GitHub runner inventory admission contract."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from native_ime_runner_admission import admission


def runner(identity, os, *, status="online", busy=False, dedicated=True):
    labels = [
        {"id": 1, "name": "self-hosted", "type": "read-only"},
        {"id": 2, "name": os, "type": "read-only"},
        {"id": 3, "name": "X64", "type": "read-only"},
    ]
    if dedicated:
        labels.append({"id": 4, "name": "kle-native-ime", "type": "custom"})
    return {"id": identity, "os": os, "status": status, "busy": busy, "labels": labels}


def page(items, total=None):
    return {"total_count": len(items) if total is None else total, "runners": items}


class NativeImeRunnerAdmissionTests(unittest.TestCase):
    def test_empty_registered_inventory_has_no_candidate_on_any_os(self):
        result = admission([page([])])
        self.assertEqual(result["registered"], 0)
        self.assertEqual(result["platforms"], {
            os: {"ready": [], "busy": [], "offline": []}
            for os in ("macos", "windows", "linux")
        })

    def test_pagination_and_mixed_case_names_keep_three_os_separate(self):
        listed = [runner(42, "macOS"), runner(18, "Windows"), runner(7, "Linux")]
        result = admission([page(listed[:1], 3), page(listed[1:], 3)])
        self.assertEqual(result["registered"], 3)
        self.assertEqual(
            {os: state["ready"] for os, state in result["platforms"].items()},
            {"macos": [42], "windows": [18], "linux": [7]},
        )

    def test_only_online_idle_dedicated_runners_can_enter_ready(self):
        katana = runner(4, "macOS", dedicated=False)
        katana["labels"].append({"name": "katana-native-e2e", "type": "custom"})
        result = admission([page([
            runner(8, "Linux", busy=True),
            runner(7, "Linux", status="offline"),
            runner(9, "Linux"),
            katana,
            runner(6, "Windows", dedicated=False),
        ])])
        self.assertEqual(result["platforms"]["linux"], {
            "ready": [9], "busy": [8], "offline": [7],
        })
        self.assertEqual(result["platforms"]["macos"]["ready"], [])
        self.assertEqual(result["platforms"]["windows"]["ready"], [])

    def test_rejects_partial_changed_and_duplicate_pages(self):
        item = runner(7, "Linux")
        for pages in ([], [page([item], 2)], [page([item], 2), page([], 1)],
                      [page([item], 2), page([item], 2)]):
            with self.subTest(pages=pages), self.assertRaises(ValueError):
                admission(pages)

    def test_rejects_katana_shared_label_on_dedicated_runner(self):
        for shared in ("katana-native-e2e", "krr-shared"):
            item = runner(7, "macOS")
            item["labels"].append({"name": shared, "type": "custom"})
            with self.subTest(shared=shared), self.assertRaises(ValueError):
                admission([page([item])])

    def test_requires_real_os_and_label_type_on_dedicated_runner(self):
        wrong_os = runner(7, "Linux")
        wrong_os["labels"][1]["name"] = "Windows"
        conflicting_os = runner(7, "Linux")
        conflicting_os["labels"].append({"name": "Windows", "type": "read-only"})
        spoofed_type = runner(7, "Linux")
        spoofed_type["labels"][1]["type"] = "custom"
        hosted = runner(7, "Linux")
        hosted["labels"].pop(0)
        for entry in (wrong_os, conflicting_os, spoofed_type, hosted, runner(7, "other")):
            with self.subTest(entry=entry), self.assertRaises(ValueError):
                admission([page([entry])])

    def test_rejects_noncanonical_counts_ids_and_status_fields(self):
        base = runner(7, "Linux")
        for patch in ({"id": True}, {"id": 0}, {"busy": "false"}, {"status": "unknown"},
                      {"status": []}):
            with self.subTest(patch=patch), self.assertRaises(ValueError):
                admission([page([{**base, **patch}])])
        with self.assertRaises(ValueError):
            admission([page([base], True)])


if __name__ == "__main__":
    unittest.main()
