"""Unit tests for native IME log proof extraction."""

import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from native_ime_log_proof import MARKER, log_proof


JOB = "native-ime / Capture native IME (macos)"
STAMP = "2026-12-19T00:00:00Z "
NAME = "kle-native-ime-9001-2-macos"
ENCODED = json.dumps({"artifact_sha256": "a" * 64, "schema": "kle.native-ime.v1"},
                     sort_keys=True, separators=(",", ":"))


def row(step, body, *, stamp=True):
    return f"{JOB}\t{step}\t{STAMP if stamp else ''}{body}\n"


def valid():
    return (row("Checkout KLE", "checked out KLE_NATIVE_IME_MODE=ready") +
            row("Capture native IME", "captured") +
            row("Verify native IME evidence", "verified inputs") +
            row("Verify native IME evidence", MARKER + ENCODED) +
            row("Upload native IME evidence", "upload started") +
            row("Upload native IME evidence",
                f"Artifact {NAME} has been successfully uploaded! Final size is 10 bytes. "
                "Artifact ID is 456"))


class NativeImeLogProofTests(unittest.TestCase):
    def test_returns_artifact_id_and_marker_payload(self):
        self.assertEqual(log_proof(valid().encode(), JOB, NAME), (456, ENCODED))

    def test_requires_exact_marker_and_receipt_order(self):
        cases = (
            valid().replace(MARKER + ENCODED, MARKER + ENCODED + " "),
            valid().replace(MARKER + ENCODED, MARKER + ENCODED) +
            row("Verify native IME evidence", MARKER + ENCODED),
            valid().replace("Artifact ID is 456", "Artifact ID is 456\n"),
            valid().replace(NAME, "wrong-artifact"),
            valid() + row("Upload native IME evidence",
                          f"Artifact {NAME} has been successfully uploaded! missing ID"),
            valid().replace("Upload native IME evidence", "Capture native IME"),
            row("Upload native IME evidence",
                f"Artifact {NAME} has been successfully uploaded! Final size is 10 bytes. "
                "Artifact ID is 456") + row("Verify native IME evidence", MARKER + ENCODED),
        )
        for raw in cases:
            with self.subTest(raw=raw):
                with self.assertRaises(ValueError):
                    log_proof(raw.encode(), JOB, NAME)

    def test_rejects_other_markers_malformed_json_and_continuations(self):
        cases = (
            valid().replace(MARKER, "KLE_HOST_EFFECT_PROVENANCE_V1="),
            valid().replace(ENCODED, '{"schema":"kle.native-ime.v1",}'),
            valid().replace(row("Verify native IME evidence", MARKER + ENCODED),
                           row("Capture native IME", MARKER + ENCODED)),
            valid().replace("\t" + STAMP + MARKER, "\t" + MARKER),
        )
        for raw in cases:
            with self.subTest(raw=raw):
                with self.assertRaises(ValueError):
                    log_proof(raw.encode(), JOB, NAME)


if __name__ == "__main__":
    unittest.main()
