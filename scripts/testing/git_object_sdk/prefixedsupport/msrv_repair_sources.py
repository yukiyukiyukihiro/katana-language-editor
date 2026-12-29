"""アーカイブの照合、物理的欠落と保存グラフの導出。"""

from copy import deepcopy
from pathlib import Path

from .. import test_msrv_verifier as old
from ..test_msrv_verifier import E, G, P
from .msrv_fixtures import load_saved_graph, runtime_directory, save_relocation_evidence
from .msrv_repair_inputs import add_ancillary, checksum_state


def absent(self, source):
    file = source / ".cargo-checksum.json"
    file.unlink()
    for phase in ("files_before", "files_after"):
        del self.f.capture[phase][str(file)]
    checksum_state(self.f, source, present=False)
    return file


def required_checksum_physical_absence_positive(self):
    source = Path(self.f.plan["units"][0]["manifest_path"]).parent
    self.absent(source)
    self.accepted()


def ancillary_checksum_physical_absence_positive(self):
    units = add_ancillary(self.f)
    self.absent(Path(units[0]["manifest_path"]).parent)
    self.accepted()


def checksum_absence_not_synthesized(self):
    source = Path(self.f.plan["units"][0]["manifest_path"]).parent
    file = self.absent(source)
    self.accepted()
    self.assertFalse(file.exists())
    self.assertFalse(file.is_symlink())


def checksum_absent_to_present_negative(self):
    source = Path(self.f.plan["units"][0]["manifest_path"]).parent
    file = self.absent(source)
    file.write_text("{}")
    self.pending()


def checksum_present_to_absent_negative(self):
    source = Path(self.f.plan["units"][0]["manifest_path"]).parent
    file = source / ".cargo-checksum.json"
    file.unlink()
    for phase in ("files_before", "files_after"):
        del self.f.capture[phase][str(file)]
    self.pending()


def checksum_mismatching_beforeafter_negative(self):
    record = next(iter(self.f.capture["checksum_observations"].values()))
    record["before"] = {"state": "absent"}
    self.pending()


def checksum_absence_dangling_symlink_negative(self):
    source = Path(self.f.plan["units"][0]["manifest_path"]).parent
    file = self.absent(source)
    file.symlink_to(source / "does-not-exist")
    self.pending()


def checksum_missing_observation_negative(self):
    self.f.capture["checksum_observations"] = {}
    self.pending()


def checksum_extra_observation_negative(self):
    self.f.capture["checksum_observations"][str(self.f.root / "extra")] = {"before": {"state": "absent"}, "after": {"state": "absent"}}
    self.pending()


def absent_checksum_still_requires_archive_and_all_source_hashes(self):
    source = Path(self.f.plan["units"][0]["manifest_path"]).parent
    self.absent(source)
    file = source / "src/lib.rs"
    file.write_bytes(b"mutated archive source")
    for phase in ("files_before", "files_after"):
        self.f.capture[phase][str(file)] = E.sha(file)
    self.pending()


def ancillary_absent_checksum_still_requires_full_archive(self):
    units = add_ancillary(self.f)
    source = Path(units[0]["manifest_path"]).parent
    self.absent(source)
    file = source / "extra-unpublished.rs"
    file.write_bytes(b"extra source")
    for phase in ("files_before", "files_after"):
        self.f.capture[phase][str(file)] = E.sha(file)
    self.pending()


def real_saved_graph_required75_none11_unchanged(self):
    runtime = runtime_directory(old.REPO)
    saved = load_saved_graph(old.REPO, runtime)
    evidence = save_relocation_evidence(saved, runtime)
    self.assertTrue(evidence.is_file())
    inputs = [old.RESOURCES / name for name in ("metadata.json", "metadata-full.json", "after.toml", "target-cfg.txt")]
    before = {str(p): E.sha(p) for p in inputs}
    from .. import contract
    binding = {field: "b" * 64 if field.endswith("sha256") else field for field in P.BINDING}
    plan = P.build(saved["metadata_full"], saved["metadata"], saved["lock"],
                   contract.load_contract(), P.NATIVE, saved["target_cfg"], binding)
    self.assertEqual(len({u["package_id"] for u in plan["units"]}), 75)
    self.assertEqual(len(plan["unknown_msrv"]), 11)
    self.assertEqual(next(u for u in plan["units"] if u["name"] == "smallvec")["features"],
                     ["const_generics", "const_new", "serde", "union", "write"])
    self.assertEqual(len({u["package_id"] for u in plan["units"] if "proc-macro" in u["target"]["kind"]}), 5)
    self.assertTrue(any(u["target"]["kind"] == ["custom-build"] and u["package_id"] not in
                        {r["package_id"] for r in plan["units"]} for u in plan["ancillary_catalog"]))
    self.assertTrue(all(not u["test"] for u in plan["ancillary_catalog"]
                        if u["package_id"] not in plan["consumer"]["workspace_members"]))
    self.assertEqual(before, {str(p): E.sha(p) for p in inputs})
    self.assertTrue(saved["reverse_equal"])
    self.assertEqual({item.split("#", 1)[1] for item in saved["workspace_local_ids_before"]},
                     {item.split("#", 1)[1] for item in saved["workspace_local_ids_after"]})


def saved_graph_catalog_separate_from_required(self):
    metadata, lock, binding = old.PlanTests().fixture()
    plan = P.build(metadata, metadata, lock, {"id": "finite", "sdk": {"sdk": {}}}, P.NATIVE,
                   E.read_json(old.RESOURCES / "capture-fixture.json")["native_cfg"], binding)
    self.assertEqual({u["name"] for u in plan["units"]}, {"sdk", "new-conditional"})
    self.assertEqual(len(plan["unknown_msrv"]), 2)
    self.assertTrue(any(u["name"] == "katana-parity-check" and u["test"] for u in plan["ancillary_catalog"]))
    self.assertTrue(all("test" not in u for u in plan["units"]))
    changed = deepcopy(plan)
    changed["ancillary_catalog"].pop()
    self.assertNotEqual(G.canonical_sha(plan), G.canonical_sha(changed))
