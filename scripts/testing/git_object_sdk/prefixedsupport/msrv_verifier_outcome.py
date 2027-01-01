"""Finite synthetic units and real temporary files; never compiler execution proof."""

from copy import deepcopy
from pathlib import Path

from .. import msrv_state as S


def normal_synthetic_join_does_not_rewrite_raw(self):
    before = deepcopy(self.f.audit)
    raw_bytes = Path(self.f.raw["report"]["path"]).read_bytes()
    result = self.f.verify()
    self.assertEqual(result["state"], "accepted", result)
    self.assertEqual(result["audit"], before)
    self.assertEqual(Path(self.f.raw["report"]["path"]).read_bytes(), raw_bytes)
    self.assertEqual(result["units"][0]["compiled_at_root_msrv"], "1.95.0")
    self.assertEqual(result["consumer"]["unit"], self.f.plan["consumer"])
    self.assertEqual(len(self.f.capture["sources"]), 1)


def no_capture_is_pending(self):
    result = S.verify(self.f.raw, self.f.plan, None, self.f.binding)
    self.assertEqual(result["state"], "pending")


def raw_pass_has_no_compile_claim(self):
    self.f.plan["units"][0]["metadata_rust_version"] = "1.95.0"
    self.f.plan["unknown_msrv"] = []
    self.f.audit.update(status="pass", ok=True, unknown_msrv=[])
    self.f.raw["exit_code"] = 0
    self.f.save_audit()
    result = self.f.verify()
    self.assertEqual(result["state"], "accepted", result)
    self.assertEqual(result["units"], [])


def raw_ordinary_error_cannot_be_rescued(self):
    self.f.audit["errors"] = ["ordinary error"]
    self.f.save_audit()
    self.rejected("failed")


def raw_partial_failure_cannot_be_rescued(self):
    self.f.raw["completed"] = False
    self.rejected("failed")


def raw_unknown_empty_exit1_is_not_permitted(self):
    self.f.audit["unknown_msrv"] = []
    self.f.save_audit()
    self.rejected("failed")


def raw_exit2_cannot_be_rescued(self):
    self.f.raw["exit_code"] = 2
    self.rejected("failed")


def raw_boolean_false_is_not_integer_exit(self):
    self.f.raw["exit_code"] = False
    self.rejected("failed")


def check_boolean_false_is_not_integer_exit(self):
    self.f.capture["exit_code"] = False
    self.rejected()


def nonmetadata_unknown_is_not_rescued(self):
    self.f.audit["unknown_msrv"] = ["sample-lib:sparse"]
    self.f.save_audit()
    self.rejected("failed")


def known_msrv_violation_is_not_rescued(self):
    self.f.plan["units"][0]["metadata_rust_version"] = "1.95.1"
    self.rejected("failed")


def changed_run_is_pending(self):
    self.f.capture["binding"] = {**self.f.binding, "run_id": "other"}
    self.rejected()


def raw_wrong_run_is_failed(self):
    self.f.raw["binding"] = {**self.f.binding, "run_id": "other"}
    self.rejected("failed")


def wrong_plan_hash_is_pending(self):
    self.f.capture["plan_sha256"] = "f" * 64
    result = S.verify(self.f.raw, self.f.plan, self.f.capture, self.f.binding)
    self.assertEqual(result["state"], "pending")


def check_nonzero_even_success_message(self):
    self.f.capture["exit_code"] = 101
    self.rejected()


def fresh_cache_is_not_evidence(self):
    self.f.artifacts[0]["fresh"] = True
    self.f.save_check()
    self.rejected()
