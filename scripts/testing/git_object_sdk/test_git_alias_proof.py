"""R2 alias vectors. Real loose objects, fixed Git; no old test inheritance."""

from copy import deepcopy
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import stat
import sys
import tempfile
import time
import unittest
import zlib
from unittest.mock import patch

from . import msrv_files as F, msrv_git as G, msrv_git_alias as A
from . import msrv_git_collect as C, msrv_git_verify as V
from .prefixedsupport import msrv_fixtures as relocation
from .prefixedsupport.normal_entry_fixtures import module_fixture
from .prefixedsupport import fixture_source_repairs as repairs


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


def classify(identifier):
    owner = identifier.split("::", 1)[-1].rsplit(".", 1)[0].rsplit(".", 1)[-1]
    return "sdk-git-alias-schema" if owner == "AliasSchemaTests" else "sdk-git-alias-real"


def portable_fixture_write(path, raw):
    # 所有temp内のfixture生成だけをportableにし、本番strict writerは変更しない。
    F.safe(path.parent, directory=True)
    with path.open("xb") as stream:
        stream.write(raw)
    return F.descriptor(path)


def reviewed_fixtures(root):
    path = root / 'scripts/testing/runner_platform/resources/sdk-alias-reviewed-fixtures.json'
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != '354913594c6754fc881b1555a5ed533a5736ff3cd9a9cc08d32bb8be901cab20':
        raise ValueError('reviewed SDK fixture identity differs')
    return json.loads(raw)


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


class AliasProofTests(unittest.TestCase):
    def fixture(self, **kwargs):
        return AliasFixture(RUN / "scratch", **kwargs)

    def assert_rejected(self, fixture, pattern):
        with self.assertRaisesRegex((ValueError, KeyError, OSError), pattern):
            fixture.verify()

    def test_file_alias_parent_targets_complete_package(self):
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

    def test_tree_alias_proves_complete_target_subtree(self):
        for root_package in (False, True):
            with self.subTest(root_package=root_package):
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
                for missing in ("shared/one.rs", "shared/nested/two.rs"):
                    with self.subTest(missing=missing):
                        retired = f.retire(missing)
                        self.assert_rejected(f, "complete tree entries")
                        retired.rename(f.checkout / missing)

    def test_sibling_code_alias_requires_only_target_file_and_ancestors(self):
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

    def test_unused_checkout_subtrees_and_blobs_not_required(self):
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

    def test_required_target_ancestor_tree_missing_rejected(self):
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

    def test_all_commands_still_commit_or_tree_with_original_caps(self):
        for remove_blobs in (False, True):
            with self.subTest(remove_blobs=remove_blobs):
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

    def test_target_tree_reuse_deduplicates_needed_objects(self):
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

    def test_authenticated_forward_tree_then_parent_positive(self):
        for prefix in ("src", "missing", "README.md", "build.rs"):
            with self.subTest(prefix=prefix):
                f = self.fixture(extra={"winit/forward": ("alias", (prefix + "/../Cargo.toml").encode())})
                if prefix == "src":
                    f.collect()
                    self.assertEqual(f.snapshot()["aliases"]["winit/forward"]["target"]["relative"], "winit/Cargo.toml")
                else:
                    with self.assertRaises(C.Pending) as raised:
                        f.collect()
                    self.assertIn("missing" if prefix == "missing" else ("chain" if prefix == "README.md" else "intermediate"), str(raised.exception))

    def test_alias_hash_type_raw_or_identity_tamper_rejected(self):
        for case in ("raw_bytes", "raw_hex", "raw_sha256", "blob_oid", "regular", "link_identity"):
            with self.subTest(case=case):
                f = self.fixture()
                f.collect()
                if case in ("raw_bytes", "regular", "link_identity"):
                    f.retire("winit/README.md")
                    link = f.root / "README.md"
                    if case == "regular":
                        link.write_bytes(b"../README.md")
                    else:
                        link.symlink_to("../LICENSE" if case == "raw_bytes" else "../README.md")
                else:
                    def change(r):
                        alias = r["aliases"]["winit/README.md"]
                        alias[case] = "00" if case == "raw_hex" else "0" * (40 if case == "blob_oid" else 64)
                    f.change_json("git-source-admin.json", change)
                self.assert_rejected(f, "alias|tracked.*link")

    def test_target_file_or_tree_tamper_even_resealed_rejected(self):
        for case in ("bytes", "execute", "missing_child", "extra_child", "empty_directory", "target_identity"):
            with self.subTest(case=case):
                f = self.fixture(extra={"winit/shared": ("alias", b"../shared"), "shared/x": ("file", b"x")})
                f.collect()
                if case == "bytes":
                    (f.checkout / "README.md").write_bytes(b"tamper")
                elif case == "execute":
                    (f.checkout / "README.md").chmod(0o755)
                elif case == "missing_child":
                    f.retire("shared/x")
                elif case == "extra_child":
                    (f.checkout / "shared/extra").write_bytes(b"extra")
                elif case == "empty_directory":
                    (f.checkout / "shared/empty").mkdir()
                else:
                    raw = f.retire("README.md").read_bytes()
                    (f.checkout / "README.md").write_bytes(raw)
                f.reseal()
                self.assert_rejected(f, "blob/source|mode|complete tree entries|identity|alias admin")

    def test_lock_checkout_package_and_other_frame_binding_rejected(self):
        for case in ("metadata_revision", "lock_revision", "package_path", "checkout_root", "other_frame", "resolver_passed"):
            with self.subTest(case=case):
                f = self.fixture()
                f.collect()
                if case == "metadata_revision":
                    f.package["source"] = f.package["source"][:-40] + "0" * 40
                elif case == "lock_revision":
                    f.lock = {}
                elif case == "package_path":
                    f.change_json("git-source-proof.json", lambda r: r.update(package_path="."))
                elif case == "checkout_root":
                    f.change_json("git-source-admin.json", lambda r: r["admin"].update(checkout_root=str(f.root)))
                elif case == "resolver_passed":
                    f.change_json("git-source-proof.json", lambda r: r.update(resolver_passed=True))
                else:
                    def change(r):
                        oid = f.revision
                        path = f.path / "other-frame/git-object-proof/objects" / oid
                        path.parent.mkdir(parents=True)
                        path.write_bytes(F.receipt(r["objects"][oid]))
                        r["objects"][oid] = F.descriptor(path)
                    f.change_json("git-source-proof.json", change)
                self.assert_rejected(f, "revision|checkout|path|schema|outside|alias admin")

    def test_escape_chain_cycle_missing_and_untracked_targets_rejected(self):
        for case, raw in (("absolute", b"/outside"), ("escape_return", b"../../winit/Cargo.toml"),
                          ("target_link", b"README.md"), ("two_link_cycle", b"b"),
                          ("self_tree", b"../winit"), ("ancestor_tree", b".."),
                          ("missing", b"../absent"), ("untracked", b"../untracked"),
                          ("special", b"../README.md")):
            with self.subTest(case=case):
                extra = {"winit/a": ("alias", raw)}
                if case == "two_link_cycle":
                    extra["winit/b"] = ("alias", b"a")
                f = self.fixture(extra=extra)
                if case == "untracked":
                    (f.checkout / "untracked").write_bytes(b"untracked")
                if case == "special":
                    f.retire("README.md")
                    (f.checkout / "README.md").mkdir()
                with self.assertRaises(C.Pending) as raised:
                    f.collect()
                self.assertRegex(str(raised.exception), "unsafe|escaped|chain|cycle|absent|untracked|regular")
        f = self.fixture(extra={"unrelated/a": ("alias", b"b"), "unrelated/b": ("alias", b"a")})
        f.collect()
        self.assertNotIn("unrelated/a", f.snapshot()["aliases"])

    def test_complete_package_and_reachable_alias_records_exact(self):
        for case in ("untracked", "missing_file", "missing_alias", "target_alias_record", "extra_alias_record", "partial_target_tree"):
            with self.subTest(case=case):
                f = self.fixture(extra={"winit/shared": ("alias", b"../shared"),
                                        "shared/x": ("file", b"x"), "shared/link": ("alias", b"../LICENSE")})
                f.collect()
                if case == "untracked":
                    (f.root / "extra").touch()
                elif case == "missing_file":
                    f.retire("winit/build.rs")
                elif case == "missing_alias":
                    f.retire("winit/README.md")
                elif case == "partial_target_tree":
                    f.retire("shared/x")
                elif case == "target_alias_record":
                    f.change_json("git-source-admin.json", lambda r: r["aliases"].pop("shared/link"))
                else:
                    f.change_json("git-source-admin.json", lambda r: r["aliases"].update({"extra": deepcopy(r["aliases"]["winit/README.md"])}))
                self.assert_rejected(f, "complete tree entries|alias admin|No such file")

    def test_global_strict_paths_and_registry_symlinks_still_rejected(self):
        from . import msrv_capture_context as Context, msrv_capture_io as IO
        f = self.fixture()
        for location in ("source", "checkout", "admin", "store", "artifact", "registry"):
            with self.subTest(location=location):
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
        for location in ("checkout", "admin", "store", "artifact"):
            with self.subTest(boundary=location):
                g = self.fixture()
                if location == "checkout":
                    original = g.checkout
                    original.rename(g.path / "real-checkout")
                    original.symlink_to(g.path / "real-checkout", target_is_directory=True)
                    with self.assertRaisesRegex(ValueError, "symlink"):
                        g.collect()
                    continue
                g.collect()
                path = {"admin": g.frame / "git-source-admin.json", "store": g.gitdir / "objects",
                        "artifact": Path(g.record()["objects"][g.revision]["path"])}[location]
                moved = g.path / "boundary-original"
                path.rename(moved)
                path.symlink_to(moved, target_is_directory=location == "store")
                self.assert_rejected(g, "symlink")

    def test_pure_revalidation_no_spawn_write_and_two_observations(self):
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

    def test_original_test_and_fixture_bytes_preserved(self):
        root = Path(__file__).resolve().parents[3]
        from runner_platform.collection_admission import admission
        from runner_platform.collection_contract import ADMISSION
        fixture = reviewed_fixtures(root)
        pins = {row['path']: row['sha256'] for row in fixture['original164']}
        admission(root)
        reviewed = {row['path']: row['sha256'] for row in json.loads((root / ADMISSION).read_bytes())['files']}
        authorized = {'scripts/testing/git_object_sdk/' + name for name in (
            'README.md', 'acceptance.py', 'msrv_capture.py', 'msrv_capture_context.py',
            'msrv_git_collect.py', 'msrv_git_verify.py', 'msrv_join.py', 'msrv_state.py',
            'test_lock_sources.py')}
        self.assertEqual(len(pins), 164)
        self.assertEqual(len(set(pins) - authorized), 155)
        protected = {p: h for p, h in pins.items() if p.startswith("scripts/testing/git_object_sdk/") and (
            "/test" in p or "/contracts/" in p or "/controller/" in p or "/prefixedsupport/resources/" in p)}
        self.assertTrue(protected)
        repair_manifest, original_raw = repairs.load_manifest(root)
        records = {row['path']: row for row in repair_manifest['entries']}
        transitions = {}
        # 原本は固定したまま、承認済み5件だけ旧像・実新像・保存diffの三者で証明する。
        for relative, record in records.items():
            transitions[relative] = repairs.load_transition(root, record)
            self.assertTrue(repairs.validate_transition(record, *transitions[relative]))
        original = {'a/b': {'tilde~key': ['old', {'x/y': 7}]}, 'tail': ['keep']}
        changes = [
            {'pointer': '/a~1b/tilde~0key/0', 'before': 'old'},
            {'pointer': '/a~1b/tilde~0key/1/x~1y', 'before': 7},
            {'pointer': '/tail/0', 'before': 'first'},
            {'pointer': '/tail/0', 'before': 'last'},
        ]
        relocated = {'a/b': {'tilde~key': ['new', {'x/y': 9}]}, 'tail': ['changed']}
        relocated_before = deepcopy(relocated)
        with patch.object(relocation, '_restore_from_map', wraps=relocation._restore_from_map) as recursive:
            restored = relocation._restore(relocated, '', changes)
        mappings = [call.args[2] for call in recursive.call_args_list]
        self.assertGreater(len(mappings), 1)
        self.assertTrue(all(mapping is mappings[0] for mapping in mappings))
        self.assertEqual(restored, original | {'tail': ['last']})
        self.assertEqual(relocated, relocated_before)
        for relative, expected in protected.items():
            with self.subTest(relative=relative):
                if relative in authorized:
                    expected = reviewed[relative]
                if relative in records:
                    self.assertTrue(repairs.validate_transition(records[relative], *transitions[relative]))
                else:
                    self.assertEqual(hashlib.sha256((root / relative).read_bytes()).hexdigest(), expected)

        def encoded(value):
            return json.dumps(value, allow_nan=False).encode('utf-8')

        self.assertEqual(repairs.validate_manifest(encoded(repair_manifest), original_raw), repair_manifest)
        # loaderの認証拒否と、hashに依存しないschema拒否を別々に通す。
        authenticated_raw = repairs.normal.authenticated_bytes(
            F.safe(root / repairs.REPAIRS / 'manifest.json'), repairs.MANIFEST_SHA256)
        with tempfile.TemporaryDirectory(dir=RUN / 'scratch') as directory:
            fixture_root = Path(directory)
            for relative, raw in ((repairs.ORIGINAL, original_raw),
                                  (repairs.REPAIRS / 'manifest.json', authenticated_raw)):
                target = fixture_root / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(raw)
            self.assertEqual(repairs.load_manifest(fixture_root), (repair_manifest, original_raw))
            (fixture_root / repairs.REPAIRS / 'manifest.json').write_bytes(authenticated_raw + b' ')
            with self.assertRaisesRegex(ValueError, 'fixture controller changed: manifest.json'):
                repairs.load_manifest(fixture_root)
        for raw in (original_raw + b' ', original_raw[:-1]):
            with self.assertRaisesRegex(ValueError, 'fixture repair bytes differ'):
                repairs.validate_manifest(encoded(repair_manifest), raw)

        mutations = []
        for location in ('manifest', 'baseline', 'diff_format', 'entry', 'before', 'after', 'diff'):
            nodes = {'manifest': repair_manifest, 'baseline': repair_manifest['baseline'],
                     'diff_format': repair_manifest['diff_format'], 'entry': repair_manifest['entries'][0],
                     **{key: repair_manifest['entries'][0][key] for key in ('before', 'after', 'diff')}}
            for missing in (None, *nodes[location]):
                value = deepcopy(repair_manifest)
                node = {'manifest': value, 'baseline': value['baseline'],
                        'diff_format': value['diff_format'], 'entry': value['entries'][0],
                        **{key: value['entries'][0][key] for key in ('before', 'after', 'diff')}}[location]
                if missing is None:
                    node['foreign'] = 'not admitted'
                else:
                    node.pop(missing)
                mutations.append(value)
        for key, bad in (('schema', 'unknown'), ('schema', True), ('entries', {}), ('baseline', []),
                         ('diff_format', None)):
            mutations.append({**deepcopy(repair_manifest), key: bad})
        for key, bad in (('entries', True), ('entries', 163), ('sha256', '0' * 64), ('size', 44213)):
            value = deepcopy(repair_manifest)
            value['baseline'][key] = bad
            mutations.append(value)
        for key, bad in (('context', True), ('context', 4), ('encoding', 'latin-1'),
                         ('engine', 'patch'), ('headers', 'foreign'), ('lineterm', 'CRLF')):
            value = deepcopy(repair_manifest)
            value['diff_format'][key] = bad
            mutations.append(value)
        for path in ('foreign.py', '../test_audit.py', '/test_audit.py', True):
            value = deepcopy(repair_manifest)
            value['entries'][0]['path'] = path
            mutations.append(value)
        for entries in (repair_manifest['entries'][:-1], repair_manifest['entries'] + [repair_manifest['entries'][0]],
                        [repair_manifest['entries'][0]] * 4, [None] * 4):
            mutations.append({**deepcopy(repair_manifest), 'entries': entries})
        for key in ('before', 'after', 'diff'):
            for field, bad in (('sha256', True), ('sha256', 'A' * 64), ('sha256', 'a' * 63),
                               ('sha256', 'g' * 64), ('size', True), ('size', -1),
                               ('size', '1'), ('size', 1.5)):
                value = deepcopy(repair_manifest)
                value['entries'][0][key][field] = bad
                mutations.append(value)
            value = deepcopy(repair_manifest)
            value['entries'][0][key] = []
            mutations.append(value)
        for field, bad in (('sha256', '0' * 64), ('size', repair_manifest['entries'][0]['before']['size'] + 1)):
            value = deepcopy(repair_manifest)
            value['entries'][0]['before'][field] = bad
            mutations.append(value)
        for value in mutations:
            with self.assertRaises(ValueError):
                repairs.validate_manifest(encoded(value), original_raw)
        manifest_raw = encoded(repair_manifest)
        for raw in (b'{"schema":"sdk-fixture-repair-v1",' + manifest_raw[1:],
                    manifest_raw.replace(b'"size": ', b'"size": 0, "size": ', 1)):
            with self.assertRaisesRegex(ValueError, 'duplicate JSON key'):
                repairs.validate_manifest(raw, original_raw)
        for relative, record in records.items():
            for index, key in enumerate(('before', 'after', 'diff')):
                altered = list(transitions[relative])
                altered[index] += b'\n'
                with self.assertRaisesRegex(ValueError, 'fixture repair bytes differ'):
                    repairs.validate_transition(record, *altered)
                resealed = deepcopy(record)
                resealed[key] = {'sha256': hashlib.sha256(altered[index]).hexdigest(), 'size': len(altered[index])}
                with self.assertRaisesRegex(ValueError, 'fixture repair canonical diff differs'):
                    repairs.validate_transition(resealed, *altered)


class AliasSchemaTests(unittest.TestCase):
    def valid_alias(self):
        raw = b"../README.md"
        info = {k: 1 for k in "device inode size mtime_ns ctime_ns mode".split()}
        return {"blob_oid": A.blob_oid(raw), "raw_hex": raw.hex(),
                "raw_sha256": hashlib.sha256(raw).hexdigest(), "identity": info,
                "target": {"relative": "README.md", "kind": "file", "mode": "100644", "oid": "a" * 40,
                           "identity": deepcopy(info)}}

    def test_v2_proof_keeps_record_shape_and_commit_tree_objects_only(self):
        with tempfile.TemporaryDirectory() as directory:
            frame = Path(directory)
            area = frame / "git-object-proof"
            area.mkdir()
            for raw, kind in ((b"commit 0\0", "commit"), (b"tree 0\0", "tree")):
                with self.subTest(kind=kind):
                    oid = hashlib.sha1(raw).hexdigest()
                    descriptor = portable_fixture_write(area / oid, raw)
                    record = {"revision": oid, "package_path": ".", "objects": {oid: descriptor}}
                    A.shape(record, "revision package_path objects")
                    self.assertEqual(G.object_bytes(oid, record["objects"], kind), b"")
                    G.validate_objects(frame, record["objects"])
                    with self.assertRaisesRegex(ValueError, "schema"):
                        A.shape({**record, "admitted": True}, "revision package_path objects")
            for raw in (b"blob 0\0", b"tree 1\0", b"tree 00\0", b"tree 0", b"unknown 0\0"):
                with self.subTest(raw=raw.hex()):
                    oid = hashlib.sha1(raw).hexdigest()
                    descriptor = portable_fixture_write(area / oid, raw)
                    with self.assertRaises(ValueError):
                        G.validate_objects(frame, {oid: descriptor})
            with self.assertRaises(ValueError):
                G.object_bytes("not-an-oid", {}, "tree")
        row = b"120000 link\0" + b"x" * 20
        self.assertEqual(A.parse_rows(row), {b"link": (b"120000", b"x".hex() * 20)})
        with self.assertRaises(ValueError):
            G.parse_rows(row)

    def test_alias_target_exact_types_unknown_duplicate_and_missing_fields(self):
        original = self.valid_alias()
        for location in ("alias", "identity", "target", "target_identity"):
            for change in ("missing", "extra", "bool"):
                with self.subTest(location=location, change=change):
                    value = deepcopy(original)
                    node = {"alias": value, "identity": value["identity"], "target": value["target"],
                            "target_identity": value["target"]["identity"]}[location]
                    if change == "missing":
                        node.pop(next(iter(node)))
                    elif change == "extra":
                        node["resolver_passed"] = True
                    else:
                        node[next(iter(node))] = True
                    with self.assertRaises((ValueError, TypeError)):
                        A.alias_schema(value)
        for raw in (b'{"a":1,"a":2}', b'{"n":NaN}', b'{"n":Infinity}'):
            with self.subTest(raw=raw.decode()):
                with self.assertRaises(ValueError):
                    F.decode(raw)
        for role in ("complete", "ancestor", "unknown", True):
            with self.subTest(role=role):
                value = {".": {"oid": "a" * 40, "role": role}}
                if role in ("complete", "ancestor"):
                    A.trees_schema(value)
                else:
                    with self.assertRaisesRegex(ValueError, "role"):
                        A.trees_schema(value)
        for value in ({".": {"oid": "a" * 40}}, {".": {"oid": "a" * 40, "role": "ancestor", "extra": 1}}):
            with self.subTest(tree=value):
                with self.assertRaises(ValueError):
                    A.trees_schema(value)

    def test_raw_hex_and_blob_hash_are_not_target_content_hash(self):
        value = self.valid_alias()
        raw = bytes.fromhex(value["raw_hex"])
        self.assertEqual(value["blob_oid"], hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest())
        self.assertEqual(len(raw), 12)
        self.assertEqual(A.alias_schema(value), value)
        value["raw_sha256"] = hashlib.sha256(b"readme\n").hexdigest()
        with self.assertRaisesRegex(ValueError, "raw/blob"):
            A.alias_schema(value)

    def test_parent_components_are_checked_before_cancellation(self):
        for prefix in ("src", "missing", "alias", "regular"):
            with self.subTest(prefix=prefix):
                self.assertEqual(A.raw_parts((prefix + "/../Cargo.toml").encode()), [prefix, "..", "Cargo.toml"])
                rows = {"winit": b"40000", "winit/src": b"40000", "winit/alias": b"120000",
                        "winit/regular": b"100644", "winit/Cargo.toml": b"100644"}
                seen = []
                def lookup(parts):
                    relative = PurePosixPath(*parts)
                    seen.append(relative.as_posix())
                    return relative, rows[relative.as_posix()], "a" * 40
                if prefix == "src":
                    dest, mode, _ = A._resolve_target(PurePosixPath("winit/link"), b"src/../Cargo.toml", lookup)
                    self.assertEqual((dest.as_posix(), mode), ("winit/Cargo.toml", b"100644"))
                    self.assertEqual(seen, ["winit/src", "winit", "winit/Cargo.toml"])
                else:
                    with self.assertRaises((ValueError, KeyError)):
                        A._resolve_target(PurePosixPath("winit/link"), (prefix + "/../Cargo.toml").encode(), lookup)
                    self.assertEqual(seen, ["winit/" + prefix])

    def test_invalid_relative_raw_targets_rejected(self):
        for raw in (b"", b"a\0b", b"/a", b"a//b", b"./a", b"a/./b", b".git/x", b"a/", b"../.git/config", b"\xff"):
            with self.subTest(raw=raw.hex()):
                with self.assertRaises((ValueError, UnicodeError)):
                    A.raw_parts(raw)
        self.assertEqual(A.raw_parts(b"../README.md"), ["..", "README.md"])

    def test_canonical_json_roundtrip_and_version_boundaries(self):
        value = self.valid_alias()
        compact = json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
        pretty = (json.dumps(value, sort_keys=True, indent=2) + "\n").encode()
        self.assertNotEqual(hashlib.sha256(compact).hexdigest(), hashlib.sha256(pretty).hexdigest())
        self.assertEqual(F.canonical(F.decode(compact)), F.canonical(F.decode(pretty)))
        self.assertEqual(A.alias_schema(F.decode(pretty)), value)
        info = A.identity(Path(__file__).stat())
        A.identity_schema(F.decode(json.dumps(info)))
        self.assertEqual(set(info), {"device", "inode", "size", "mtime_ns", "ctime_ns", "mode"})
        self.assertNotEqual(A.PROOF, "kle-sdk-git-objects-v1")
        self.assertNotEqual(A.ADMIN, "kle-sdk-git-admin-v1")
        for proof_schema, admin_schema in (("kle-sdk-git-objects-v1", A.ADMIN), (A.PROOF, "kle-sdk-git-admin-v1")):
            with self.subTest(proof_schema=proof_schema, admin_schema=admin_schema):
                with tempfile.TemporaryDirectory() as directory:
                    frame = Path(directory)
                    portable_fixture_write(frame / "git-source-proof.json", json.dumps(
                        {"schema": proof_schema, "packages": {}}, sort_keys=True, indent=2, allow_nan=False).encode() + b"\n")
                    portable_fixture_write(frame / "git-source-admin.json", json.dumps(
                        {"schema": admin_schema, "packages": {}}, sort_keys=True, indent=2, allow_nan=False).encode() + b"\n")
                    with self.assertRaisesRegex(ValueError, "v2 Git proof/admin"):
                        A.source_map_v2(frame, {"packages": []}, {})


class AliasAuthorityRegressionTests(unittest.TestCase):
    def fixture(self):
        return AliasFixture(RUN / "scratch", extra={
            "winit/shared": ("alias", b"../shared"), "shared/x": ("file", b"x"),
            "shared/nested/y": ("file", b"y")})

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

    def test_actual_entries_stop_at_first_unknown_package_or_target(self):
        for relative in ("winit", "shared"):
            with self.subTest(relative=relative):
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

    def test_schema_valid_alias_authority_resealed_commit_and_live_reject(self):
        for live in (False, True):
            with self.subTest(live=live):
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
                self.assert_submission_sealed(f)
                reason = ("alias live identity/raw Git blob mismatch" if live else
                          "Git alias admin/source changed or unknown schema attributes")
                with self.assertRaisesRegex(ValueError, "^" + reason + "$"):
                    f.verify()

    def test_schema_valid_tree_role_oid_and_target_subset_resealed_reject(self):
        for case in ("role", "oid", "target_subset"):
            with self.subTest(case=case):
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
                self.assert_submission_sealed(f)
                with self.assertRaisesRegex(ValueError, "^Git alias admin/source changed or unknown schema attributes$"):
                    f.verify()

    def test_schema_valid_required_tree_proof_subset_resealed_reject(self):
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
        self.assert_submission_sealed(f)
        # 欠落treeのOIDをcommit由来lookupが要求する。schemaや旧receipt不整合ではない。
        with self.assertRaises(KeyError) as raised:
            f.verify()
        self.assertEqual(raised.exception.args, (oid,))
