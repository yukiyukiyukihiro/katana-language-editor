"""実 Git の入力構築と検証口。"""

from functools import partial
import hashlib
import json
from pathlib import Path
import shutil
import sys
import time
import zlib

from .. import msrv_files as F, msrv_git as G, msrv_git_collect as C, msrv_git_verify as V


def git_fixture_identity():
    if sys.platform == "darwin":
        return C.GIT, C.GIT_SHA256
    executable = shutil.which("git")
    if executable is None:
        raise FileNotFoundError("Git is required for the local fixture")
    binary = Path(executable).resolve(strict=True)
    return binary, F.sha(binary)


def fixture(self, subpackage=False, tracked_marker=False, executable=False, commit_extra=b""):
    manifest = b"[package]\nname='tiny'\nversion='1.0.0'\n"
    raw_objects = {}

    def obj(kind, payload):
        raw = kind.encode() + b" " + str(len(payload)).encode() + b"\0" + payload
        oid = hashlib.sha1(raw).hexdigest()
        raw_objects[oid] = raw
        return oid

    blob = obj("blob", manifest)
    marker_blob = obj("blob", b"tracked marker\n") if tracked_marker else None
    rows = [(b"Cargo.toml", b"100755" if executable else b"100644", blob)]
    if tracked_marker:
        rows.append((b".cargo-ok", b"100644", marker_blob))

    def tree(rows):
        return obj("tree", b"".join(mode + b" " + name + b"\0" + bytes.fromhex(oid)
                                   for name, mode, oid in sorted(rows)))

    package_tree = tree(rows)
    root_tree = tree([(b"crate", b"40000", package_tree)]) if subpackage else package_tree
    revision = obj("commit", b"tree " + root_tree.encode() +
                   b"\nauthor Tiny <tiny@invalid> 0 +0000\ncommitter Tiny <tiny@invalid> 0 +0000\n\ntiny\n" + commit_extra)
    self.checkout = self.path / "cargo/git/checkouts/tiny-0123" / revision[:7]
    self.root = self.checkout / "crate" if subpackage else self.checkout
    self.root.mkdir(parents=True)
    self.manifest = self.root / "Cargo.toml"
    self.manifest.write_bytes(manifest)
    if executable:
        self.manifest.chmod(0o755)
    if tracked_marker:
        (self.root / ".cargo-ok").write_bytes(b"tracked marker\n")
    self.gitdir = self.checkout / ".git"
    (self.gitdir / "objects").mkdir(parents=True)
    (self.gitdir / "refs/heads").mkdir(parents=True)
    (self.gitdir / "HEAD").write_text("ref: refs/heads/main\n")
    (self.gitdir / "refs/heads/main").write_text(revision + "\n")
    (self.gitdir / "config").write_text("[core]\nrepositoryformatversion = 0\nbare = false\n")
    for oid, raw in raw_objects.items():
        destination = self.gitdir / "objects" / oid[:2] / oid[2:]
        destination.parent.mkdir(exist_ok=True)
        destination.write_bytes(zlib.compress(raw))
    self.frame = self.path / "frame"
    self.frame.mkdir()
    source_base = "git+https://example.invalid/tiny.git"
    self.package = {"id": source_base + "#tiny@1.0.0", "name": "tiny", "version": "1.0.0",
                    "source": source_base + "#" + revision, "manifest_path": str(self.manifest)}
    self.metadata = {"packages": [self.package]}
    self.lock = {("tiny", "1.0.0", self.package["source"]): {}}
    self.revision = revision


def collect(self, deadline=None):
    if deadline is None:
        deadline = time.monotonic_ns() + 15_000_000_000
    if sys.platform == "darwin":
        return C.collect_and_source_map(self.frame, self.metadata, self.lock, deadline)
    return C.collect_fixture(self.frame, self.metadata, self.lock, deadline, **self.fixture_authority())


def fixture_authority(self):
    binary, expected_hash = git_fixture_identity()
    return dict(fixture_scope=self.path, binary=binary, expected_hash=expected_hash)


def complete_verifier(self):
    if sys.platform == "darwin":
        return V.revalidate_and_source_map
    return partial(V.revalidate_fixture, **self.fixture_authority())


def verify_complete(self):
    return self.complete_verifier()(self.frame, self.metadata, self.lock)


def verify(self):
    return G.source_map(self.frame, self.metadata, self.lock)


def proof(self):
    return F.load(self.frame / "git-source-proof.json")


def change_proof(self, transform):
    proof = self.proof()
    transform(proof["packages"][self.package["id"]])
    (self.frame / "git-source-proof.json").write_text(json.dumps(proof))


def receipt(self):
    return F.load(self.frame / "git-collector-receipt.json")
