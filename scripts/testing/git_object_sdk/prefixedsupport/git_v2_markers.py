"""作業ツリーのマーカー。"""

from .. import msrv_git_collect as C


def marker_root_empty_added_to_source_set(self):
    self.fixture()
    marker = self.checkout / ".cargo-ok"
    marker.write_bytes(b"")
    self.assertIn(str(marker), self.collect())
    self.assertIn(str(marker), self.verify())


def marker_subpackage_checkout_root_separate(self):
    self.fixture(subpackage=True)
    marker = self.checkout / ".cargo-ok"
    marker.write_bytes(b"")
    self.assertIn(str(marker), self.collect())
    self.assertIn(str(marker), self.verify())


def marker_nonempty_rejected(self):
    self.fixture()
    (self.checkout / ".cargo-ok").write_bytes(b"x")
    with self.assertRaises(C.Pending):
        self.collect()


def marker_executable_rejected(self):
    self.fixture()
    marker = self.checkout / ".cargo-ok"
    marker.touch()
    marker.chmod(0o755)
    with self.assertRaises(C.Pending):
        self.collect()


def marker_symlink_rejected(self):
    self.fixture()
    (self.checkout / ".cargo-ok").symlink_to(self.manifest)
    with self.assertRaises(C.Pending):
        self.collect()


def marker_directory_rejected(self):
    self.fixture()
    (self.checkout / ".cargo-ok").mkdir()
    with self.assertRaises(C.Pending):
        self.collect()


def marker_nested_untracked_not_exempt(self):
    self.fixture(subpackage=True)
    (self.root / ".cargo-ok").touch()
    with self.assertRaises(C.Pending):
        self.collect()


def marker_tracked_nonempty_ordinary_blob(self):
    self.fixture(tracked_marker=True)
    self.collect()
    self.assertIn(str(self.root / ".cargo-ok"), self.verify())
    (self.root / ".cargo-ok").write_bytes(b"")
    with self.assertRaises(ValueError):
        self.verify()


def marker_tracked_subpackage_and_root_admin_both(self):
    self.fixture(subpackage=True, tracked_marker=True)
    (self.checkout / ".cargo-ok").touch()
    inventory = self.collect()
    self.assertIn(str(self.checkout / ".cargo-ok"), inventory)
    self.assertIn(str(self.root / ".cargo-ok"), inventory)


def marker_removed_post_collection(self):
    self.fixture()
    marker = self.checkout / ".cargo-ok"
    marker.touch()
    self.collect()
    marker.rename(self.path / "removed-marker")
    with self.assertRaises(ValueError):
        self.verify()


def marker_added_after_absence_seal(self):
    self.fixture()
    self.collect()
    (self.checkout / ".cargo-ok").touch()
    with self.assertRaises(ValueError):
        self.verify()


def marker_mode_changed_even_without_execute(self):
    self.fixture()
    marker = self.checkout / ".cargo-ok"
    marker.touch()
    marker.chmod(0o600)
    self.collect()
    marker.chmod(0o644)
    with self.assertRaises(ValueError):
        self.verify()
