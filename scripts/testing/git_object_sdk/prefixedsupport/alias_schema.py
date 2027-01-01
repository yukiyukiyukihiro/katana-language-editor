"""保存形式とバージョンの検査。"""

from copy import deepcopy
import hashlib
import json
from pathlib import Path, PurePosixPath
import tempfile

from .. import msrv_files as F, msrv_git as G, msrv_git_alias as A


def portable_fixture_write(path, raw):
    # 所有temp内のfixture生成だけをportableにし、本番strict writerは変更しない。
    F.safe(path.parent, directory=True)
    with path.open("xb") as stream:
        stream.write(raw)
    return F.descriptor(path)


def valid_alias():
    raw = b"../README.md"
    info = {k: 1 for k in "device inode size mtime_ns ctime_ns mode".split()}
    return {"blob_oid": A.blob_oid(raw), "raw_hex": raw.hex(),
            "raw_sha256": hashlib.sha256(raw).hexdigest(), "identity": info,
            "target": {"relative": "README.md", "kind": "file", "mode": "100644", "oid": "a" * 40,
                       "identity": deepcopy(info)}}


def accepted_object(self, frame, area, raw, kind):
    oid = hashlib.sha1(raw).hexdigest()
    descriptor = portable_fixture_write(area / oid, raw)
    record = {"revision": oid, "package_path": ".", "objects": {oid: descriptor}}
    A.shape(record, "revision package_path objects")
    self.assertEqual(G.object_bytes(oid, record["objects"], kind), b"")
    G.validate_objects(frame, record["objects"])
    with self.assertRaisesRegex(ValueError, "schema"):
        A.shape({**record, "admitted": True}, "revision package_path objects")


def invalid_field(self, original, location, change):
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


def blob_hash(self):
    value = valid_alias()
    raw = bytes.fromhex(value["raw_hex"])
    self.assertEqual(value["blob_oid"], hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest())
    self.assertEqual(len(raw), 12)
    self.assertEqual(A.alias_schema(value), value)
    value["raw_sha256"] = hashlib.sha256(b"readme\n").hexdigest()
    with self.assertRaisesRegex(ValueError, "raw/blob"):
        A.alias_schema(value)


def parent_check(self, prefix):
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


def canonical(self, source):
    value = valid_alias()
    compact = json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
    pretty = (json.dumps(value, sort_keys=True, indent=2) + "\n").encode()
    self.assertNotEqual(hashlib.sha256(compact).hexdigest(), hashlib.sha256(pretty).hexdigest())
    self.assertEqual(F.canonical(F.decode(compact)), F.canonical(F.decode(pretty)))
    self.assertEqual(A.alias_schema(F.decode(pretty)), value)
    info = A.identity(Path(source).stat())
    A.identity_schema(F.decode(json.dumps(info)))
    self.assertEqual(set(info), {"device", "inode", "size", "mtime_ns", "ctime_ns", "mode"})
    self.assertNotEqual(A.PROOF, "kle-sdk-git-objects-v1")
    self.assertNotEqual(A.ADMIN, "kle-sdk-git-admin-v1")


def version_rejection(self, proof_schema, admin_schema):
    with tempfile.TemporaryDirectory() as directory:
        frame = Path(directory)
        portable_fixture_write(frame / "git-source-proof.json", json.dumps(
            {"schema": proof_schema, "packages": {}}, sort_keys=True, indent=2, allow_nan=False).encode() + b"\n")
        portable_fixture_write(frame / "git-source-admin.json", json.dumps(
            {"schema": admin_schema, "packages": {}}, sort_keys=True, indent=2, allow_nan=False).encode() + b"\n")
        with self.assertRaisesRegex(ValueError, "v2 Git proof/admin"):
            A.source_map_v2(frame, {"packages": []}, {})


def invalid_object(self, frame, area, raw):
    oid = hashlib.sha1(raw).hexdigest()
    descriptor = portable_fixture_write(area / oid, raw)
    with self.assertRaises(ValueError):
        G.validate_objects(frame, {oid: descriptor})


def invalid_rows(self):
    with self.assertRaises(ValueError):
        G.object_bytes("not-an-oid", {}, "tree")
    row = b"120000 link\0" + b"x" * 20
    self.assertEqual(A.parse_rows(row), {b"link": (b"120000", b"x".hex() * 20)})
    with self.assertRaises(ValueError):
        G.parse_rows(row)


def tree_role(self, role):
    value = {".": {"oid": "a" * 40, "role": role}}
    if role in ("complete", "ancestor"):
        A.trees_schema(value)
    else:
        with self.assertRaisesRegex(ValueError, "role"):
            A.trees_schema(value)
