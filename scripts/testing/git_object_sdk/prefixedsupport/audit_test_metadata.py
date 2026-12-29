"""MSRV とレジストリの不正なメタデータの検査。"""

import copy
import json

from .. import audit as A
from .. import contract as C
from .. import evidence as E


def f6_metadata_malformed_and_patch_above_msrv_rejected(self, value):
    self.package("gix-object")["rust_version"] = value
    self.seal()
    result = A.run(self.frame, report=f"msrv-{str(value).replace('.', '_')}.json", root=self.root)
    self.assertFalse(result["ok"])


def f6_sparse_malformed_and_patch_above_msrv_rejected(self, value):
    data = copy.deepcopy(self.data)
    item = data["sdk"]["gix-hash"]
    path = self.work / "changed-sparse.jsonl"
    record = E.sparse(C.DATA_DIR / item["sparse"], "gix-hash", item["version"])
    record["rust_version"] = value
    path.write_text(json.dumps(record) + "\n")
    item["sparse"] = str(path)
    with self.assertRaises(ValueError):
        E.registry(data, C.DATA_DIR)


def f6_full_msrv_boundary_forms_pass(self, value):
    self.package("gix-object")["rust_version"] = value
    self.seal()
    self.assertTrue(A.run(self.frame, report=f"boundary-{value}.json", root=self.root)["ok"])
    self.assertEqual(E.msrv(value), "known")


def f6_sparse_boundary_forms_use_the_same_three_component_parser(self, path, value):
    path.write_text(json.dumps({"name": "unit", "vers": "1.0.0", "rust_version": value}) + "\n")
    self.assertEqual(E.msrv(E.sparse(path, "unit", "1.0.0")["rust_version"]), "known")


def f5_duplicate_contract_and_registry_nested_keys_are_not_last_wins(self, raw):
    with self.assertRaisesRegex(ValueError, "duplicate JSON"):
        E.loads(raw)


def f6_unknown_msrv_remains_pending(self):
    self.package("gix-object")["rust_version"] = None
    self.seal()
    result = A.run(self.frame, root=self.root)
    self.assertFalse(result["ok"])
    self.assertEqual(result["status"], "pending")


def f6_sparse_unknown_msrv_is_pending_not_malformed(self):
    data = copy.deepcopy(self.data)
    item = data["sdk"]["gix-hash"]
    record = E.sparse(C.DATA_DIR / item["sparse"], "gix-hash", item["version"])
    record["rust_version"] = None
    path = self.work / "unknown-msrv-sparse.jsonl"
    path.write_text(json.dumps(record) + "\n")
    item["sparse"] = str(path)
    self.assertTrue(any("sparse" in unknown for unknown in E.registry(data, C.DATA_DIR)))
