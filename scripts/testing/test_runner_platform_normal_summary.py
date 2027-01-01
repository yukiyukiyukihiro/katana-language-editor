"""Unit coverage for reporting the old-suite unittest result."""

import unittest

from runner_platform.normal_unit import old_suite_summary


class OldSuiteSummaryTests(unittest.TestCase):
    def test_same_high_run_count_does_not_hide_failures(self):
        passed = unittest.TestResult()
        passed.testsRun = 1524
        failed = unittest.TestResult()
        failed.testsRun = 1524
        for _ in range(3):
            failed.addFailure(self, (AssertionError, AssertionError("failure"), None))

        self.assertEqual(old_suite_summary(passed), {
            "kind": "normal-unit-old-suite-result",
            "tests_run": 1524,
            "failures": 0,
            "errors": 0,
            "skips": 0,
            "expected_failures": 0,
            "unexpected_successes": 0,
            "success": True,
        })
        self.assertEqual(old_suite_summary(failed), {
            **old_suite_summary(passed), "failures": 3, "success": False,
        })

    def test_error_is_unsuccessful(self):
        result = unittest.TestResult()
        result.startTest(self)
        result.addError(self, (RuntimeError, RuntimeError("error"), None))

        summary = old_suite_summary(result)
        self.assertEqual(summary["errors"], 1)
        self.assertIs(summary["success"], False)

    def test_unexpected_success_is_unsuccessful(self):
        result = unittest.TestResult()
        result.startTest(self)
        result.addUnexpectedSuccess(self)

        summary = old_suite_summary(result)
        self.assertEqual(summary["unexpected_successes"], 1)
        self.assertIs(summary["success"], False)

    def test_empty_and_non_failing_outcomes_are_successful(self):
        result = unittest.TestResult()
        empty = old_suite_summary(result)
        self.assertEqual(empty["tests_run"], 0)
        self.assertIs(empty["success"], True)

        result.startTest(self)
        result.addSuccess(self)
        result.startTest(self)
        result.addSkip(self, "skip")
        result.startTest(self)
        result.addExpectedFailure(self, (AssertionError, AssertionError("expected"), None))

        self.assertEqual(old_suite_summary(result), {
            **empty, "tests_run": 3, "skips": 1, "expected_failures": 1,
        })
