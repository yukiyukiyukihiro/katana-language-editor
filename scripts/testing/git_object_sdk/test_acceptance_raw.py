"""Finite synthetic evidence tests, not build or live guard success."""

import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

from . import acceptance as A, msrv_files as F

from .prefixedsupport.normal_entry_fixtures import module_fixture
from .prefixedsupport.acceptance_files import scratch, create_file


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


class Case(unittest.TestCase):
    def setUp(self):
        self.path = scratch(self, RUN)

    file = create_file


class RawTests(Case):
    def fixture(self, pending=True):
        source = self.file("source.rs")
        self.inputs = F.inventory([source])
        self.bound = {"run_id": "finite-run"}
        self.plan = {"contract_id": "finite", "target": "native",
                     "unknown_msrv": ["sdk@1.0.0:metadata"] if pending else []}
        self.report = {"schema": "kle-sdk-audit-result-v1", "errors": [], "input_sha256": self.inputs,
                       "target": "native", "contract_id": "finite", "status": "pending" if pending else "pass",
                       "ok": not pending, "unknown_msrv": self.plan["unknown_msrv"][:]}
        self.argv = A.raw_argv(self.path)
        self.raw = {"binding": self.bound, "argv": self.argv, "completed": True, "exit_code": 1 if pending else 0,
                    "stdout": F.descriptor(self.file("stdout")), "stderr": F.descriptor(self.file("stderr")),
                    "report": F.dump(self.path / "audit.json", self.report)}

    def classify(self):
        return A.classify(self.raw, self.plan, self.bound, self.inputs, self.argv)

    def rewrite_report(self):
        Path(self.raw["report"]["path"]).write_text(json.dumps(self.report))
        self.raw["report"] = F.descriptor(self.path / "audit.json")

    def test_pending_exact_unknown(self):
        self.fixture()
        self.assertEqual(self.classify(), "awaiting_msrv")

    def test_raw_pass_separate(self):
        self.fixture(False)
        self.assertEqual(self.classify(), "accepted")

    def test_exit_matrix_rejected(self):
        self.fixture()
        for code in (0, 2, -15, True, False, "1", None):
            with self.subTest(exit=code):
                self.raw["exit_code"] = code
                with self.assertRaises(ValueError):
                    self.classify()

    def test_generic_error_not_pending(self):
        self.fixture()
        self.report["errors"] = ["ordinary failure"]
        self.rewrite_report()
        with self.assertRaises(ValueError):
            self.classify()

    def test_incomplete_not_pending(self):
        self.fixture()
        self.raw["completed"] = False
        with self.assertRaises(ValueError):
            self.classify()

    def test_unknown_matrices_rejected(self):
        self.fixture()
        for unknown in ([], ["other:metadata"], ["sdk@1.0.0:metadata"] * 2, None):
            with self.subTest(unknown=unknown):
                self.report["unknown_msrv"] = unknown
                self.rewrite_report()
                with self.assertRaises(ValueError):
                    self.classify()

    def test_input_subset_not_trusted(self):
        self.fixture()
        self.report["input_sha256"] = {}
        self.rewrite_report()
        with self.assertRaisesRegex(ValueError, "source set"):
            self.classify()

    def test_input_superset_not_trusted(self):
        self.fixture()
        self.report["input_sha256"][str(self.file("extra"))] = "a" * 64
        self.rewrite_report()
        with self.assertRaises(ValueError):
            self.classify()

    def test_raw_and_source_tamper_rejected(self):
        self.fixture()
        Path(self.raw["stdout"]["path"]).write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self.classify()

    def test_source_postflight_tamper(self):
        self.fixture()
        Path(next(iter(self.inputs))).write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self.classify()

    def test_other_run_rejected(self):
        self.fixture()
        self.raw["binding"] = {"run_id": "other"}
        with self.assertRaises(ValueError):
            self.classify()

    def test_command_extension_rejected(self):
        self.fixture()
        self.raw["argv"] = self.argv + ["--skip"]
        with self.assertRaises(ValueError):
            self.classify()

    def test_real_fixed_cli_exit_and_raw_bytes(self):
        frame = self.path / "frame"
        frame.mkdir()
        interpreter = A.PYTHON if sys.platform == "darwin" else sys.executable
        with patch.object(A, "PYTHON", interpreter):
            receipt = A.run_raw(frame, {"run_id": "finite"})
            self.assertIs(type(receipt["exit_code"]), int)
            self.assertEqual(receipt["exit_code"], 1)
            self.assertEqual(receipt["argv"], A.raw_argv(frame))
            self.assertIsNone(receipt["report"])
            self.assertTrue(F.receipt(receipt["stderr"]))
            self.assertEqual(F.receipt(receipt["stdout"]), b"")
            with self.assertRaises(FileExistsError):
                A.run_raw(frame, {})
