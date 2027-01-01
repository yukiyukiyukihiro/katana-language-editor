"""レジストリ原本の生成と改変。"""

import io
import json
import tarfile
from unittest.mock import patch

from .. import msrv_capture_context as C
from .. import msrv_capture_io as IO


def registry(self, name="demo"):
    root = self.root / ".cargo/registry/src/index" / (name + "-1.0.0")
    root.mkdir(parents=True)
    contents = {"Cargo.toml": b"manifest", "src/lib.rs": b"source", "nested/.cargo-ok": b"member"}
    for name, value in contents.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(value)
    (root / ".cargo-ok").write_bytes(b"cargo marker")
    archive = self.root / ".cargo/registry/cache/index" / (root.name + ".crate")
    archive.parent.mkdir(parents=True, exist_ok=True)
    with tarfile.open(archive, "w:gz") as stream:
        for name, value in contents.items():
            member = tarfile.TarInfo(root.name + "/" + name)
            member.size = len(value)
            stream.addfile(member, io.BytesIO(value))
    unit = {"package_id": "registry#" + root.name, "name": root.name[:-6], "version": "1.0.0",
            "source": "registry+https://github.com/rust-lang/crates.io-index",
            "manifest_path": str(root / "Cargo.toml"), "checksum": IO.sha(archive),
            "target": {"src_path": str(root / "src/lib.rs")}}
    return root, archive, unit


def checksum_absent_archive_matches(self):
    root, archive, unit = self.registry()
    with patch.object(C, "HOME", self.root):
        sources, files = C.source_observations([unit])
    self.assertEqual(set(sources), {unit["package_id"]})
    self.assertEqual(sources[unit["package_id"]]["archive"]["sha256"], unit["checksum"])
    self.assertEqual(C.checksum_observation(root), {"state": "absent"})
    self.assertNotIn(str(root / ".cargo-checksum.json"), files)
    self.assertEqual(len(sources[unit["package_id"]]["files"]), 3)
    self.assertIn(str(archive), files)


def optional_checksum_present_strict_and_change(self):
    root, archive, unit = self.registry()
    inventory, _ = C.registry_inventory(root, archive, unit["checksum"])
    checksum = root / ".cargo-checksum.json"
    absent = C.checksum_observation(root)
    checksum.write_text(json.dumps({"package": unit["checksum"], "files": inventory}))
    before = C.checksum_observation(root)
    self.assertNotEqual(absent, before)
    self.assertEqual(before["state"], "present")
    self.assertEqual(C.registry_inventory(root, archive, unit["checksum"])[0], inventory)
    checksum.write_text(json.dumps({"package": "b" * 64, "files": inventory}))
    self.assertNotEqual(C.checksum_observation(root), before)
    with self.assertRaises(ValueError):
        C.registry_inventory(root, archive, unit["checksum"])


def extra_extracted_file_rejected(self):
    root, archive, unit = self.registry()
    (root / "extra").write_bytes(b"extra")
    with self.assertRaises(ValueError):
        C.registry_inventory(root, archive, unit["checksum"])


def missing_extracted_file_rejected(self):
    root, archive, unit = self.registry()
    (root / "src/lib.rs").rename(self.root / "moved")
    with self.assertRaises(ValueError):
        C.registry_inventory(root, archive, unit["checksum"])


def source_hash_change_rejected(self):
    root, archive, unit = self.registry()
    (root / "src/lib.rs").write_bytes(b"changed")
    with self.assertRaises(ValueError):
        C.registry_inventory(root, archive, unit["checksum"])


def archive_hash_change_rejected(self):
    root, archive, unit = self.registry()
    archive.write_bytes(b"not the locked archive")
    with self.assertRaises(ValueError):
        C.registry_inventory(root, archive, unit["checksum"])


def checksum_symlink_is_not_absence(self):
    root, _, _ = self.registry()
    (root / ".cargo-checksum.json").symlink_to(root / "missing")
    with self.assertRaises(ValueError):
        C.checksum_observation(root)


def checksum_present_to_absent_and_absent_to_present_are_distinct(self):
    root, archive, unit = self.registry()
    before = C.checksum_observation(root)
    inventory, _ = C.registry_inventory(root, archive, unit["checksum"])
    path = root / ".cargo-checksum.json"
    path.write_text(json.dumps({"package": unit["checksum"], "files": inventory}))
    present = C.checksum_observation(root)
    self.assertNotEqual(before, present)
    path.rename(self.root / "removed-checksum")
    self.assertNotEqual(present, C.checksum_observation(root))
    self.assertEqual(C.checksum_observation(root), before)


def write_invalid(root, archive, kind):
    with tarfile.open(archive, "w:gz") as stream:
        member = tarfile.TarInfo(root.name + ("/../outside" if kind == "traversal" else "/Cargo.toml"))
        member.size = 1
        if kind == "symlink":
            member.type = tarfile.SYMTYPE
            member.linkname = "elsewhere"
        stream.addfile(member, io.BytesIO(b"x"))
        if kind == "duplicate":
            stream.addfile(member, io.BytesIO(b"x"))
