"""Unit tests for native IME job admission."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from native_ime_job_admission import _run, admit_jobs


SHA = "a" * 40
PLATFORMS = ("macos", "windows", "linux")
STEP_NAMES = (
    "Checkout KLE",
    "Require provisioned IME driver",
    "Build KLE Storybook",
    "Capture native IME",
    "Verify native IME evidence",
    "Upload native IME evidence",
)
RUN = {
    "id": 9001, "run_attempt": 2, "head_sha": SHA, "workflow_id": 77,
    "path": ".github/workflows/release.yml", "event": "workflow_dispatch",
    "status": "completed", "conclusion": "success",
    "repository": {"full_name": "yukiyukiyukihiro/katana-language-editor"},
    "head_repository": {"full_name": "yukiyukiyukihiro/katana-language-editor"},
}
def steps(*, numbers=None, names=STEP_NAMES):
    numbers = numbers or (1, 2, 4, 5, 6, 7)
    return [
        {"name": name, "number": number, "status": "completed", "conclusion": "success"}
        for name, number in zip(names, numbers)
    ]
def job(platform, *, job_id=None, runner_id=None, **changes):
    index = PLATFORMS.index(platform) + 1
    value = {
        "id": 100 + index if job_id is None else job_id,
        "name": f"native-ime / Capture native IME ({platform})",
        "run_id": 9001,
        "run_attempt": 2,
        "head_sha": SHA,
        "status": "completed",
        "conclusion": "success",
        "runner_id": 700 + index if runner_id is None else runner_id,
        "runner_name": f"KLE Native IME {platform}",
        "runner_group_name": "kle-native-ime",
        "labels": ["self-hosted", platform, "kle-native-ime"],
        "steps": steps(),
    }
    value.update(changes)
    return value
def page(items, total):
    return {"total_count": total, "jobs": items}
class NativeImeJobAdmissionTests(unittest.TestCase):
    def test_admits_exact_successful_jobs_across_complete_pages(self):
        selected = [job(platform) for platform in PLATFORMS]
        unrelated = {**job("linux", job_id=999, runner_id=999),
                     "name": "lint / unrelated", "labels": ["ubuntu-latest"]}
        result = admit_jobs(
            [page([unrelated, selected[0]], 4), page(selected[1:], 4)],
            trigger_sha=SHA, run_id=9001, attempt=2,
        )
        self.assertEqual(result, {
            platform: {"job_id": item["id"], "runner_id": item["runner_id"],
                       "runner_name": item["runner_name"]}
            for platform, item in zip(PLATFORMS, selected)
        })

    def test_requires_one_exact_job_for_each_platform(self):
        selected = [job(platform) for platform in PLATFORMS]
        for replacement in (
            selected[:2],
            selected + [job("linux", job_id=404, runner_id=804)],
        ):
            with self.subTest(count=len(replacement)), self.assertRaises(ValueError):
                admit_jobs([page(replacement, len(replacement))],
                           trigger_sha=SHA, run_id=9001, attempt=2)

    def test_rejects_duplicate_job_or_runner_ids_including_unrelated_jobs(self):
        selected = [job(platform) for platform in PLATFORMS]
        duplicate_job = {**job("linux", job_id=selected[0]["id"], runner_id=804),
                         "name": "other"}
        duplicate_runner = {**job("linux", job_id=404, runner_id=selected[0]["runner_id"]),
                            "name": "other"}
        for extra in (duplicate_job, duplicate_runner):
            with self.subTest(extra=extra):
                with self.assertRaises(ValueError):
                    admit_jobs([page(selected + [extra], 4)],
                               trigger_sha=SHA, run_id=9001, attempt=2)
        selected[1]["runner_id"] = selected[0]["runner_id"]
        with self.assertRaises(ValueError):
            admit_jobs([page(selected, 3)], trigger_sha=SHA, run_id=9001, attempt=2)

    def test_rejects_wrong_run_candidate_attempt_and_incomplete_job(self):
        for change in (
            {"run_id": 9002}, {"run_attempt": 1}, {"head_sha": "b" * 40},
            {"status": "in_progress"}, {"conclusion": "failure"},
            {"id": 0}, {"runner_id": 0},
        ):
            entries = [job(platform, **change) for platform in PLATFORMS]
            with self.subTest(change=change), self.assertRaises(ValueError):
                admit_jobs([page(entries, 3)], trigger_sha=SHA, run_id=9001, attempt=2)

    def test_rejects_hosted_or_nonexact_runner_labels(self):
        for change in (
            {"runner_group_name": "GitHub Actions"},
            {"runner_group_name": ""},
            {"runner_name": None}, {"runner_name": 701}, {"runner_name": ""},
            {"runner_name": " macos"}, {"runner_name": "mac\nos"},
            {"labels": ["self-hosted", "macos"]},
            {"labels": ["self-hosted", "macos", "kle-native-ime", "extra"]},
            {"labels": ["self-hosted", "windows", "kle-native-ime"]},
        ):
            entries = [job(platform, **change) for platform in PLATFORMS]
            with self.subTest(change=change), self.assertRaises(ValueError):
                admit_jobs([page(entries, 3)], trigger_sha=SHA, run_id=9001, attempt=2)

    def test_requires_unique_successful_steps_in_api_and_list_order(self):
        failed_capture = steps()
        failed_capture[3]["conclusion"] = "failure"
        skipped_driver = steps()
        skipped_driver[1]["conclusion"] = "skipped"
        for change in (
            {"steps": steps(names=STEP_NAMES[:-1])},
            {"steps": steps(names=STEP_NAMES[:1] + STEP_NAMES[2:])},
            {"steps": steps(names=STEP_NAMES[:2] + STEP_NAMES[1:2] + STEP_NAMES[3:])},
            {"steps": steps(numbers=(1, 4, 2, 5, 6, 7))},
            {"steps": steps(names=STEP_NAMES[::-1])},
            {"steps": failed_capture},
            {"steps": skipped_driver},
        ):
            entries = [job(platform, **change) for platform in PLATFORMS]
            with self.subTest(change=change), self.assertRaises(ValueError):
                admit_jobs([page(entries, 3)], trigger_sha=SHA, run_id=9001, attempt=2)

    def test_rejects_missing_or_partial_pages(self):
        selected = [job(platform) for platform in PLATFORMS]
        for pages in ([], [page(selected, 4)], [page(selected[:1], 3), page(selected[1:], 4)],
                      [page(selected[:1], 3), page(selected[1:], 3), page([], 3)]):
            with self.subTest(pages=pages), self.assertRaises(ValueError):
                admit_jobs(pages, trigger_sha=SHA, run_id=9001, attempt=2)

    def test_run_requires_official_successful_trigger_metadata(self):
        _run(RUN, SHA, 9001, 2)
        for change in (
            {"repository": {"full_name": "other/repo"}}, {"run_attempt": 1},
            {"path": ".github/workflows/other.yml"}, {"event": "push"},
            {"status": "queued"}, {"status": "completed", "conclusion": "failure"},
        ):
            record = {**RUN, **change}
            with self.subTest(change=change), self.assertRaises(ValueError):
                _run(record, SHA, 9001, 2)


if __name__ == "__main__":
    unittest.main()
