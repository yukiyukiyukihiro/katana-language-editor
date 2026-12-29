"""補助ビルドの出所・実行記録と照合する。"""

from copy import deepcopy
from pathlib import Path

from ..test_msrv_verifier import E, P
from .msrv_repair_inputs import add_ancillary, add_git_ancillary, add_test


def non_sdk_registry_buildscript_positive(self):
    add_ancillary(self.f)
    result = self.accepted()
    self.assertEqual(len(result["ancillary_units"]), 2)
    self.assertEqual(len(result["build_outputs"]), 1)
    self.assertEqual(len(self.f.capture["sources"]), 1)


def non_sdk_local_buildscript_positive(self):
    add_ancillary(self.f, local=True)
    result = self.accepted()
    self.assertEqual(len(result["ancillary_units"]), 2)


def non_sdk_git_buildscript_positive(self):
    add_git_ancillary(self.f)
    self.assertEqual(len(self.accepted()["ancillary_units"]), 2)


def non_sdk_git_missing_source_before_negative(self):
    units = add_git_ancillary(self.f)
    del self.f.capture["files_before"][units[0]["target"]["src_path"]]
    self.pending()


def non_sdk_git_incomplete_full_inventory_negative(self):
    units = add_git_ancillary(self.f)
    descriptor = self.f.capture["ancillary_sources"][units[0]["package_id"]]
    del descriptor["files"]["build.rs"]
    self.pending()


def non_sdk_git_extra_source_negative(self):
    units = add_git_ancillary(self.f)
    root = Path(units[0]["manifest_path"]).parent
    (root / "extra.rs").write_bytes(b"unexpected")
    self.pending()


def non_sdk_git_source_symlink_negative(self):
    units = add_git_ancillary(self.f)
    root = Path(units[0]["manifest_path"]).parent
    (root / "alias.rs").symlink_to(root / "src/lib.rs")
    self.pending()


def non_sdk_git_changed_source_even_resealed_negative(self):
    units = add_git_ancillary(self.f)
    file = Path(units[0]["target"]["src_path"])
    file.write_bytes(b"changed Git source")
    for phase in ("files_before", "files_after"):
        self.f.capture[phase][str(file)] = E.sha(file)
    self.pending()


def non_sdk_git_wrong_source_seal_negative(self):
    units = add_git_ancillary(self.f)
    self.f.capture["ancillary_sources"][units[0]["package_id"]]["source_seal_sha256"] = "d" * 64
    self.pending()


def ancillary_same_name_different_source_negative(self):
    add_ancillary(self.f)
    self.f.artifacts[-1]["package_id"] = "git+https://example.invalid/extra-lib#extra-lib@2.0.0"
    self.pending()


def non_sdk_wrong_source_negative(self):
    add_ancillary(self.f)
    self.f.artifacts[-1]["package_id"] = E.REGISTRY + "#extra-lib@3.0.0"
    self.pending()


def non_sdk_wrong_context_negative(self):
    add_ancillary(self.f)
    self.f.invocations[-1][1].extend(["--target", P.NATIVE])
    self.pending()


def non_sdk_copy_wrong_hash_negative(self):
    add_ancillary(self.f)
    binary = Path(self.f.executions[-1][1][0])
    binary.write_bytes(b"wrong copy bytes")
    self.f.capture["files_after"][str(binary)] = E.sha(binary)
    self.pending()


def non_sdk_wrong_outdir_negative(self):
    add_ancillary(self.f)
    self.f.messages[-1]["out_dir"] = str(self.f.child)
    self.pending()


def non_sdk_wrong_execution_env_negative(self):
    add_ancillary(self.f)
    self.f.executions[-1][0]["CARGO_PKG_NAME"] = "sample-lib"
    self.pending()


def non_sdk_missing_source_before_negative(self):
    units = add_ancillary(self.f)
    del self.f.capture["files_before"][units[0]["target"]["src_path"]]
    self.pending()


def non_sdk_mutated_source_even_resealed_after_negative(self):
    units = add_ancillary(self.f)
    file = Path(units[0]["target"]["src_path"])
    file.write_bytes(b"mutated")
    self.f.capture["files_after"][str(file)] = E.sha(file)
    self.pending()


def non_sdk_wrong_features_negative(self):
    add_ancillary(self.f)
    self.f.artifacts[-1]["features"] = []
    self.pending()


def non_sdk_fresh_negative(self):
    add_ancillary(self.f)
    self.f.artifacts[-1]["fresh"] = True
    self.pending()


def non_sdk_missing_run_negative(self):
    add_ancillary(self.f)
    self.f.executions.clear()
    self.pending()


def non_sdk_missing_output_message_negative(self):
    add_ancillary(self.f)
    self.f.messages.clear()
    self.pending()


def non_sdk_duplicate_artifact_negative(self):
    add_ancillary(self.f)
    self.f.artifacts.append(deepcopy(self.f.artifacts[-1]))
    self.pending()


def non_sdk_missing_catalog_negative(self):
    add_ancillary(self.f)
    self.f.plan["ancillary_catalog"] = []
    self.pending()


def unmatched_rustc_negative(self):
    args = deepcopy(self.f.invocations[0])
    args[1][3] = self.f.plan["consumer"]["target"]["src_path"]
    self.f.invocations.append(args)
    self.pending()


def unmatched_build_message_negative(self):
    self.f.messages.append({"reason": "build-script-executed", "package_id": "unknown", "out_dir": str(self.f.child),
                            "linked_libs": [], "linked_paths": [], "cfgs": [], "env": []})
    self.pending()


def unobserved_catalog_adds_no_compile_obligation(self):
    add_test(self.f)
    self.f.artifacts.pop()
    self.f.invocations.pop()
    self.assertEqual(self.accepted()["ancillary_units"], [])
