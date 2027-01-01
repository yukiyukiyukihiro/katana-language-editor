import json
from pathlib import Path
import tempfile
import unittest

from collector_readiness_replay import CASES, inspect_run, new_output, read_case


def record() -> dict:
    return {
        "launch": {"started": 1, "deadline": 1.5, "seconds": 0.5}, "deadline": 1.5,
        "processes": [{"complete": True, "returncode": -15, "repeated_wait": -15,
                       "wait_errors": [], "pipes_closed": dict.fromkeys(("stdout", "stderr", "stdin"), True),
                       "workers_alive": dict.fromkeys(("stdout", "stderr", "stdin", "wait"), False)}],
        "import_marker_present": True, "readiness": {"reads": 1, "error": None},
    }


def write_record(case: Path, value: dict) -> Path:
    transport = case / "transport"
    transport.mkdir(parents=True, exist_ok=True)
    output = transport / "ownership-example.json"
    output.write_text(json.dumps(value), encoding="utf-8")
    return output


class CollectorReadinessReplayTests(unittest.TestCase):
    def test_missing_duplicate_or_skipped_case_cannot_pass(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for case in CASES:
                write_record(root / case, record())
            log = "\n".join(f"{case.rsplit('.', 1)[1]} ({case}) ... ok" for case in CASES)
            outcomes, errors = inspect_run(root, log)
            self.assertEqual(set(outcomes), set(CASES))
            self.assertEqual(errors, [])
            for bad_log in ("", log + "\n" + log, log.replace(" ... ok", " ... skipped 'x'")):
                with self.subTest(bad_log=bad_log):
                    self.assertTrue(inspect_run(root, bad_log)[1])
            write_record(root / CASES[0], record()).unlink()
            self.assertTrue(inspect_run(root, log)[1])

    def test_rejects_wrong_deadline_or_incomplete_reap(self):
        with tempfile.TemporaryDirectory() as directory:
            case = Path(directory) / CASES[0]
            value = record()
            value["launch"]["deadline"] = 1.6
            write_record(case, value)
            with self.assertRaisesRegex(ValueError, "0.5s deadline"):
                read_case(case)
            for alive in (True, 0):
                value = record()
                value["processes"][0]["workers_alive"]["wait"] = alive
                write_record(case, value)
                with self.assertRaisesRegex(ValueError, "incomplete collector process recovery"):
                    read_case(case)

    def test_output_must_be_new_and_inside_repository_tmp(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            output = new_output(root, Path("tmp/run"))
            self.assertEqual(output, root / "tmp/run")
            with self.assertRaises(FileExistsError):
                new_output(root, output)
            with self.assertRaises(ValueError):
                new_output(root, Path("tmp/../run"))
