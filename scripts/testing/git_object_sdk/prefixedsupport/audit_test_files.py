"""監査結果の保存先と入力の固定。"""

import os

from .. import audit as A
from .. import contract as C


def f7_contract_cannot_be_selected_from_cli(self):
    self.assertNotIn("--contract", A.main.__code__.co_consts)
    self.assertEqual(C.ACTIVE, self.data["id"])


def f8_report_input_collision_preserves_input(self):
    before = (self.frame / "metadata.json").read_bytes()
    with self.assertRaises(ValueError):
        A.run(self.frame, report="metadata.json", root=self.root)
    self.assertEqual((self.frame / "metadata.json").read_bytes(), before)


def f8_existing_report_not_overwritten(self):
    path = self.frame / "audit.json"
    path.write_text("existing output")
    with self.assertRaises(ValueError):
        A.run(self.frame, root=self.root)
    self.assertEqual(path.read_text(), "existing output")


def f8_symlink_report_preserves_target(self):
    path = self.frame / "baseline.json"
    before = path.read_bytes()
    (self.frame / "audit.json").symlink_to(path)
    with self.assertRaises(ValueError):
        A.run(self.frame, root=self.root)
    self.assertEqual(path.read_bytes(), before)


def f8_hardlink_report_preserves_target(self):
    path = self.frame / "metadata.json"
    before = path.read_bytes()
    os.link(path, self.frame / "audit.json")
    with self.assertRaises(ValueError):
        A.run(self.frame, root=self.root)
    self.assertEqual(path.read_bytes(), before)


def f8_absolute_or_parent_report_rejected(self, case):
    report = {
        "absolute": str(self.root / "Cargo.toml"),
        "parent": "../contract.json",
        "nested": "controller/audit.json",
    }[case]
    with self.assertRaises(ValueError):
        A.run(self.frame, report=report, root=self.root)


def f8_frame_symlink_rejected(self):
    link = self.work / "frame-link"
    link.symlink_to(self.frame, target_is_directory=True)
    with self.assertRaises(ValueError):
        A.run(link, root=self.root)


def f8_input_changed_before_finalize_is_not_pass(self):
    state = A.snapshot([self.frame / "metadata.json"])
    with (self.frame / "metadata.json").open("a") as stream:
        stream.write("\n")
    with self.assertRaisesRegex(ValueError, "changed during audit"):
        A.unchanged(state)


def baseline_old_kuc_not_used_for_new_kuc(self):
    next(item for item in self.before if item["name"] == "katana-ui-core")["version"] = "0.4.2"
    self.seal()
    self.reject("wrong post-parent")


def protected_kuc_checksum_change_rejected(self):
    next(item for item in self.after if item["name"] == "katana-ui-core")["checksum"] = "b" * 64
    self.seal()
    self.reject("protected/non-migration")


def source17_changed_even_if_resealed_is_rejected(self):
    with (self.root / "Cargo.toml").open("a") as stream:
        stream.write("\n")
    self.seal()
    self.reject("source17 differs")


def unsealed_baseline_rejected(self):
    self.change_json("baseline.json", lambda v: v.update(lock_sha256=None))
    self.reject("baseline receipt")
