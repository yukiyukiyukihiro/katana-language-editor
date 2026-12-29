"""実行時間と収集権限。"""

import hashlib
from pathlib import Path
import time

from .. import msrv_files as F, msrv_git as G, msrv_git_collect as C
from .git_v2_setup import git_fixture_identity


def expired_deadline_never_spawns(self):
    self.fixture()
    with self.assertRaises(C.Pending) as raised:
        self.collect(time.monotonic_ns() - 1)
    self.assertEqual(raised.exception.kind, "deadline")
    self.assertFalse((self.frame / "git-object-proof").exists())


def stdout_bounded_before_object_admission(self):
    self.fixture(commit_extra=b"x" * (C.OBJECT_CAP + 1))
    with self.assertRaises(C.Pending) as raised:
        self.collect()
    self.assertEqual(raised.exception.kind, "byte_cap")
    row = F.load(self.frame / "git-object-proof/commands/1/command.json")
    self.assertEqual(Path(row["stdout"]["path"]).stat().st_size, C.OBJECT_CAP)
    self.assertFalse(row["completed"])
    self.assertEqual(row["exception"]["kind"], "byte_cap")


def fixture_injection_wrong_binary_pin_rejected(self):
    self.fixture()
    with self.assertRaises(C.Pending) as raised:
        C.collect_fixture(self.frame, self.metadata, self.lock, time.monotonic_ns() + 1_000_000_000,
                          fixture_scope=self.path, binary=git_fixture_identity()[0], expected_hash="0" * 64)
    self.assertEqual(raised.exception.kind, "binary_pin")


def fixture_injection_missing_binary_typed_pending(self):
    self.fixture()
    with self.assertRaises(C.Pending) as raised:
        C.collect_fixture(self.frame, self.metadata, self.lock, time.monotonic_ns() + 1_000_000_000,
                          fixture_scope=self.path, binary=self.path / "absent-git", expected_hash=git_fixture_identity()[1])
    self.assertEqual(raised.exception.kind, "binary_unavailable")


def object_type_and_size_authentication(self):
    for raw in (b"tree 0\0", b"commit 1\0", b"commit 00\0", b"commit 0"):
        oid = hashlib.sha1(raw).hexdigest()
        path = self.path / oid
        path.write_bytes(raw)
        with self.assertRaises(ValueError):
            G.object_bytes(oid, {oid: F.descriptor(path)}, "commit")


def fixture_injection_scope_not_production(self):
    self.fixture()
    with self.assertRaises(ValueError):
        C.collect_fixture(self.frame, self.metadata, self.lock, time.monotonic_ns() + 1_000_000_000,
                          fixture_scope=self.checkout, binary=git_fixture_identity()[0], expected_hash=git_fixture_identity()[1])
    self.assertIn(str(self.manifest), C.collect_fixture(
        self.frame, self.metadata, self.lock, time.monotonic_ns() + 15_000_000_000,
        fixture_scope=self.path, binary=git_fixture_identity()[0], expected_hash=git_fixture_identity()[1]))


def external_object_alternates_pending_without_spawn(self):
    self.fixture()
    path = self.gitdir / "objects/info/alternates"
    path.parent.mkdir()
    path.write_text("/not-opened-or-created\n")
    with self.assertRaises(C.Pending) as raised:
        self.collect()
    self.assertEqual(raised.exception.kind, "external_object_store")
    self.assertEqual(list((self.frame / "git-object-proof/commands").iterdir()), [])


def exclusive_frame_reuse_rejected(self):
    self.fixture()
    self.collect()
    with self.assertRaises(FileExistsError):
        self.collect()


def unsafe_or_deep_package_path_rejected(self):
    for path in ("../x", "/x", "x//y", "./x", "x/", "/".join(["x"] * 129)):
        with self.assertRaises(ValueError):
            G.package_parts(path)


def tree_modes_and_duplicate_names_rejected(self):
    for raw in (b"120000 link\0" + b"x" * 20, b"160000 module\0" + b"x" * 20,
                (b"100644 same\0" + b"x" * 20) * 2,
                b"100644 ../escape\0" + b"x" * 20, b"40000 .git\0" + b"x" * 20):
        with self.assertRaises(ValueError):
            G.parse_rows(raw)


def environment_allowlist_disables_fetch_and_config(self):
    self.assertEqual(C.ENV["GIT_NO_LAZY_FETCH"], "1")
    self.assertEqual(C.ENV["GIT_NO_REPLACE_OBJECTS"], "1")
    self.assertEqual(C.ENV["GIT_OPTIONAL_LOCKS"], "0")
    self.assertEqual(C.ENV["GIT_CONFIG_GLOBAL"], "/dev/null")
    self.assertEqual(C.ENV["GIT_CONFIG_SYSTEM"], "/dev/null")
    self.assertEqual(C.ENV["GIT_CONFIG_KEY_0"], "protocol.allow")
    self.assertEqual(C.ENV["GIT_CONFIG_VALUE_0"], "never")
    self.assertNotIn("GIT_CONFIG_PARAMETERS", C.ENV)


def cat_file_rejects_command_or_oid_injection(self):
    self.fixture()
    for kind, oid in (("blob", self.revision), ("commit", "--help"), ("tree", self.revision.upper())):
        with self.assertRaises(ValueError):
            C.capture(git_fixture_identity()[0], self.gitdir, kind, oid, self.path / "not-created", time.monotonic_ns() + 1_000_000_000)
    self.assertFalse((self.path / "not-created").exists())
