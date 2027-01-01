"""ストアとパッケージの範囲。"""

from pathlib import Path

from .. import msrv_files as F, msrv_git_collect as C


def admin_missing_rejected(self):
    f = self.fixture()
    f.collect()
    (f.frame / "git-source-admin.json").rename(self.path / "missing")
    with self.assertRaises(OSError):
        self.verify()


def object_extra_file_resealed_rejected(self):
    f = self.fixture()
    f.collect()
    (f.frame / "git-object-proof/objects/extra").write_bytes(b"extra")
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def promisor_store_pending_without_git(self):
    f = self.fixture()
    pack = f.gitdir / "objects/pack"
    pack.mkdir()
    (pack / "pack-fixture.promisor").touch()
    with self.assertRaises(C.Pending) as raised:
        f.collect()
    self.assertEqual(raised.exception.kind, "external_object_store")
    self.assertEqual(list((f.frame / "git-object-proof/commands").iterdir()), [])


def binary_identity_tamper_rejected(self):
    self.fixture().collect()
    def change(r):
        r["binary"]["identity"]["inode"] += 1
    self.rewrite(self.receipt(), change)
    with self.assertRaises(ValueError):
        self.verify()


def unreachable_canonical_object_resealed_rejected(self):
    import hashlib
    f = self.fixture()
    f.collect()
    raw = b"tree 0\0"
    oid = hashlib.sha1(raw).hexdigest()
    item = F.write(f.frame / "git-object-proof/objects" / oid, raw)
    self.rewrite(f.frame / "git-source-proof.json",
                 lambda r: r["packages"][f.package["id"]]["objects"].update({oid: item}))
    self.reseal()
    with self.assertRaisesRegex(ValueError, "reachable object domain"):
        self.verify()


def empty_git_domain_is_pure_and_complete(self):
    f = self.fixture()
    f.metadata = {"packages": []}
    f.lock = {}
    initial = f.collect()
    self.assertEqual(initial, self.verify())
    self.assertEqual(len(initial), 3)
    self.assertEqual(F.load(self.receipt())["objects"], 0)


def empty_git_domain_unknown_proof_schema_rejected(self):
    f = self.fixture()
    f.metadata = {"packages": []}
    f.lock = {}
    f.collect()
    self.rewrite(f.frame / "git-source-proof.json", lambda r: r.update(extra=True))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def multiple_package_view_domain_survives_json_sorting(self):
    from ..test_git_v2 import GitV2
    f = self.fixture()
    other = GitV2()
    other.path = self.path / "secondary"
    other.fixture(subpackage=True)
    base = "git+https://example.invalid/aaa.git"
    other.package["source"] = base + "#" + other.revision
    other.package["id"] = base + "#tiny@1.0.0"
    f.metadata["packages"].append(other.package)
    f.lock[("tiny", "1.0.0", other.package["source"])] = {}
    self.assertEqual(f.collect(), self.verify())
    self.assertEqual(len(F.load(self.receipt())["views"]), 2)
    self.assertEqual(F.load(self.receipt())["objects"], 5)


def view_missing_file_rejected(self):
    self.fixture().collect()
    (Path(F.load(self.command())["cwd"]) / "config").rename(self.path / "missing")
    with self.assertRaises(OSError):
        self.verify()


def command_extra_directory_resealed_rejected(self):
    f = self.fixture()
    f.collect()
    (f.frame / "git-object-proof/commands/999").mkdir()
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()
