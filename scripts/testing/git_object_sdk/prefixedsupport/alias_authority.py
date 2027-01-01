"""再封印と実体の独立性の検査。"""

from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
from unittest.mock import patch

from .. import msrv_files as F, msrv_git_alias as A, msrv_git_collect as C


def assert_submission_sealed(self, f):
    snapshot = f.snapshot()
    A.trees_schema(snapshot["trees"])
    for alias in snapshot["aliases"].values():
        self.assertEqual(A.alias_schema(alias), alias)
    receipt = F.load(f.frame / "git-collector-receipt.json")
    inventory = F.inventory(F.tree_files(f.frame / "git-object-proof"))
    F.merge(inventory, F.inventory([f.frame / "git-source-proof.json", f.frame / "git-source-admin.json"]))
    self.assertEqual(receipt["artifact_sha256"], inventory)
    self.assertEqual(receipt["artifact_seal"], F.canonical(inventory))
    self.assertEqual(receipt["objects"], len(f.record()["objects"]))
    self.assertEqual(receipt["canonical_bytes"], sum(len(F.receipt(v)) for v in f.record()["objects"].values()))
    commands = sorted((f.frame / "git-object-proof/commands").iterdir(), key=lambda p: int(p.name))
    self.assertEqual([p.name for p in commands], [str(i) for i in range(1, len(commands) + 1)])
    self.assertEqual(len(commands), len(f.record()["objects"]))
    self.assertEqual({F.load(p / "command.json")["input_oid"] for p in commands}, set(f.record()["objects"]))


def first_unknown_entry(self, relative):
    f = self.fixture()
    f.collect()
    directory = f.checkout / relative
    (directory / "unknown-entry").write_bytes(b"extra")
    real_scandir = os.scandir
    reached = []

    @contextmanager
    def bounded_scan(path):
        with real_scandir(path) as stream:
            if Path(path) != directory:
                yield stream
                return
            unknown = next(entry for entry in stream if entry.name == "unknown-entry")
            def entries():
                reached.append(unknown.name)
                yield unknown
                self.fail("actual enumeration advanced after unknown entry")
            yield entries()

    with patch.object(A.os, "scandir", side_effect=bounded_scan):
        with self.assertRaisesRegex(ValueError, "^pinned Git complete tree entries mismatch$"):
            f.verify()
    self.assertEqual(reached, ["unknown-entry"])
    self.assertEqual((C.OBJECT_CAP, C.STDERR_CAP, C.TOTAL_CAP, C.OBJECT_COUNT),
                     (4194304, 65536, 67108864, 4096))


def resealed_commit(self, live):
    f = self.fixture()
    f.collect()
    raw = b"../LICENSE"
    link = f.root / "README.md"
    if live:
        f.retire("winit/README.md")
        link.symlink_to(raw.decode())
    snapshot = f.snapshot()
    alias = snapshot["aliases"]["winit/README.md"]
    alias.update(raw_hex=raw.hex(), raw_sha256=hashlib.sha256(raw).hexdigest(),
                 blob_oid=A.blob_oid(raw), identity=A.identity(link.lstat()))
    alias["identity"]["size"] = len(raw)
    alias["target"] = {"relative": "LICENSE", "kind": "file", "mode": "100644",
                       "oid": f.rows["LICENSE"][1], "identity": A.identity((f.checkout / "LICENSE").stat())}
    snapshot["files"].pop(str(f.checkout / "README.md"))
    self.assertEqual(alias["target"]["oid"], A.blob_oid((f.checkout / "LICENSE").read_bytes()))
    self.assertEqual(alias["identity"]["size"], len(bytes.fromhex(alias["raw_hex"])))
    f.change_json("git-source-admin.json", lambda r: r.update(snapshot))
    assert_submission_sealed(self, f)
    reason = ("alias live identity/raw Git blob mismatch" if live else
              "Git alias admin/source changed or unknown schema attributes")
    with self.assertRaisesRegex(ValueError, "^" + reason + "$"):
        f.verify()


def resealed_tree(self, case):
    f = self.fixture()
    f.collect()
    def change(r):
        if case == "role":
            r["trees"]["shared"]["role"] = "ancestor"
        elif case == "oid":
            r["trees"]["shared"]["oid"] = f.rows["shared/nested"][1]
            r["aliases"]["winit/shared"]["target"]["oid"] = r["trees"]["shared"]["oid"]
        else:
            r["trees"].pop("shared/nested")
            r["files"].pop(str(f.checkout / "shared/nested/y"))
    f.change_json("git-source-admin.json", change)
    assert_submission_sealed(self, f)
    with self.assertRaisesRegex(ValueError, "^Git alias admin/source changed or unknown schema attributes$"):
        f.verify()


def required_tree_subset(self):
    f = self.fixture()
    f.collect()
    oid = f.rows["shared/nested"][1]
    area = f.frame / "git-object-proof"
    holding = f.path / "retired-proof-commands"
    (area / "commands").rename(holding)
    (area / "commands").mkdir()
    survivors = []
    for directory in sorted(holding.iterdir(), key=lambda p: int(p.name)):
        row = F.load(directory / "command.json")
        if row["input_oid"] == oid:
            continue
        survivors.append(row["input_oid"])
        destination = area / "commands" / str(len(survivors))
        directory.rename(destination)
        row["stdout"] = F.descriptor(destination / "stdout")
        row["stderr"] = F.descriptor(destination / "stderr")
        (destination / "command.json").write_text(json.dumps(row))
    (area / "objects" / oid).rename(f.path / "retired-required-tree")
    f.change_json("git-source-proof.json", lambda r: r["objects"].pop(oid))
    def subset(r):
        r["trees"].pop("shared/nested")
        r["files"].pop(str(f.checkout / "shared/nested/y"))
    f.change_json("git-source-admin.json", subset)
    path = f.frame / "git-collector-receipt.json"
    receipt = F.load(path)
    receipt.update(objects=len(survivors), canonical_bytes=sum(len(F.receipt(v)) for v in f.record()["objects"].values()))
    path.write_text(json.dumps(receipt))
    f.reseal()
    assert_submission_sealed(self, f)
    # 欠落treeのOIDをcommit由来lookupが要求する。schemaや旧receipt不整合ではない。
    with self.assertRaises(KeyError) as raised:
        f.verify()
    self.assertEqual(raised.exception.args, (oid,))
