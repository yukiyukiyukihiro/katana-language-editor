"""管理領域とファイル同一性。"""

import json

from .. import msrv_files as F, msrv_git_collect as C


def admin_unknown_attribute_rejected(self):
    self.fixture()
    self.collect()
    path = self.frame / "git-source-admin.json"
    proof = F.load(path)
    proof["packages"][self.package["id"]]["skip"] = True
    path.write_text(json.dumps(proof))
    with self.assertRaises(ValueError):
        self.verify()


def admin_bool_size_not_integer_zero(self):
    self.fixture()
    (self.checkout / ".cargo-ok").touch()
    self.collect()
    path = self.frame / "git-source-admin.json"
    proof = F.load(path)
    proof["packages"][self.package["id"]]["admin"]["marker"]["size"] = False
    path.write_text(json.dumps(proof))
    with self.assertRaises(ValueError):
        self.verify()


def unknown_untracked_file_rejected(self):
    self.fixture()
    (self.root / ".cargo-other").touch()
    with self.assertRaises(C.Pending):
        self.collect()


def blob_live_bytes_change_rejected(self):
    self.fixture()
    self.collect()
    self.manifest.write_bytes(b"changed")
    with self.assertRaises(ValueError):
        self.verify()


def mode_live_execute_bit_change_rejected(self):
    self.fixture()
    self.collect()
    self.manifest.chmod(0o755)
    with self.assertRaises(ValueError):
        self.verify()


def mode_live_nonexecute_bit_source_seal(self):
    self.fixture()
    self.manifest.chmod(0o600)
    self.collect()
    self.manifest.chmod(0o644)
    with self.assertRaises(ValueError):
        self.verify()


def mode_tracked_executable_success(self):
    self.fixture(executable=True)
    self.collect()
    self.assertIn(str(self.manifest), self.verify())


def descriptor_outside_current_frame_rejected(self):
    self.fixture()
    self.collect()
    def escape(record):
        descriptor = record["objects"][self.revision]
        path = self.path / "outside-object"
        path.write_bytes(F.receipt(descriptor))
        descriptor.update(F.descriptor(path))
    self.change_proof(escape)
    with self.assertRaisesRegex(ValueError, "outside current frame"):
        self.verify()


def descriptor_other_frame_rejected(self):
    self.fixture()
    self.collect()
    def escape(record):
        descriptor = record["objects"][self.revision]
        path = self.path / "other-frame/git-object-proof/objects" / self.revision
        path.parent.mkdir(parents=True)
        path.write_bytes(F.receipt(descriptor))
        descriptor.update(F.descriptor(path))
    self.change_proof(escape)
    with self.assertRaises(ValueError):
        self.verify()


def descriptor_symlink_rejected(self):
    self.fixture()
    self.collect()
    def escape(record):
        descriptor = record["objects"][self.revision]
        alias = self.frame / "git-object-proof/alias"
        alias.symlink_to(descriptor["path"])
        descriptor["path"] = str(alias)
    self.change_proof(escape)
    with self.assertRaises(ValueError):
        self.verify()
