"""別名の到達範囲と対象ツリーの照合。"""

import hashlib
import json
import time

from .. import msrv_files as F, msrv_git_alias as A, msrv_git_collect as C


def file_alias(self):
    f = self.fixture()
    observed = f.collect()
    self.assertEqual(observed, f.verify())
    snapshot = f.snapshot()
    self.assertEqual(set(snapshot["aliases"]), {"winit/README.md", "winit/LICENSE"})
    self.assertEqual(set(snapshot["files"]), {str(f.checkout / p) for p, (kind, _) in f.entries.items()
                                             if kind == "file" and (p.startswith("winit/") or p in ("README.md", "LICENSE"))})
    for relative, alias in snapshot["aliases"].items():
        raw = f.entries[relative][1]
        self.assertEqual(alias["raw_hex"], raw.hex())
        self.assertEqual(alias["raw_sha256"], hashlib.sha256(raw).hexdigest())
        self.assertEqual(alias["blob_oid"], A.blob_oid(raw))
        target = alias["target"]
        self.assertEqual((target["mode"], target["oid"]),
                         (f.rows[target["relative"]][0].decode(), f.rows[target["relative"]][1]))
        self.assertEqual(target["identity"], A.identity((f.checkout / target["relative"]).stat()))
        self.assertNotIn(str(f.checkout / relative), observed)
    self.assertEqual(snapshot["trees"]["."]["role"], "ancestor")
    self.assertEqual(snapshot["trees"]["winit"]["role"], "complete")


def complete_subtree(self, root_package):
    extra = {"shared/one.rs": ("file", b"one"), "shared/nested/two.rs": ("file", b"two"),
             "winit/shared": ("alias", b"../shared")}
    if root_package:
        extra["Cargo.toml"] = ("file", f"[package]\nname='tiny'\nversion='1.0.0'\n".encode())
    f = self.fixture(extra=extra, package="." if root_package else "winit")
    observed = f.collect()
    self.assertEqual(observed, f.verify())
    self.assertEqual(f.snapshot()["trees"]["shared/nested"]["role"], "complete")
    for path in ("shared/one.rs", "shared/nested/two.rs"):
        self.assertIn(str(f.checkout / path), observed)
    if not root_package:
        self.assertNotIn(str(f.root / "shared/one.rs"), observed)
    if root_package:
        self.assertIn("examples", f.snapshot()["aliases"])
    return f


def sibling_code(self):
    f = self.fixture(extra={
        "winit-uikit/Cargo.toml": ("file", b"[package]\nname='uikit'\nversion='1.0.0'\n"),
        "winit-uikit/src/notification_center.rs": ("alias", b"../../winit-appkit/src/notification_center.rs"),
        "winit-appkit/src/notification_center.rs": ("file", b"pub fn notification() {}"),
        "winit-appkit/src/unrelated.rs": ("file", b"ignored")})
    uikit = {**f.package, "id": "git+https://example.invalid/tiny.git#uikit@1.0.0", "name": "uikit",
             "manifest_path": str(f.checkout / "winit-uikit/Cargo.toml")}
    f.metadata["packages"].append(uikit)
    f.lock[("uikit", "1.0.0", uikit["source"])] = {}
    observed = f.collect()
    self.assertEqual(observed, f.verify())
    self.assertIn(str(f.checkout / "winit-appkit/src/notification_center.rs"), observed)
    self.assertNotIn(str(f.checkout / "winit-appkit/src/unrelated.rs"), observed)
    snapshot = F.load(f.frame / "git-source-admin.json")["packages"][uikit["id"]]
    self.assertEqual(snapshot["trees"]["winit-appkit/src"]["role"], "ancestor")
    self.assertEqual(set(F.load(f.frame / "git-source-proof.json")["packages"]), {f.package["id"], uikit["id"]})
    self.assertEqual(set(snapshot["aliases"]), {"winit-uikit/src/notification_center.rs"})
    (f.checkout / "winit-appkit/src/unrelated.rs").write_bytes(b"not in SDK domain")
    self.assertEqual(observed, f.verify())


def unused_subtrees(self):
    f = self.fixture()
    unused = {f.rows[p][1] for p in ("unused", "unused/deep", "unused/deep/asset.bin", "examples")}
    for oid in unused:
        f.object_path(oid).rename(f.path / oid)
    (f.checkout / "unused/deep/extra").write_bytes(b"unrelated")
    observed = f.collect()
    self.assertEqual(observed, f.verify())
    self.assertTrue(unused.isdisjoint(f.record()["objects"]))
    commands = [F.load(p) for p in (f.frame / "git-object-proof/commands").glob("*/command.json")]
    self.assertTrue(unused.isdisjoint({r["input_oid"] for r in commands}))
    self.assertNotIn("examples", f.snapshot()["aliases"])


def missing_ancestor(self):
    f = self.fixture(extra={"winit/shared": ("alias", b"../shared"), "shared/nested/x": ("file", b"x")})
    oid = f.rows["shared"][1]
    f.object_path(oid).rename(f.path / "missing-tree")
    with self.assertRaisesRegex(C.Pending, "raw command receipt retained") as raised:
        f.collect()
    self.assertEqual(raised.exception.kind, "object_unavailable")
    receipt = F.load(f.frame / "git-collector-receipt.json")
    self.assertEqual(receipt["status"], "pending")
    last = F.load(f.frame / "git-object-proof/commands" / str(receipt["objects"]) / "command.json")
    self.assertEqual(last["input_oid"], oid)
    self.assertNotEqual(last["exit_code"], 0)
    self.assertTrue(F.receipt(last["stderr"]))
    g = self.fixture(extra={"winit/shared": ("alias", b"../shared"), "shared/nested/x": ("file", b"x")})
    g.collect()
    g.change_json("git-source-proof.json", lambda r: r["objects"].pop(g.rows["shared"][1]))
    self.assert_rejected(g, g.rows["shared"][1])


def command_caps(self, remove_blobs):
    f = self.fixture()
    if remove_blobs:
        for oid, raw in f.raw_objects.items():
            if raw.startswith(b"blob "):
                f.object_path(oid).rename(f.path / oid)
    observed = f.collect()
    self.assertEqual(observed, f.verify())
    receipt = F.load(f.frame / "git-collector-receipt.json")
    rows = [F.load(p) for p in (f.frame / "git-object-proof/commands").glob("*/command.json")]
    self.assertEqual(receipt["objects"], len(rows))
    self.assertEqual(receipt["canonical_bytes"], sum(len(F.receipt(d)) for d in f.record()["objects"].values()))
    self.assertTrue(all(r["kind"] in ("commit", "tree") for r in rows))
    self.assertTrue(all(r["finished_ns"] <= r["deadline_ns"] == receipt["deadline_ns"] for r in rows))
    self.assertEqual((C.OBJECT_CAP, C.STDERR_CAP, C.TOTAL_CAP, C.OBJECT_COUNT),
                     (4194304, 65536, 67108864, 4096))
    with self.assertRaisesRegex(ValueError, "fixed cat-file input"):
        C.capture(C.GIT, f.gitdir, "blob", f.revision, f.path / "not-created",
                  time.monotonic_ns() + 1_000_000_000)
    self.assertFalse((f.path / "not-created").exists())


def deduplicated_objects(self):
    f = self.fixture(extra={"winit/shared": ("alias", b"../shared"),
                            "winit/again": ("alias", b"../shared"), "shared/x": ("file", b"x")})
    f.collect()
    rows = [F.load(p) for p in (f.frame / "git-object-proof/commands").glob("*/command.json")]
    pairs = [(r["cwd"], r["input_oid"]) for r in rows]
    self.assertEqual(len(pairs), len(set(pairs)))
    self.assertEqual(sum(r["input_oid"] == f.rows["shared"][1] for r in rows), 1)
    oid = f.rows["unused"][1]
    d = F.write(f.frame / "git-object-proof/objects" / oid, f.raw_objects[oid])
    f.change_json("git-source-proof.json", lambda r: r["objects"].update({oid: d}))
    self.assert_rejected(f, "exact alias scope/object domain")
