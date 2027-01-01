"""Negative unit evidence cannot be promoted into a private comparison success."""

import unittest

from workspace_content_oracle_controller.finalize import finalize
from workspace_content_oracle_producer.common import write_json
from test_workspace_content_oracle_producer_support import frame_fixture


class FinalizeUnits(unittest.TestCase):
    def prepared(self):
        frame, context = frame_fixture(self)
        write_json(frame / "controller-context.json", dict(context=context))
        return frame

    def test_missing_outer_results_cannot_promote(self):
        frame = self.prepared()
        with self.assertRaises(FileNotFoundError):
            finalize(frame, 0)
        self.assertFalse((frame / "comparison.final.json").exists())

    def test_failed_postflight_and_remaining_group_cannot_promote(self):
        for failure in ("postflight", "group", "resource"):
            with self.subTest(failure=failure):
                frame = self.prepared()
                for name in ("exit.txt", "stage-exit.txt", "postflight-exit.txt", "admission-exit.txt"):
                    (frame / name).write_bytes(b"0\n")
                (frame / "remaining-stage-group.txt").write_bytes(b"")
                if failure == "postflight":
                    (frame / "postflight-exit.txt").write_bytes(b"1\n")
                elif failure == "group":
                    (frame / "remaining-stage-group.txt").write_bytes(b"unit remaining owner\n")
                else:
                    (frame / "resource-stop.txt").write_bytes(b"unit stopped\n")
                with self.assertRaises(ValueError):
                    finalize(frame, 0)
                self.assertFalse((frame / "comparison.final.json").exists())


if __name__ == "__main__":
    unittest.main()
