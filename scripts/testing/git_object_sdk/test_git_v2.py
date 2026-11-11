"""Own tiny loose-object Git repositories, real fixed cat-file, no cache/network."""

from functools import partial
import hashlib
import json
from pathlib import Path
import shutil
import sys
import tempfile
import time
import unittest
import zlib

from . import msrv_files as F, msrv_git as G, msrv_git_collect as C, msrv_git_verify as V

from .prefixedsupport.normal_entry_fixtures import module_fixture


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


def git_fixture_identity():
    if sys.platform == "darwin":
        return C.GIT, C.GIT_SHA256
    executable = shutil.which("git")
    if executable is None:
        raise FileNotFoundError("Git is required for the local fixture")
    binary = Path(executable).resolve(strict=True)
    return binary, F.sha(binary)


def classify(identifier):
    name = identifier.rsplit(".", 1)[-1]
    if any(word in name for word in ("marker", "admin", "mode", "untracked")):
        return "git-admin-source-seal"
    if any(word in name for word in ("frame", "descriptor", "object", "schema", "blob", "lock", "ancestor")):
        return "git-authentication-negative"
    return "offline-bounded-collector"


class GitV2(unittest.TestCase):
    def setUp(self):
        self.path = Path(tempfile.mkdtemp(prefix=self._testMethodName + "-", dir=RUN / "scratch"))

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

    def test_production_fixed_entry_and_independent_verifier(self):
        self.fixture()
        inventory = self.collect()
        verified = self.verify()
        self.assertIn(str(self.manifest), verified)
        self.assertTrue(set(verified).issubset(inventory))
        self.assertEqual(self.receipt()["status"], "collected")
        for command in (self.frame / "git-object-proof/commands").glob("*/command.json"):
            row = F.load(command)
            self.assertEqual(row["argv"][0], str(git_fixture_identity()[0]))
            self.assertIn(row["kind"], ("commit", "tree"))
            self.assertLessEqual(row["finished_ns"], row["deadline_ns"])
            self.assertEqual(row["exit_code"], 0)
            self.assertEqual(F.receipt(row["stderr"]), b"")
        binary, expected_hash = git_fixture_identity()
        self.assertEqual(F.sha(binary), expected_hash)

    def test_marker_root_empty_added_to_source_set(self):
        self.fixture()
        marker = self.checkout / ".cargo-ok"
        marker.write_bytes(b"")
        self.assertIn(str(marker), self.collect())
        self.assertIn(str(marker), self.verify())

    def test_marker_subpackage_checkout_root_separate(self):
        self.fixture(subpackage=True)
        marker = self.checkout / ".cargo-ok"
        marker.write_bytes(b"")
        self.assertIn(str(marker), self.collect())
        self.assertIn(str(marker), self.verify())

    def test_marker_nonempty_rejected(self):
        self.fixture()
        (self.checkout / ".cargo-ok").write_bytes(b"x")
        with self.assertRaises(C.Pending):
            self.collect()

    def test_marker_executable_rejected(self):
        self.fixture()
        marker = self.checkout / ".cargo-ok"
        marker.touch()
        marker.chmod(0o755)
        with self.assertRaises(C.Pending):
            self.collect()

    def test_marker_symlink_rejected(self):
        self.fixture()
        (self.checkout / ".cargo-ok").symlink_to(self.manifest)
        with self.assertRaises(C.Pending):
            self.collect()

    def test_marker_directory_rejected(self):
        self.fixture()
        (self.checkout / ".cargo-ok").mkdir()
        with self.assertRaises(C.Pending):
            self.collect()

    def test_marker_nested_untracked_not_exempt(self):
        self.fixture(subpackage=True)
        (self.root / ".cargo-ok").touch()
        with self.assertRaises(C.Pending):
            self.collect()

    def test_marker_tracked_nonempty_ordinary_blob(self):
        self.fixture(tracked_marker=True)
        self.collect()
        self.assertIn(str(self.root / ".cargo-ok"), self.verify())
        (self.root / ".cargo-ok").write_bytes(b"")
        with self.assertRaises(ValueError):
            self.verify()

    def test_marker_tracked_subpackage_and_root_admin_both(self):
        self.fixture(subpackage=True, tracked_marker=True)
        (self.checkout / ".cargo-ok").touch()
        inventory = self.collect()
        self.assertIn(str(self.checkout / ".cargo-ok"), inventory)
        self.assertIn(str(self.root / ".cargo-ok"), inventory)

    def test_marker_removed_post_collection(self):
        self.fixture()
        marker = self.checkout / ".cargo-ok"
        marker.touch()
        self.collect()
        marker.rename(self.path / "removed-marker")
        with self.assertRaises(ValueError):
            self.verify()

    def test_marker_added_after_absence_seal(self):
        self.fixture()
        self.collect()
        (self.checkout / ".cargo-ok").touch()
        with self.assertRaises(ValueError):
            self.verify()

    def test_marker_mode_changed_even_without_execute(self):
        self.fixture()
        marker = self.checkout / ".cargo-ok"
        marker.touch()
        marker.chmod(0o600)
        self.collect()
        marker.chmod(0o644)
        with self.assertRaises(ValueError):
            self.verify()

    def test_admin_unknown_attribute_rejected(self):
        self.fixture()
        self.collect()
        path = self.frame / "git-source-admin.json"
        proof = F.load(path)
        proof["packages"][self.package["id"]]["skip"] = True
        path.write_text(json.dumps(proof))
        with self.assertRaises(ValueError):
            self.verify()

    def test_admin_bool_size_not_integer_zero(self):
        self.fixture()
        (self.checkout / ".cargo-ok").touch()
        self.collect()
        path = self.frame / "git-source-admin.json"
        proof = F.load(path)
        proof["packages"][self.package["id"]]["admin"]["marker"]["size"] = False
        path.write_text(json.dumps(proof))
        with self.assertRaises(ValueError):
            self.verify()

    def test_unknown_untracked_file_rejected(self):
        self.fixture()
        (self.root / ".cargo-other").touch()
        with self.assertRaises(C.Pending):
            self.collect()

    def test_blob_live_bytes_change_rejected(self):
        self.fixture()
        self.collect()
        self.manifest.write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self.verify()

    def test_mode_live_execute_bit_change_rejected(self):
        self.fixture()
        self.collect()
        self.manifest.chmod(0o755)
        with self.assertRaises(ValueError):
            self.verify()

    def test_mode_live_nonexecute_bit_source_seal(self):
        self.fixture()
        self.manifest.chmod(0o600)
        self.collect()
        self.manifest.chmod(0o644)
        with self.assertRaises(ValueError):
            self.verify()

    def test_mode_tracked_executable_success(self):
        self.fixture(executable=True)
        self.collect()
        self.assertIn(str(self.manifest), self.verify())

    def test_descriptor_outside_current_frame_rejected(self):
        self.fixture()
        self.collect()
        def escape(record):
            descriptor = record["objects"][self.revision]
            path = self.path / "outside-object"
            path.write_bytes(F.receipt(descriptor))
            descriptor.update(F.descriptor(path))
        self.change_proof(escape)
        with self.assertRaisesRegex(ValueError, "outside current frame"):
            self.verify()

    def test_descriptor_other_frame_rejected(self):
        self.fixture()
        self.collect()
        def escape(record):
            descriptor = record["objects"][self.revision]
            path = self.path / "other-frame/git-object-proof/objects" / self.revision
            path.parent.mkdir(parents=True)
            path.write_bytes(F.receipt(descriptor))
            descriptor.update(F.descriptor(path))
        self.change_proof(escape)
        with self.assertRaises(ValueError):
            self.verify()

    def test_descriptor_symlink_rejected(self):
        self.fixture()
        self.collect()
        def escape(record):
            descriptor = record["objects"][self.revision]
            alias = self.frame / "git-object-proof/alias"
            alias.symlink_to(descriptor["path"])
            descriptor["path"] = str(alias)
        self.change_proof(escape)
        with self.assertRaises(ValueError):
            self.verify()

    def test_object_raw_hash_tamper_rejected(self):
        self.fixture()
        self.collect()
        path = Path(self.proof()["packages"][self.package["id"]]["objects"][self.revision]["path"])
        path.write_bytes(b"wrong")
        with self.assertRaises(ValueError):
            self.verify()

    def test_object_oid_tamper_even_rehashed_descriptor(self):
        self.fixture()
        self.collect()
        def tamper(record):
            path = Path(record["objects"][self.revision]["path"])
            path.write_bytes(b"commit 0\0")
            record["objects"][self.revision] = F.descriptor(path)
        self.change_proof(tamper)
        with self.assertRaisesRegex(ValueError, "SHA mismatch"):
            self.verify()

    def test_object_missing_rejected(self):
        self.fixture()
        self.collect()
        self.change_proof(lambda record: record["objects"].pop(self.revision))
        with self.assertRaises(KeyError):
            self.verify()

    def test_ancestor_tree_missing_rejected(self):
        self.fixture(subpackage=True)
        self.collect()
        def remove(record):
            first = G.object_bytes(self.revision, record["objects"], "commit").split(b"\n", 1)[0]
            record["objects"].pop(first[5:].decode())
        self.change_proof(remove)
        with self.assertRaises(KeyError):
            self.verify()

    def test_schema_original_record_preserved(self):
        self.fixture(subpackage=True)
        self.collect()
        proof = self.proof()
        self.assertEqual(proof["schema"], "kle-sdk-git-objects-v1")
        self.assertEqual(set(proof["packages"][self.package["id"]]), {"revision", "package_path", "objects"})
        self.change_proof(lambda record: record.update(entries=[]))
        with self.assertRaises(ValueError):
            self.verify()

    def test_lock_exact_identity_required(self):
        self.fixture()
        self.collect()
        self.lock = {}
        with self.assertRaises(ValueError):
            self.verify()

    def test_ancestor_caller_path_not_trusted(self):
        self.fixture(subpackage=True)
        self.collect()
        self.change_proof(lambda record: record.update(package_path="."))
        with self.assertRaises(ValueError):
            self.verify()

    def test_unrelated_package_not_required(self):
        self.fixture(subpackage=True)
        (self.checkout / "unrelated-file").write_bytes(b"not authenticated, not metadata package")
        self.collect()
        self.assertNotIn(str(self.checkout / "unrelated-file"), self.verify())

    def test_receipt_self_success_not_verifier_input(self):
        self.fixture()
        self.collect()
        self.manifest.write_bytes(b"tamper")
        with self.assertRaises(ValueError):
            self.verify()
        self.assertEqual(self.receipt()["status"], "collected")

    def test_missing_local_object_typed_pending_raw_preserved(self):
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

    def test_expired_deadline_never_spawns(self):
        self.fixture()
        with self.assertRaises(C.Pending) as raised:
            self.collect(time.monotonic_ns() - 1)
        self.assertEqual(raised.exception.kind, "deadline")
        self.assertFalse((self.frame / "git-object-proof").exists())

    def test_stdout_bounded_before_object_admission(self):
        self.fixture(commit_extra=b"x" * (C.OBJECT_CAP + 1))
        with self.assertRaises(C.Pending) as raised:
            self.collect()
        self.assertEqual(raised.exception.kind, "byte_cap")
        row = F.load(self.frame / "git-object-proof/commands/1/command.json")
        self.assertEqual(Path(row["stdout"]["path"]).stat().st_size, C.OBJECT_CAP)
        self.assertFalse(row["completed"])
        self.assertEqual(row["exception"]["kind"], "byte_cap")

    def test_fixture_injection_wrong_binary_pin_rejected(self):
        self.fixture()
        with self.assertRaises(C.Pending) as raised:
            C.collect_fixture(self.frame, self.metadata, self.lock, time.monotonic_ns() + 1_000_000_000,
                              fixture_scope=self.path, binary=git_fixture_identity()[0], expected_hash="0" * 64)
        self.assertEqual(raised.exception.kind, "binary_pin")

    def test_fixture_injection_missing_binary_typed_pending(self):
        self.fixture()
        with self.assertRaises(C.Pending) as raised:
            C.collect_fixture(self.frame, self.metadata, self.lock, time.monotonic_ns() + 1_000_000_000,
                              fixture_scope=self.path, binary=self.path / "absent-git", expected_hash=git_fixture_identity()[1])
        self.assertEqual(raised.exception.kind, "binary_unavailable")

    def test_object_type_and_size_authentication(self):
        for raw in (b"tree 0\0", b"commit 1\0", b"commit 00\0", b"commit 0"):
            oid = hashlib.sha1(raw).hexdigest()
            path = self.path / oid
            path.write_bytes(raw)
            with self.assertRaises(ValueError):
                G.object_bytes(oid, {oid: F.descriptor(path)}, "commit")

    def test_fixture_injection_scope_not_production(self):
        self.fixture()
        with self.assertRaises(ValueError):
            C.collect_fixture(self.frame, self.metadata, self.lock, time.monotonic_ns() + 1_000_000_000,
                              fixture_scope=self.checkout, binary=git_fixture_identity()[0], expected_hash=git_fixture_identity()[1])
        self.assertIn(str(self.manifest), C.collect_fixture(
            self.frame, self.metadata, self.lock, time.monotonic_ns() + 15_000_000_000,
            fixture_scope=self.path, binary=git_fixture_identity()[0], expected_hash=git_fixture_identity()[1]))

    def test_external_object_alternates_pending_without_spawn(self):
        self.fixture()
        path = self.gitdir / "objects/info/alternates"
        path.parent.mkdir()
        path.write_text("/not-opened-or-created\n")
        with self.assertRaises(C.Pending) as raised:
            self.collect()
        self.assertEqual(raised.exception.kind, "external_object_store")
        self.assertEqual(list((self.frame / "git-object-proof/commands").iterdir()), [])

    def test_exclusive_frame_reuse_rejected(self):
        self.fixture()
        self.collect()
        with self.assertRaises(FileExistsError):
            self.collect()

    def test_unsafe_or_deep_package_path_rejected(self):
        for path in ("../x", "/x", "x//y", "./x", "x/", "/".join(["x"] * 129)):
            with self.assertRaises(ValueError):
                G.package_parts(path)

    def test_tree_modes_and_duplicate_names_rejected(self):
        for raw in (b"120000 link\0" + b"x" * 20, b"160000 module\0" + b"x" * 20,
                    (b"100644 same\0" + b"x" * 20) * 2,
                    b"100644 ../escape\0" + b"x" * 20, b"40000 .git\0" + b"x" * 20):
            with self.assertRaises(ValueError):
                G.parse_rows(raw)

    def test_environment_allowlist_disables_fetch_and_config(self):
        self.assertEqual(C.ENV["GIT_NO_LAZY_FETCH"], "1")
        self.assertEqual(C.ENV["GIT_NO_REPLACE_OBJECTS"], "1")
        self.assertEqual(C.ENV["GIT_OPTIONAL_LOCKS"], "0")
        self.assertEqual(C.ENV["GIT_CONFIG_GLOBAL"], "/dev/null")
        self.assertEqual(C.ENV["GIT_CONFIG_SYSTEM"], "/dev/null")
        self.assertEqual(C.ENV["GIT_CONFIG_KEY_0"], "protocol.allow")
        self.assertEqual(C.ENV["GIT_CONFIG_VALUE_0"], "never")
        self.assertNotIn("GIT_CONFIG_PARAMETERS", C.ENV)

    def test_cat_file_rejects_command_or_oid_injection(self):
        self.fixture()
        for kind, oid in (("blob", self.revision), ("commit", "--help"), ("tree", self.revision.upper())):
            with self.assertRaises(ValueError):
                C.capture(git_fixture_identity()[0], self.gitdir, kind, oid, self.path / "not-created", time.monotonic_ns() + 1_000_000_000)
        self.assertFalse((self.path / "not-created").exists())
