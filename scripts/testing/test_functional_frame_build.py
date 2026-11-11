"""Structural tests only: no Cargo execution or fake-binary E2E success."""

import copy
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest

from functional_frame_build import PACKAGES, artifact_paths, identity, package_ids, verify_snapshots


def encoded(value):
    return json.dumps(value).encode()


def messages(items):
    return b"\n".join(encoded(item) for item in items)


class BuildBindingTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.target = self.root / "target"
        (self.target / "debug").mkdir(parents=True)
        self.ids = {name: f"path+file:///{name}#0.1.0" for name in PACKAGES}
        self.packages = []
        self.artifacts = []
        for name, directory in PACKAGES.items():
            manifest = self.root / directory / "Cargo.toml"
            target = {"name": name, "kind": ["bin"],
                      "src_path": str(manifest.parent / "src/main.rs")}
            self.packages.append({"name": name, "id": self.ids[name],
                                  "manifest_path": str(manifest), "targets": [target]})
            binary = self.target / "debug" / (name + (".exe" if os.name == "nt" else ""))
            binary.write_bytes(name.encode())
            binary.chmod(0o755)
            self.artifacts.append({"reason": "compiler-artifact", "package_id": self.ids[name],
                                   "manifest_path": str(manifest), "target": copy.deepcopy(target),
                                   "profile": {"test": False}, "executable": str(binary), "fresh": False})
        self.metadata = {"packages": self.packages, "workspace_members": list(self.ids.values())}
        self.finished = {"reason": "build-finished", "success": True}

    def parse(self, artifacts=None, finished=None):
        return artifact_paths(messages((self.artifacts if artifacts is None else artifacts)
                                       + ([self.finished] if finished is None else finished)),
                              self.ids, self.target, self.root)

    def test_valid_metadata_and_artifacts_are_bound(self):
        self.assertEqual(package_ids(encoded(self.metadata), self.root), self.ids)
        paths, snapshots = self.parse()
        self.assertEqual(set(paths), set(PACKAGES))
        verify_snapshots(snapshots)
        for artifact in self.artifacts:
            name = artifact["target"]["name"]
            one_path, one_snapshot = artifact_paths(messages([artifact, self.finished]),
                                                     {name: self.ids[name]}, self.target, self.root)
            self.assertEqual(one_path[name], paths[name])
            verify_snapshots(one_snapshot)
        info = next(iter(paths.values())).stat()
        fields = {name: getattr(info, name) for name in
                  ("st_dev", "st_ino", "st_mode", "st_size", "st_mtime_ns", "st_ctime_ns")}
        self.assertEqual(identity(info), identity(SimpleNamespace(**fields, st_atime_ns=0)))

    def test_metadata_rejects_wrong_package_membership_and_target(self):
        for mutation in ("package", "manifest", "source", "member", "duplicate"):
            with self.subTest(case=mutation):
                value = copy.deepcopy(self.metadata)
                package = value["packages"][0]
                if mutation == "package":
                    package["id"] = "unrelated"
                elif mutation == "manifest":
                    package["manifest_path"] += ".other"
                elif mutation == "source":
                    package["targets"][0]["src_path"] += ".other"
                elif mutation == "member":
                    value["workspace_members"].remove(package["id"])
                else:
                    value["packages"].append(copy.deepcopy(package))
                with self.assertRaises(ValueError):
                    package_ids(encoded(value), self.root)

    def test_artifacts_reject_wrong_fields_and_arbitrary_binary(self):
        for case in ("package", "manifest", "source", "test", "kind", "true", "other"):
            items = copy.deepcopy(self.artifacts)
            item = items[0]
            if case == "package":
                item["package_id"] = "unrelated"
            elif case == "manifest":
                item["manifest_path"] += ".other"
            elif case == "source":
                item["target"]["src_path"] += ".other"
            elif case == "test":
                item["profile"]["test"] = True
            elif case == "kind":
                item["target"]["kind"] = ["lib"]
            elif case == "true":
                item["executable"] = "/usr/bin/true"
            else:
                item["executable"] += ".other"
            with self.subTest(case=case), self.assertRaises(ValueError):
                self.parse(items)

    def test_duplicate_missing_failed_and_trailing_messages_are_rejected(self):
        for case in ("duplicate", "missing", "unfinished", "failed", "trailing"):
            with self.subTest(case=case):
                items, end = self.artifacts, [self.finished]
                if case == "duplicate":
                    items = items + [items[0]]
                elif case == "missing":
                    items = items[:1]
                elif case == "unfinished":
                    end = []
                elif case == "failed":
                    end = [{"reason": "build-finished", "success": False}]
                else:
                    end = [self.finished, self.finished]
                with self.assertRaises(ValueError):
                    self.parse(items, end)
        with self.assertRaises(ValueError):
            artifact_paths(b'{"reason":"x","reason":"y"}', self.ids, self.target, self.root)

    def test_fresh_or_missing_fresh_artifacts_are_rejected(self):
        for case in ("fresh", "missing"):
            items = copy.deepcopy(self.artifacts)
            if case == "fresh":
                items[0]["fresh"] = True
            else:
                del items[0]["fresh"]
            with self.subTest(case=case), self.assertRaises(ValueError):
                self.parse(items)

    def test_binary_replacement_and_content_change_are_rejected(self):
        paths, snapshots = self.parse()
        binary = paths["kle-storybook"]
        binary.write_bytes(b"changed")
        with self.assertRaises(ValueError):
            verify_snapshots(snapshots)
        binary.write_bytes(b"kle-storybook")
        _, snapshots = self.parse()
        replacement = self.target / "debug" / "replacement"
        replacement.write_bytes(binary.read_bytes())
        replacement.chmod(0o755)
        self.assertNotEqual(binary.stat().st_ino, replacement.stat().st_ino)
        os.replace(replacement, binary)
        with self.assertRaises(ValueError):
            verify_snapshots(snapshots)

    def test_nonregular_artifact_is_rejected(self):
        binary = Path(self.artifacts[0]["executable"])
        binary.unlink()
        binary.mkdir()
        with self.assertRaises(ValueError):
            self.parse()

    def test_old_cli_binary_arguments_are_rejected_before_build(self):
        driver = Path(__file__).resolve().with_name("functional_frame_intake_e2e.py")
        result = subprocess.run(
            [sys.executable, "-B", str(driver), "--storybook", "/usr/bin/true",
             "--verifier", "/usr/bin/true", "--target-dir", str(self.target),
             "--output", str(self.root / "output")],
            env={**os.environ, "PATH": "", "PYTHONDONTWRITEBYTECODE": "1"},
            capture_output=True, check=False,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse((self.root / "output").exists())


if __name__ == "__main__":
    unittest.main()
