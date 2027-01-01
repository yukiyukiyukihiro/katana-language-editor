"""Real local Git config isolation and pure complete-domain negative regressions."""

import json
import os
from pathlib import Path
import sys
import tempfile
import unittest

from . import msrv_files as F, msrv_git_collect as C, msrv_git_verify as V

from .prefixedsupport.normal_entry_fixtures import module_fixture


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run
SENTINEL = b"V3_NON_SECRET_CONFIG_SENTINEL"


class GitV3(unittest.TestCase):
    def setUp(self):
        self.path = Path(tempfile.mkdtemp(prefix=self._testMethodName + "-", dir=RUN / "scratch"))

    def fixture(self, subpackage=False):
        from .test_git_v2 import GitV2
        fixture = GitV2()
        fixture.path = self.path
        fixture.fixture(subpackage=subpackage)
        self.f = fixture
        return fixture

    def verify(self):
        return V.revalidate_and_source_map(self.f.frame, self.f.metadata, self.f.lock)

    def rewrite(self, path, transform):
        value = F.load(path)
        transform(value)
        path.write_text(json.dumps(value))

    def command(self):
        return self.f.frame / "git-object-proof/commands/1/command.json"

    def receipt(self):
        return self.f.frame / "git-collector-receipt.json"

    def reseal(self):
        value = F.load(self.receipt())
        inventory = F.inventory(F.tree_files(self.f.frame / "git-object-proof"))
        F.merge(inventory, F.inventory([self.f.frame / "git-source-proof.json",
                                        self.f.frame / "git-source-admin.json"]))
        value["artifact_sha256"] = inventory
        value["artifact_seal"] = F.canonical(inventory)
        self.receipt().write_text(json.dumps(value))

    def protected_config(self, include):
        f = self.fixture()
        config = f.gitdir / "config"
        if include:
            included = f.gitdir / "included-config"
            included.write_bytes(b"[core]\ncompression=" + SENTINEL + b"\n")
            config.write_text('[include]\npath="' + str(included) + '"\n')
            paths = [config, included]
        else:
            config.write_bytes(b"[core]\ncompression=" + SENTINEL + b"\n")
            paths = [config]
        return f, F.inventory(paths)

    def no_leak(self, before):
        self.assertEqual(before, F.inventory(before))
        for path in F.tree_files(self.f.frame):
            self.assertNotIn(SENTINEL, F.read(path), str(path))

    def test_bad_numeric_localconfig_not_read_success(self):
        f, before = self.protected_config(False)
        initial = f.collect()
        self.assertEqual(initial, self.verify())
        self.no_leak(before)

    def test_bad_numeric_include_not_read_success(self):
        f, before = self.protected_config(True)
        self.assertEqual(f.collect(), self.verify())
        self.no_leak(before)

    def test_bad_numeric_localconfig_missing_object_raw_failure_no_leak(self):
        f, before = self.protected_config(False)
        (f.gitdir / "objects" / f.revision[:2] / f.revision[2:]).rename(self.path / "missing")
        with self.assertRaises(C.Pending) as raised:
            f.collect()
        self.assertEqual(raised.exception.kind, "object_unavailable")
        row = F.load(self.command())
        self.assertTrue(F.receipt(row["stderr"]))
        self.assertNotEqual(row["exit_code"], 0)
        self.no_leak(before)

    def test_bad_numeric_include_missing_object_raw_failure_no_leak(self):
        f, before = self.protected_config(True)
        (f.gitdir / "objects" / f.revision[:2] / f.revision[2:]).rename(self.path / "missing")
        with self.assertRaises(C.Pending):
            f.collect()
        self.no_leak(before)
        self.assertTrue(F.receipt(F.load(self.command())["stderr"]))

    def test_pure_no_spawn_write_and_same_complete_domain(self):
        f = self.fixture()
        initial = f.collect()
        before = F.inventory(F.tree_files(f.frame))
        active = [True]
        def guard(event, args):
            if active[0] and (event == "subprocess.Popen" or event.startswith("socket.")
                              or event == "open" and args[2] &
                              (os.O_WRONLY | os.O_RDWR | os.O_CREAT | os.O_TRUNC | os.O_APPEND)):
                raise AssertionError("pure revalidation attempted execution/write")
        sys.addaudithook(guard)
        try:
            self.assertEqual(initial, self.verify())
        finally:
            active[0] = False
        self.assertEqual(before, F.inventory(F.tree_files(f.frame)))
        self.assertIn(str(self.receipt()), initial)
        self.assertTrue(any("/views/" in p for p in initial))
        self.assertTrue(any("/commands/" in p for p in initial))

    def test_complete_domain_root_and_subpackage_marker(self):
        f = self.fixture(subpackage=True)
        marker = f.checkout / ".cargo-ok"
        marker.touch()
        initial = f.collect()
        self.assertEqual(initial, self.verify())
        self.assertIn(str(marker), initial)

    def test_receipt_missing_rejected(self):
        self.fixture().collect()
        self.receipt().rename(self.path / "missing")
        with self.assertRaises(OSError):
            self.verify()

    def test_receipt_unknown_field_rejected(self):
        self.fixture().collect()
        self.rewrite(self.receipt(), lambda r: r.update(accepted=True))
        with self.assertRaises(ValueError):
            self.verify()

    def test_receipt_duplicate_key_rejected(self):
        self.fixture().collect()
        raw = self.receipt().read_text()
        self.receipt().write_text('{"status":"collected",' + raw[1:])
        with self.assertRaises(ValueError):
            self.verify()

    def test_receipt_forged_status_rejected(self):
        self.fixture().collect()
        self.rewrite(self.receipt(), lambda r: r.update(status="pending"))
        with self.assertRaises(ValueError):
            self.verify()

    def test_receipt_forged_success_cannot_authenticate_source(self):
        f = self.fixture()
        f.collect()
        f.manifest.write_bytes(b"forged source")
        self.rewrite(self.receipt(), lambda r: r.update(status="collected", pending=None))
        with self.assertRaises(ValueError):
            self.verify()

    def test_receipt_bool_counts_rejected(self):
        self.fixture().collect()
        self.rewrite(self.receipt(), lambda r: r.update(objects=True))
        with self.assertRaises(ValueError):
            self.verify()

    def test_receipt_artifact_seal_rejected(self):
        self.fixture().collect()
        self.rewrite(self.receipt(), lambda r: r.update(artifact_seal="0" * 64))
        with self.assertRaises(ValueError):
            self.verify()

    def test_receipt_artifact_subset_rehashed_rejected(self):
        self.fixture().collect()
        def change(r):
            r["artifact_sha256"].pop(str(self.command()))
            r["artifact_seal"] = F.canonical(r["artifact_sha256"])
        self.rewrite(self.receipt(), change)
        with self.assertRaises(ValueError):
            self.verify()

    def test_receipt_self_cycle_rejected(self):
        self.fixture().collect()
        def change(r):
            r["artifact_sha256"][str(self.receipt())] = F.sha(self.receipt())
            r["artifact_seal"] = F.canonical(r["artifact_sha256"])
        self.rewrite(self.receipt(), change)
        with self.assertRaises(ValueError):
            self.verify()

    def test_command_missing_rejected(self):
        self.fixture().collect()
        self.command().rename(self.path / "missing")
        with self.assertRaises(OSError):
            self.verify()

    def test_command_unknown_field_resealed_rejected(self):
        self.fixture().collect()
        self.rewrite(self.command(), lambda r: r.update(skip=True))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_command_false_success_resealed_rejected(self):
        self.fixture().collect()
        self.rewrite(self.command(), lambda r: r.update(exit_code=128, completed=True))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_command_bool_success_resealed_rejected(self):
        self.fixture().collect()
        self.rewrite(self.command(), lambda r: r.update(completed=1))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_command_other_frame_descriptor_resealed_rejected(self):
        self.fixture().collect()
        path = self.path / "other-frame-stdout"
        path.write_bytes(F.receipt(F.load(self.command())["stdout"]))
        self.rewrite(self.command(), lambda r: r.update(stdout=F.descriptor(path)))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_raw_stdout_modified_even_rehashed_rejected(self):
        self.fixture().collect()
        path = self.command().parent / "stdout"
        path.write_bytes(b"modified raw")
        self.rewrite(self.command(), lambda r: r.update(stdout=F.descriptor(path)))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_raw_stderr_modified_rejected(self):
        self.fixture().collect()
        (self.command().parent / "stderr").write_bytes(b"modified raw stderr")
        with self.assertRaises(ValueError):
            self.verify()

    def test_raw_stderr_missing_rejected(self):
        self.fixture().collect()
        (self.command().parent / "stderr").rename(self.path / "missing")
        with self.assertRaises(OSError):
            self.verify()

    def test_added_artifact_even_resealed_rejected(self):
        self.fixture().collect()
        (self.command().parent / "extra").touch()
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_added_empty_directory_rejected(self):
        self.fixture().collect()
        (self.command().parent / "extra").mkdir()
        with self.assertRaises(ValueError):
            self.verify()

    def test_view_config_changed_even_rehashed_rejected(self):
        f = self.fixture()
        f.collect()
        row = F.load(self.command())
        path = Path(row["cwd"]) / "config"
        path.write_bytes(C.VIEW_CONFIG + b"[include]\npath=/not-read\n")
        self.rewrite(self.receipt(), lambda r: r["views"][f.package["id"]]["files"].update(config=F.descriptor(path)))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_view_head_changed_rejected(self):
        self.fixture().collect()
        (Path(F.load(self.command())["cwd"]) / "HEAD").write_bytes(b"0" * 40 + b"\n")
        with self.assertRaises(ValueError):
            self.verify()

    def test_view_extra_file_resealed_rejected(self):
        self.fixture().collect()
        (Path(F.load(self.command())["cwd"]) / "refs/replace").touch()
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_view_symlink_rejected(self):
        self.fixture().collect()
        path = Path(F.load(self.command())["cwd"]) / "config"
        saved = self.path / "saved-config"
        path.rename(saved)
        path.symlink_to(saved)
        with self.assertRaises(ValueError):
            self.verify()

    def test_command_original_gitdir_not_admitted_resealed(self):
        f = self.fixture()
        f.collect()
        self.rewrite(self.command(), lambda r: r.update(cwd=str(f.gitdir)))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_command_object_store_binding_resealed_rejected(self):
        self.fixture().collect()
        self.rewrite(self.command(), lambda r: r.update(object_directory=str(self.path)))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_command_deadline_mismatch_resealed_rejected(self):
        self.fixture().collect()
        self.rewrite(self.command(), lambda r: r.update(deadline_ns=r["deadline_ns"] + 1))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_admin_missing_rejected(self):
        f = self.fixture()
        f.collect()
        (f.frame / "git-source-admin.json").rename(self.path / "missing")
        with self.assertRaises(OSError):
            self.verify()

    def test_object_extra_file_resealed_rejected(self):
        f = self.fixture()
        f.collect()
        (f.frame / "git-object-proof/objects/extra").write_bytes(b"extra")
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_promisor_store_pending_without_git(self):
        f = self.fixture()
        pack = f.gitdir / "objects/pack"
        pack.mkdir()
        (pack / "pack-fixture.promisor").touch()
        with self.assertRaises(C.Pending) as raised:
            f.collect()
        self.assertEqual(raised.exception.kind, "external_object_store")
        self.assertEqual(list((f.frame / "git-object-proof/commands").iterdir()), [])

    def test_binary_identity_tamper_rejected(self):
        self.fixture().collect()
        def change(r):
            r["binary"]["identity"]["inode"] += 1
        self.rewrite(self.receipt(), change)
        with self.assertRaises(ValueError):
            self.verify()

    def test_unreachable_canonical_object_resealed_rejected(self):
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

    def test_empty_git_domain_is_pure_and_complete(self):
        f = self.fixture()
        f.metadata = {"packages": []}
        f.lock = {}
        initial = f.collect()
        self.assertEqual(initial, self.verify())
        self.assertEqual(len(initial), 3)
        self.assertEqual(F.load(self.receipt())["objects"], 0)

    def test_empty_git_domain_unknown_proof_schema_rejected(self):
        f = self.fixture()
        f.metadata = {"packages": []}
        f.lock = {}
        f.collect()
        self.rewrite(f.frame / "git-source-proof.json", lambda r: r.update(extra=True))
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()

    def test_multiple_package_view_domain_survives_json_sorting(self):
        from .test_git_v2 import GitV2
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

    def test_view_missing_file_rejected(self):
        self.fixture().collect()
        (Path(F.load(self.command())["cwd"]) / "config").rename(self.path / "missing")
        with self.assertRaises(OSError):
            self.verify()

    def test_command_extra_directory_resealed_rejected(self):
        f = self.fixture()
        f.collect()
        (f.frame / "git-object-proof/commands/999").mkdir()
        self.reseal()
        with self.assertRaises(ValueError):
            self.verify()
