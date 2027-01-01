"""Finite synthetic units and real temporary files; never compiler execution proof."""

import json
from pathlib import Path

from .. import evidence as E


def nonfinal_build_finished_rejected(self):
    raw = Path(self.f.capture["stdout"]["path"]).read_bytes()
    self.f.save_check(stdout=raw + json.dumps(self.f.artifacts[0]).encode() + b"\n")
    self.rejected()


def truncated_jsonl_rejected(self):
    raw = Path(self.f.capture["stdout"]["path"]).read_bytes()
    self.f.save_check(stdout=raw.rstrip(b"\n"))
    self.rejected()


def raw_hash_mutation_rejected(self):
    Path(self.f.raw["stdout"]["path"]).write_bytes(b"changed")
    self.rejected("failed")


def capture_hash_mutation_rejected(self):
    Path(self.f.capture["stdout"]["path"]).write_bytes(b"changed")
    self.rejected()


def output_replacement_rejected(self):
    Path(self.f.artifacts[0]["filenames"][0]).write_bytes(b"changed")
    self.rejected()


def same_basename_elsewhere_not_output_join(self):
    original = Path(self.f.artifacts[0]["filenames"][0])
    other = self.f.child / "other"
    other.mkdir()
    copied = other / original.name
    copied.write_bytes(original.read_bytes())
    self.f.capture["files_after"][str(copied)] = E.sha(copied)
    self.f.artifacts[0]["filenames"] = [str(copied)]
    self.f.save_check()
    self.rejected()


def source_mutation_even_resealed_after_is_rejected(self):
    file = Path(self.f.plan["units"][0]["target"]["src_path"])
    file.write_bytes(b"changed source")
    self.f.capture["files_after"][str(file)] = E.sha(file)
    self.rejected()


def archive_checksum_replacement_rejected(self):
    archive = self.f.capture["sources"][self.f.pid]["archive"]
    Path(archive["path"]).write_bytes(b"replaced")
    self.rejected()


def symlink_output_rejected(self):
    file = Path(self.f.artifacts[0]["filenames"][0])
    backup = file.with_suffix(".backup")
    file.rename(backup)
    file.symlink_to(backup)
    self.rejected()


def alternate_compiler_rejected(self):
    self.f.invocations[0][1][0] = str(self.root / "wrapper")
    self.f.save_check()
    self.rejected()


def other_compiler_version_rejected(self):
    record = self.f.capture["toolchain"]["rustc"]
    record["version_verbose"] = record["version_verbose"].replace("1.95.0", "1.99.0")
    self.rejected()


def nonempty_child_not_rescued(self):
    self.f.capture["child"]["created_empty"] = False
    self.rejected()


def arbitrary_check_flag_rejected(self):
    self.f.capture["argv"].append("--ignore-rust-version")
    self.rejected()
