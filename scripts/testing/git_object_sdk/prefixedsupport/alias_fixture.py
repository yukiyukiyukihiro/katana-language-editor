"""隔離したGit作業領域と原本の構築。"""

import hashlib
import json
from pathlib import Path
import tempfile
import time
import zlib

from .. import msrv_files as F, msrv_git_collect as C, msrv_git_verify as V


class AliasFixture:
    def __init__(self, scratch, *, extra=None, package="winit", replace=None):
        self.path = Path(tempfile.mkdtemp(prefix="alias-", dir=scratch))
        files = {"winit/Cargo.toml": ("file", b"[package]\nname='tiny'\nversion='1.0.0'\n"),
                 "winit/src/lib.rs": ("file", b"pub fn tiny() {}\n"),
                 "winit/build.rs": ("file", b"fn main() {}\n"),
                 "winit/README.md": ("alias", b"../README.md"),
                 "winit/LICENSE": ("alias", b"../LICENSE"),
                 "README.md": ("file", b"readme\n"), "LICENSE": ("file", b"license\n"),
                 "winit/examples/main.rs": ("file", b"fn main() {}\n"),
                 "examples": ("alias", b"winit/examples"),
                 "unused/deep/asset.bin": ("file", b"unused\0asset")}
        files.update(extra or {})
        files.update(replace or {})
        self.raw_objects, self.entries = {}, files

        def obj(kind, payload):
            raw = kind.encode() + b" " + str(len(payload)).encode() + b"\0" + payload
            oid = hashlib.sha1(raw).hexdigest()
            self.raw_objects[oid] = raw
            return oid

        nested = {}
        for relative, value in files.items():
            parts = relative.split("/")
            node = nested
            for part in parts[:-1]:
                node = node.setdefault(part, {})
            node[parts[-1]] = value
        self.rows = {}

        def tree(node, prefix="."):
            rows = []
            for name, item in sorted(node.items()):
                relative = name if prefix == "." else prefix + "/" + name
                if isinstance(item, dict):
                    mode, oid = b"40000", tree(item, relative)
                else:
                    kind, data = item
                    mode = b"120000" if kind == "alias" else b"100644"
                    oid = obj("blob", data)
                rows.append(mode + b" " + name.encode() + b"\0" + bytes.fromhex(oid))
                self.rows[relative] = (mode, oid)
            oid = obj("tree", b"".join(rows))
            return oid

        root_oid = tree(nested)
        self.rows["."] = (b"40000", root_oid)
        self.revision = obj("commit", b"tree " + root_oid.encode() +
                            b"\nauthor Tiny <tiny@invalid> 0 +0000\ncommitter Tiny <tiny@invalid> 0 +0000\n\nalias\n")
        self.checkout = self.path / "cargo/git/checkouts/tiny-0123" / self.revision[:7]
        self.checkout.mkdir(parents=True)
        for relative, (kind, data) in files.items():
            file = self.checkout / relative
            file.parent.mkdir(parents=True, exist_ok=True)
            if kind == "alias":
                file.symlink_to(data.decode("utf-8"))
            else:
                file.write_bytes(data)
        self.gitdir = self.checkout / ".git"
        (self.gitdir / "objects").mkdir(parents=True)
        (self.gitdir / "refs/heads").mkdir(parents=True)
        (self.gitdir / "HEAD").write_text("ref: refs/heads/main\n")
        (self.gitdir / "refs/heads/main").write_text(self.revision + "\n")
        (self.gitdir / "config").write_bytes(b"[core]\nrepositoryformatversion = 0\nbare = false\n")
        for oid, raw in self.raw_objects.items():
            destination = self.object_path(oid)
            destination.parent.mkdir(exist_ok=True)
            destination.write_bytes(zlib.compress(raw))
        self.root = self.checkout / package
        self.frame = self.path / "frame"
        self.frame.mkdir()
        source = "git+https://example.invalid/tiny.git"
        self.package = {"id": source + "#tiny@1.0.0", "name": "tiny", "version": "1.0.0",
                        "source": source + "#" + self.revision, "manifest_path": str(self.root / "Cargo.toml")}
        self.metadata = {"packages": [self.package]}
        self.lock = {("tiny", "1.0.0", self.package["source"]): {}}

    def object_path(self, oid):
        return self.gitdir / "objects" / oid[:2] / oid[2:]

    def collect(self):
        return C.collect_alias_fixture(self.frame, self.metadata, self.lock,
                                       time.monotonic_ns() + 15_000_000_000,
                                       fixture_scope=self.path, binary=C.GIT, expected_hash=C.GIT_SHA256)

    def verify(self):
        return V.revalidate_alias_fixture(self.frame, self.metadata, self.lock,
                                         fixture_scope=self.path, binary=C.GIT, expected_hash=C.GIT_SHA256)

    def record(self):
        return F.load(self.frame / "git-source-proof.json")["packages"][self.package["id"]]

    def snapshot(self):
        return F.load(self.frame / "git-source-admin.json")["packages"][self.package["id"]]

    def reseal(self):
        path = self.frame / "git-collector-receipt.json"
        receipt = F.load(path)
        inventory = F.inventory(F.tree_files(self.frame / "git-object-proof"))
        F.merge(inventory, F.inventory([self.frame / "git-source-proof.json", self.frame / "git-source-admin.json"]))
        receipt.update(artifact_sha256=inventory, artifact_seal=F.canonical(inventory))
        path.write_text(json.dumps(receipt))

    def change_json(self, filename, change):
        path = self.frame / filename
        value = F.load(path)
        change(value["packages"][self.package["id"]])
        path.write_text(json.dumps(value))
        self.reseal()

    def retire(self, relative):
        path = self.checkout / relative
        destination = self.path / ("retired-" + str(len(list(self.path.glob("retired-*")))))
        path.rename(destination)
        return destination
