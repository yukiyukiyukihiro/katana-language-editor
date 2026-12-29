"""許可されない機能と重複識別子の検査。"""

import copy
import json

from .. import audit as A
from .. import evidence as E


def f2_root_sha1_but_resolved_sha256_rejected(self):
    self.node("gix-hash")["features"].append("sha256")
    self.seal()
    self.reject("feature/backend")


def f2_other_path_resolved_sha256_with_sha2_edge_rejected(self):
    self.node("gix-hash")["features"].append("sha256")
    destination = self.package("sha2")
    self.node("gix-hash")["deps"].append({"name": "sha2", "pkg": destination["id"], "dep_kinds": [{"kind": None}]})
    self.package("gix-hash")["dependencies"].append({"name": "sha2", "req": "^0.11.0", "kind": None, "optional": True})
    for records in (self.before, self.after):
        next(item for item in records if item["name"] == "gix-hash")["dependencies"].append("sha2 0.11.0")
    self.seal()
    self.reject("feature/backend")


def f2_sirocco_backend_union_rejected(self):
    self.node("gix-zlib")["features"].append("sirocco")
    self.seal()
    self.reject("feature/backend")


def f2_pack_generate_streaming_cache_rejected(self, feature):
    node = self.node("gix-pack")
    node["features"] = ["sha1", feature]
    self.seal()
    result = A.run(self.frame, report=f"feature-{feature}.json", root=self.root)
    self.assertFalse(result["ok"])


def f2_signature_command_feature_rejected(self):
    self.node("gix-object")["features"].append("signature")
    self.seal()
    self.reject("feature/backend")


def f2_empty_hash_default_feature_is_not_blanket_denied(self):
    self.node("gix-hash")["features"].append("default")
    self.seal()
    self.assertTrue(A.run(self.frame, root=self.root)["ok"])


def f2_backend_checksum_disable_feature_rejected(self):
    self.node("zlib-rs")["features"].append("__internal-fuzz-disable-checksum")
    self.seal()
    self.reject("zlib-rs backend")


def f2_backend_required_allocator_features_are_preserved(self):
    self.assertEqual(set(self.node("zlib-rs")["features"]), {"default", "std", "rust-allocator", "c-allocator"})
    self.assertTrue(A.run(self.frame, root=self.root)["ok"])


def f1_arbitrary_migrated_record_field_rejected(self):
    next(item for item in self.after if item["name"] == "gix-odb")["unreviewed"] = "field"
    self.seal()
    self.reject("unexpected SDK lock record field")


def f5_duplicate_metadata_package_id_both_orders_rejected(self, first):
    bad = copy.deepcopy(self.package("gix-object"))
    bad["rust_version"] = "1.99"
    self.metadata["packages"].insert(0 if first else len(self.metadata["packages"]), bad)
    self.seal()
    result = A.run(self.frame, report=f"duplicate-package-{first}.json", root=self.root)
    self.assertFalse(result["ok"])
    self.metadata["packages"].remove(bad)


def f5_duplicate_node_id_rejected(self, first):
    bad = copy.deepcopy(self.node("gix-object"))
    bad["features"] = ["sha256"]
    self.metadata["resolve"]["nodes"].insert(0 if first else len(self.metadata["resolve"]["nodes"]), bad)
    self.seal()
    result = A.run(self.frame, report=f"duplicate-node-{first}.json", root=self.root)
    self.assertFalse(result["ok"])
    self.metadata["resolve"]["nodes"].remove(bad)


def f5_duplicate_receipt_key_same_or_conflicting_both_orders(self, raw):
    with self.assertRaisesRegex(ValueError, "duplicate JSON"):
        E.loads(raw)


def f5_raw_duplicate_receipt_rejected_by_disk_entry(self):
    path = self.frame / "baseline.json"
    path.write_text(path.read_text().rstrip()[:-1] + ',"lock_sha256":null}')
    self.reject("duplicate JSON")


def f5_raw_duplicate_metadata_resolve_rejected(self):
    path = self.frame / "metadata.json"
    path.write_text(path.read_text().rstrip()[:-1] + ',"resolve":null}')
    self.change_json("generation.json", lambda v: v.update(metadata_sha256=E.sha(path)))
    self.reject("duplicate JSON")


def f5_duplicate_sparse_record_rejected(self):
    path = self.work / "sparse.jsonl"
    item = {"name": "unit", "vers": "1.0.0"}
    path.write_text(json.dumps(item) + "\n" + json.dumps(item) + "\n")
    with self.assertRaisesRegex(ValueError, "duplicate sparse"):
        E.sparse(path, "unit", "1.0.0")


def f5_sparse_duplicate_json_key_rejected(self):
    path = self.work / "sparse.jsonl"
    path.write_text('{"name":"unit","vers":"1.0.0","yanked":true,"yanked":false}\n')
    with self.assertRaisesRegex(ValueError, "duplicate JSON"):
        E.sparse(path, "unit", "1.0.0")
