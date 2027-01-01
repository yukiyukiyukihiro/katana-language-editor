"""Log grammar units using retained rows from actual gh output, not fake GitHub IT."""

import json
import unittest
from pathlib import Path

import host_effect_github as host
import kle_host_workflow_logs as grammar
import kle_host_workflow_reviewed as source

STAMP = "2026-11-20T00:00:00Z "
JOB = "parser-unit-job"
NAME = "kle-host-effect-123-2-linux"


def row(step, body):
    return f"{JOB}\t{step}\t{body}\n"


def host_proofs():
    return (row("Verify host effect", STAMP + host.PROVENANCE_MARKER + "{}") +
            row("Upload host effect artifact", STAMP +
                f"Artifact {NAME} has been successfully uploaded! Final size is 10 bytes. Artifact ID is 456"))


def real_noise(job, step):
    path = Path(__file__).parent / "fixtures/kle_host_workflow/real_gh_rows.json"
    source_rows = json.loads(path.read_text())["source"]["rows"]
    return "".join(f"{job}\t{step}\t{body}\n" for record in source_rows
                   for _, label, body in [record.split("\t", 2)]
                   if label == "Upload source mapping input" and not grammar.proof_like(body))


class RealGhFormatTests(unittest.TestCase):
    def test_retained_real_step_bom_and_continuations(self):
        path = Path(__file__).parent / "fixtures/kle_host_workflow/real_gh_rows.json"
        vectors = json.loads(path.read_text())
        for case in ("linux", "source"):
            with self.subTest(case=case):
                vector = vectors[case]
                raw = ("\n".join(vector["rows"]) + "\n").encode()
                parsed = list(grammar.records(raw, vector["job"]))
                self.assertTrue(parsed)
                self.assertLessEqual(len(parsed), len(vector["rows"]))
                self.assertTrue(any("\ufeff" in row for row in vector["rows"]))

    def test_both_consumers_accept_step_bom_and_ignore_ordinary_continuation(self):
        raw = real_noise(JOB, "Capture host effect")
        raw += host_proofs().replace("\t" + STAMP, "\t\ufeff" + STAMP)
        self.assertEqual(host._uploaded_id(raw.encode(), JOB, NAME)[0], 456)
        source_raw = real_noise(JOB, "Validate reviewed source mapping")
        source_raw += row(source.UPLOAD_STEP, "\ufeff" + STAMP +
                          "Artifact reviewed has been successfully uploaded! Final size is 10 bytes. Artifact ID is 456")
        source_raw = source_raw.replace(JOB, source.SOURCE_JOB).encode()
        self.assertEqual(source.uploaded_source_id(source_raw, "reviewed"), 456)

    def test_both_consumers_reject_ambiguous_proofs(self):
        for case in ("continuation", "unknown-step", "wrong-step", "duplicate", "reverse",
                     "embedded-bom", "double-bom", "wrong-job", "other-receipt", "invalid-date"):
            with self.subTest(case=case), self.assertRaises(ValueError):
                host._uploaded_id(bad_host_log(case).encode(), JOB, NAME)

    def test_source_receipt_attribution_and_order(self):
        for case in ("continuation", "unknown-step", "wrong-step", "duplicate", "reverse",
                     "embedded-bom", "double-bom", "wrong-job", "other-receipt", "invalid-date"):
            with self.subTest(case=case), self.assertRaises(ValueError):
                source.uploaded_source_id(bad_source_log(case).encode(), "reviewed")


def bad_host_log(case):
    raw = host_proofs()
    return mutate(raw, case, "Upload host effect artifact")


def bad_source_log(case):
    raw = (row("Validate reviewed source mapping", STAMP + "checked") +
           row(source.UPLOAD_STEP, STAMP +
               "Artifact reviewed has been successfully uploaded! Final size is 10 bytes. Artifact ID is 456"))
    raw = mutate(raw, case, source.UPLOAD_STEP)
    return raw.replace(JOB, source.SOURCE_JOB)


def mutate(raw, case, upload):
    lines = raw.splitlines(keepends=True)
    if case == "continuation":
        return lines[0] + row(upload, STAMP + "ordinary output") + lines[-1].replace(STAMP, "")
    if case == "unknown-step":
        return raw.replace(upload, "UNKNOWN STEP")
    if case == "wrong-step":
        return raw.replace(upload, "wrong upload step")
    if case == "duplicate":
        return raw + lines[-1]
    if case == "reverse":
        return "".join(lines[::-1]) + lines[0]
    if case == "embedded-bom":
        return lines[0] + lines[0].replace(STAMP, "\ufeff" + STAMP) + lines[-1]
    if case == "double-bom":
        return raw.replace(STAMP, "\ufeff\ufeff" + STAMP)
    if case == "other-receipt":
        return raw + lines[-1].replace(NAME, "other").replace("Artifact reviewed ", "Artifact other ")
    if case == "invalid-date":
        return raw.replace("2026-11-20", "2026-19-20")
    return raw.replace(JOB, "wrong-job")


if __name__ == "__main__":
    unittest.main()
