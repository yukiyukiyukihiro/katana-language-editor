"""固定SDKの負例と対になる、files だけが欠けたチェックサムを検査する。"""

import hashlib
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

from git_object_sdk.msrv_capture_context import registry_inventory


class RegistryChecksumContract(unittest.TestCase):
    def test_missing_files_key_rejected_with_intact_package(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory).resolve()
            root = base / "sample-1.0.0"
            root.mkdir()
            manifest = root / "Cargo.toml"
            manifest.write_bytes(b'[package]\nname = "sample"\nversion = "1.0.0"\n')
            archive = base / "sample-1.0.0.crate"
            with tarfile.open(archive, "w:gz") as stream:
                stream.add(manifest, arcname=f"{root.name}/Cargo.toml")

            digest = hashlib.sha256(archive.read_bytes()).hexdigest()
            files = {"Cargo.toml": hashlib.sha256(manifest.read_bytes()).hexdigest()}
            checksum = root / ".cargo-checksum.json"
            complete = {"files": files, "package": digest}
            checksum.write_text(json.dumps(complete), encoding="utf-8")
            self.assertEqual(registry_inventory(root, archive, digest)[0], files)

            checksum.write_text(json.dumps({"package": digest}), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "optional checksum JSON mismatches archive/lock"):
                registry_inventory(root, archive, digest)

            checksum.write_text(json.dumps(complete), encoding="utf-8")
            self.assertEqual(registry_inventory(root, archive, digest)[0], files)
