"""Finite synthetic units and real temporary files; never compiler execution proof."""

from pathlib import Path

from .. import evidence as E


def consumer_not_selected_is_failed(self):
    self.f.plan["consumer"]["workspace_members"] = []
    self.rejected("failed")


def consumer_normal_artifact_missing_is_pending(self):
    self.f.artifacts.pop()
    self.f.save_check()
    self.rejected()


def consumer_normal_invocation_missing_is_pending(self):
    self.f.invocations.pop()
    self.f.save_check()
    self.rejected()


def consumer_test_only_cannot_substitute(self):
    self.f.artifacts[-1]["profile"]["test"] = True
    self.f.invocations[-1][1].append("--test")
    self.f.save_check()
    self.rejected()


def consumer_wrong_source_is_pending(self):
    self.f.artifacts[-1]["target"]["src_path"] = str(self.root / "other-main.rs")
    self.f.save_check()
    self.rejected()


def consumer_wrong_features_is_pending(self):
    self.f.artifacts[-1]["features"] = []
    self.f.save_check()
    self.rejected()


def consumer_rustc_wrong_features_is_pending(self):
    argv = self.f.invocations[-1][1]
    argv[argv.index("--cfg") + 1] = 'feature="other"'
    self.f.save_check()
    self.rejected()


def consumer_local_source_preflight_required(self):
    self.f.capture["files_before"].pop(self.f.plan["consumer"]["target"]["src_path"])
    self.rejected()


def consumer_root_manifest_preflight_required(self):
    self.f.capture["files_before"].pop(self.f.plan["consumer"]["root_manifest_path"])
    self.rejected()


def consumer_manifest_preflight_required(self):
    self.f.capture["files_before"].pop(self.f.plan["consumer"]["manifest_path"])
    self.rejected()


def consumer_local_source_changed_is_pending(self):
    file = Path(self.f.plan["consumer"]["target"]["src_path"])
    file.write_bytes(b"changed local source")
    self.f.capture["files_after"][str(file)] = E.sha(file)
    self.rejected()


def consumer_source_seal_mismatch_is_failed(self):
    self.f.plan["consumer"]["source_seal_sha256"] = "f" * 64
    self.rejected("failed")


def consumer_registry_archive_not_permitted(self):
    self.f.plan["consumer"]["archive"] = {}
    self.rejected("failed")
