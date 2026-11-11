"""Admission tests for the private workspace comparison runner."""

import math
import time
import unittest

from workspace_content_oracle_run import run_comparison


class ComparisonAdmissionTests(unittest.TestCase):
    class ExplodingRoot:
        def __fspath__(self):
            raise AssertionError("receipt/filesystem validation was reached")

    def invoke_with_invalid_receipts(self, deadline):
        return run_comparison(self.ExplodingRoot(), None, None, None, None, None,
                              None, None, None, deadline)

    def test_invalid_deadline_is_rejected_before_receipt_validation(self):
        for deadline in (True, False, "invalid", math.nan, math.inf, -math.inf):
            with self.subTest(deadline=deadline):
                with self.assertRaisesRegex(
                        ValueError, "^deadline must be a finite absolute monotonic time$"):
                    self.invoke_with_invalid_receipts(deadline)

    def test_overbudget_deadline_is_rejected_before_receipt_validation(self):
        for deadline in (time.monotonic() + 1200, 10**1000):
            with self.subTest(deadline_type=type(deadline).__name__):
                with self.assertRaisesRegex(
                        ValueError,
                        "^comparison deadline exceeds the 600-second limit$"):
                    self.invoke_with_invalid_receipts(deadline)

    def test_expired_deadline_is_rejected_before_receipt_validation(self):
        for deadline in (time.monotonic() - 1, -(10**1000)):
            with self.subTest(deadline_type=type(deadline).__name__):
                with self.assertRaisesRegex(
                        TimeoutError, "^comparison deadline expired$"):
                    self.invoke_with_invalid_receipts(deadline)

    def test_noncallable_checkpoint_is_rejected_before_filesystem_and_receipts(self):
        for checkpoint in (False, True, 0, "owner", {}):
            with self.subTest(checkpoint=checkpoint), self.assertRaisesRegex(TypeError, "before_launch"):
                run_comparison(self.ExplodingRoot(), None, None, None, None, None,
                               None, None, None, time.monotonic() + 1,
                               before_launch=checkpoint)


if __name__ == "__main__":
    unittest.main()
