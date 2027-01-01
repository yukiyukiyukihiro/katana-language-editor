"""経路境界と副作用の検査。"""

import json
import os
from pathlib import Path
import sys

from .. import msrv_files as F, msrv_git as G, msrv_git_alias as A, msrv_git_collect as C
from .. import msrv_capture_context as Context, msrv_capture_io as IO


def forward_tree(self, prefix):
    f = self.fixture(extra={"winit/forward": ("alias", (prefix + "/../Cargo.toml").encode())})
    if prefix == "src":
        f.collect()
        self.assertEqual(f.snapshot()["aliases"]["winit/forward"]["target"]["relative"], "winit/Cargo.toml")
    else:
        with self.assertRaises(C.Pending) as raised:
            f.collect()
        self.assertIn("missing" if prefix == "missing" else ("chain" if prefix == "README.md" else "intermediate"), str(raised.exception))


def strict_path(self, f, location):
    alias = f.path / ("strict-" + location)
    alias.symlink_to(f.root if location in ("checkout", "store", "registry") else f.root / "Cargo.toml")
    directory = location in ("checkout", "store", "registry")
    for reader, reason in ((F.safe, "^symlink evidence path$"),
                           (IO.safe_path, "^noncanonical absolute path$")):
        with self.assertRaisesRegex(ValueError, reason):
            reader(alias, directory=directory)
    if location == "registry":
        with self.assertRaisesRegex(ValueError, "^noncanonical absolute path$"):
            Context.registry_inventory(alias, f.root / "Cargo.toml", "0" * 64)


def symlink_boundary(self, location):
    g = self.fixture()
    if location == "checkout":
        original = g.checkout
        original.rename(g.path / "real-checkout")
        original.symlink_to(g.path / "real-checkout", target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "symlink"):
            g.collect()
        return
    g.collect()
    path = {"admin": g.frame / "git-source-admin.json", "store": g.gitdir / "objects",
            "artifact": Path(g.record()["objects"][g.revision]["path"])}[location]
    moved = g.path / "boundary-original"
    path.rename(moved)
    path.symlink_to(moved, target_is_directory=location == "store")
    self.assert_rejected(g, "symlink")


def pure_revalidation(self):
    f = self.fixture()
    collected = f.collect()
    state = {"active": False, "events": []}

    def audit(event, arguments):
        if not state["active"]:
            return
        bad = event.startswith(("subprocess.", "socket.")) or event in (
            "os.mkdir", "os.rename", "os.remove", "os.chmod", "os.symlink", "os.rmdir")
        if event == "open":
            _, mode, flags = arguments
            bad = (isinstance(mode, str) and any(c in mode for c in "wax+")) or bool(
                flags & (os.O_WRONLY | os.O_RDWR | os.O_CREAT | os.O_TRUNC | os.O_APPEND))
        if bad:
            state["events"].append(event)
            raise AssertionError("pure verifier side effect: " + event)

    sys.addaudithook(audit)
    state["active"] = True
    try:
        self.assertEqual(collected, f.verify())
    finally:
        state["active"] = False
    self.assertEqual(state["events"], [])
    record = f.record()
    scope = A.derive_scope(record, f.root, lambda oid, kind: G.object_bytes(oid, record["objects"], kind))
    self.assertEqual(A.observe_scope(record, f.root, scope).regular_files, {p: v["sha256"] for p, v in f.snapshot()["files"].items()})
    f.retire("winit/README.md")
    (f.root / "README.md").symlink_to("../LICENSE")
    with self.assertRaisesRegex(ValueError, "alias live identity/raw Git blob"):
        A.observe_scope(record, f.root, scope)
    g = self.fixture()
    g.collect()
    (g.checkout / "LICENSE").write_bytes(b"changed target")
    self.assert_rejected(g, "blob/source")
