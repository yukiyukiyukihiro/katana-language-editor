"""出力と参照ビューの検証。"""

from pathlib import Path

from .. import msrv_files as F, msrv_git_collect as C


def raw_stdout_modified_even_rehashed_rejected(self):
    self.fixture().collect()
    path = self.command().parent / "stdout"
    path.write_bytes(b"modified raw")
    self.rewrite(self.command(), lambda r: r.update(stdout=F.descriptor(path)))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def raw_stderr_modified_rejected(self):
    self.fixture().collect()
    (self.command().parent / "stderr").write_bytes(b"modified raw stderr")
    with self.assertRaises(ValueError):
        self.verify()


def raw_stderr_missing_rejected(self):
    self.fixture().collect()
    (self.command().parent / "stderr").rename(self.path / "missing")
    with self.assertRaises(OSError):
        self.verify()


def added_artifact_even_resealed_rejected(self):
    self.fixture().collect()
    (self.command().parent / "extra").touch()
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def added_empty_directory_rejected(self):
    self.fixture().collect()
    (self.command().parent / "extra").mkdir()
    with self.assertRaises(ValueError):
        self.verify()


def view_config_changed_even_rehashed_rejected(self):
    f = self.fixture()
    f.collect()
    row = F.load(self.command())
    path = Path(row["cwd"]) / "config"
    path.write_bytes(C.VIEW_CONFIG + b"[include]\npath=/not-read\n")
    self.rewrite(self.receipt(), lambda r: r["views"][f.package["id"]]["files"].update(config=F.descriptor(path)))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def view_head_changed_rejected(self):
    self.fixture().collect()
    (Path(F.load(self.command())["cwd"]) / "HEAD").write_bytes(b"0" * 40 + b"\n")
    with self.assertRaises(ValueError):
        self.verify()


def view_extra_file_resealed_rejected(self):
    self.fixture().collect()
    (Path(F.load(self.command())["cwd"]) / "refs/replace").touch()
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def view_symlink_rejected(self):
    self.fixture().collect()
    path = Path(F.load(self.command())["cwd"]) / "config"
    saved = self.path / "saved-config"
    path.rename(saved)
    path.symlink_to(saved)
    with self.assertRaises(ValueError):
        self.verify()


def command_original_gitdir_not_admitted_resealed(self):
    f = self.fixture()
    f.collect()
    self.rewrite(self.command(), lambda r: r.update(cwd=str(f.gitdir)))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def command_object_store_binding_resealed_rejected(self):
    self.fixture().collect()
    self.rewrite(self.command(), lambda r: r.update(object_directory=str(self.path)))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def command_deadline_mismatch_resealed_rejected(self):
    self.fixture().collect()
    self.rewrite(self.command(), lambda r: r.update(deadline_ns=r["deadline_ns"] + 1))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()
