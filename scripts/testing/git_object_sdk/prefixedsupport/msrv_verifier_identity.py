"""Finite synthetic units and real temporary files; never compiler execution proof."""

from copy import deepcopy
import json
from pathlib import Path

from .. import evidence as E
from .. import msrv_state as S


def wrong_identity(self):
    self.f.artifacts[0]["package_id"] = E.REGISTRY + "#sample-lib@2.0.0"
    self.f.save_check()
    self.rejected()


def wrong_source_identity(self):
    self.f.plan["units"][0]["source"] = "git+https://example.invalid/sample"
    self.rejected("failed")


def wrong_target_source(self):
    self.f.artifacts[0]["target"] = {**self.f.artifacts[0]["target"], "src_path": str(self.root / "copied.rs")}
    self.f.save_check()
    self.rejected()


def wrong_features(self):
    self.f.artifacts[0]["features"] = ["alpha"]
    self.f.save_check()
    self.rejected()


def split_feature_union_not_joined(self):
    artifact = self.f.artifacts[0]
    self.f.artifacts = [{**artifact, "features": ["alpha"]}, {**artifact, "features": ["beta"]}]
    self.f.save_check()
    self.rejected()


def host_cannot_satisfy_target(self):
    env, argv = self.f.invocations[0]
    self.f.invocations[0] = (env, argv[:-2])
    self.f.save_check()
    self.rejected()


def test_artifact_cannot_satisfy_library(self):
    self.f.artifacts[0]["profile"]["test"] = True
    self.f.save_check()
    self.rejected()


def duplicate_artifact_is_ambiguous(self):
    self.f.artifacts.append(deepcopy(self.f.artifacts[0]))
    self.f.save_check()
    self.rejected()


def duplicate_invocation_is_ambiguous(self):
    self.f.invocations.append(deepcopy(self.f.invocations[0]))
    self.f.save_check()
    self.rejected()


def json_duplicate_rejected(self):
    self.f.save_check(stdout=b'{"reason":"build-finished","success":false,"success":true}\n')
    self.rejected()


def json_nonfinite_rejected(self):
    self.f.save_check(stdout=b'{"reason":"build-finished","success":true,"n":NaN}\n')
    self.rejected()


def malformed_artifact_target_is_pending_not_exception(self):
    self.f.artifacts[0]["target"] = []
    self.f.save_check()
    self.rejected()


def malformed_capture_is_pending_not_exception(self):
    result = S.verify(self.f.raw, self.f.plan, [], self.f.binding)
    self.assertEqual(result["state"], "pending")


def compiler_error_even_exit0_is_pending(self):
    self.f.messages.append({"reason": "compiler-message", "message": {"level": "error"}})
    self.f.save_check()
    self.rejected()


def raw_json_duplicate_is_failed(self):
    self.f.raw["report"] = self.f.write("audit.json", b'{"schema":"bad","schema":"kle-sdk-audit-result-v1"}')
    self.rejected("failed")


def missing_required_output_is_pending(self):
    file = Path(self.f.artifacts[0]["filenames"][0])
    file.rename(file.with_suffix(".gone"))
    self.rejected()


def extracted_source_inventory_cannot_omit_file(self):
    self.f.capture["sources"][self.f.pid]["files"].pop("src/lib.rs")
    self.rejected()


def duplicate_plan_unit_is_failed(self):
    self.f.plan["units"].append(deepcopy(self.f.plan["units"][0]))
    self.rejected("failed")


def json_exponent_overflow_is_pending(self):
    self.f.save_check(stdout=b'{"reason":"build-finished","success":true,"n":1e999}\n')
    self.rejected()


def nonfinite_capture_field_is_pending(self):
    self.f.capture["other"] = float("inf")
    self.rejected()


def conflicting_native_cfg_is_pending(self):
    toolchain = self.f.capture["toolchain"]
    toolchain["host_cfg"] += 'target_os="linux"\n'
    toolchain["target_cfg"] = toolchain["host_cfg"]
    self.rejected()


def malformed_child_is_pending(self):
    self.f.capture["child"] = []
    self.rejected()


def producer_observation_errors_are_pending(self):
    self.f.capture["observation_errors"] = ["missing source preflight"]
    self.rejected()


def raw_report_contract_mismatch_is_failed(self):
    self.f.audit["contract_id"] = "other"
    self.f.save_audit()
    self.rejected("failed")


def postflight_bound_freeze_changed_is_pending(self):
    self.f.capture["binding"] = {**self.f.binding, "freeze_sha256": "e" * 64}
    self.rejected()


def unknown_running_program_is_pending(self):
    self.f.executions.append(({}, [str(self.root / "unknown")]))
    self.f.save_check()
    self.rejected()
