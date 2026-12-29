"""オブジェクトとロックの検証。"""

from pathlib import Path

from .. import msrv_files as F, msrv_git as G, msrv_git_collect as C


def object_raw_hash_tamper_rejected(self):
    self.fixture()
    self.collect()
    path = Path(self.proof()["packages"][self.package["id"]]["objects"][self.revision]["path"])
    path.write_bytes(b"wrong")
    with self.assertRaises(ValueError):
        self.verify()


def object_oid_tamper_even_rehashed_descriptor(self):
    self.fixture()
    self.collect()
    def tamper(record):
        path = Path(record["objects"][self.revision]["path"])
        path.write_bytes(b"commit 0\0")
        record["objects"][self.revision] = F.descriptor(path)
    self.change_proof(tamper)
    with self.assertRaisesRegex(ValueError, "SHA mismatch"):
        self.verify()


def object_missing_rejected(self):
    self.fixture()
    self.collect()
    self.change_proof(lambda record: record["objects"].pop(self.revision))
    with self.assertRaises(KeyError):
        self.verify()


def ancestor_tree_missing_rejected(self):
    self.fixture(subpackage=True)
    self.collect()
    def remove(record):
        first = G.object_bytes(self.revision, record["objects"], "commit").split(b"\n", 1)[0]
        record["objects"].pop(first[5:].decode())
    self.change_proof(remove)
    with self.assertRaises(KeyError):
        self.verify()


def schema_original_record_preserved(self):
    self.fixture(subpackage=True)
    self.collect()
    proof = self.proof()
    self.assertEqual(proof["schema"], "kle-sdk-git-objects-v1")
    self.assertEqual(set(proof["packages"][self.package["id"]]), {"revision", "package_path", "objects"})
    self.change_proof(lambda record: record.update(entries=[]))
    with self.assertRaises(ValueError):
        self.verify()


def lock_exact_identity_required(self):
    self.fixture()
    self.collect()
    self.lock = {}
    with self.assertRaises(ValueError):
        self.verify()


def ancestor_caller_path_not_trusted(self):
    self.fixture(subpackage=True)
    self.collect()
    self.change_proof(lambda record: record.update(package_path="."))
    with self.assertRaises(ValueError):
        self.verify()


def unrelated_package_not_required(self):
    self.fixture(subpackage=True)
    (self.checkout / "unrelated-file").write_bytes(b"not authenticated, not metadata package")
    self.collect()
    self.assertNotIn(str(self.checkout / "unrelated-file"), self.verify())


def receipt_self_success_not_verifier_input(self):
    self.fixture()
    self.collect()
    self.manifest.write_bytes(b"tamper")
    with self.assertRaises(ValueError):
        self.verify()
    self.assertEqual(self.receipt()["status"], "collected")


def missing_local_object_typed_pending_raw_preserved(self):
    self.fixture()
    object_path = self.gitdir / "objects" / self.revision[:2] / self.revision[2:]
    object_path.rename(self.path / "missing-object")
    with self.assertRaises(C.Pending) as raised:
        self.collect()
    self.assertEqual(raised.exception.kind, "object_unavailable")
    self.assertEqual(self.receipt()["status"], "pending")
    row = F.load(self.frame / "git-object-proof/commands/1/command.json")
    self.assertNotEqual(row["exit_code"], 0)
    self.assertTrue(F.receipt(row["stderr"]))
    self.assertEqual(F.receipt(row["stdout"]), b"")
