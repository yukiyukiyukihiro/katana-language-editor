from contextlib import contextmanager
from copy import deepcopy
import json
from pathlib import Path
from unittest.mock import patch
from . import acceptance as Acceptance
from . import msrv_capture_context as C
from . import msrv_files as F, msrv_git_alias as A
from . import msrv_join as J
from .test_git_alias_proof import AliasFixture


class AliasJoinFixture:
    def fixture(self):
        f = AliasFixture(self.scratch())
        frozen = f.collect()
        F.dump(f.frame / "metadata.json", f.metadata)
        source = f.package["source"]
        F.write(f.frame / "after.toml", ("version = 4\n[[package]]\nname = 'tiny'\nversion = '1.0.0'\nsource = '" + source + "'\n").encode())
        F.dump(f.frame / "msrv-source-seal.json", {"schema": "unit-frame-envelope-only", "files": frozen})
        f.unit_frame_pins = F.inventory([f.frame / "metadata.json", f.frame / "after.toml", f.frame / "msrv-source-seal.json"])
        unit = {"package_id": f.package["id"], "source": source, "manifest_path": f.package["manifest_path"],
                "target": {"src_path": str(f.root / "src/lib.rs")},
                "source_seal_sha256": F.sha(f.frame / "msrv-source-seal.json")}
        plan = {"units": [], "ancillary_catalog": [unit], "binding": {"source_seal_sha256": unit["source_seal_sha256"]},
                "consumer": {"package_id": "local-consumer"}}
        return f, frozen, plan

    @contextmanager
    def unit_frame_boundary(self, f):
        # 本unitだけ外側resource/SDK17 envelopeを代替する。Git認証経路は実装のまま。
        def check(frame):
            if frame != f.frame or F.inventory(f.unit_frame_pins) != f.unit_frame_pins:
                raise ValueError("unit frame envelope changed")
            return None, {}

        def binding(frame, local):
            check(frame)
            return {"source_seal_sha256": F.sha(frame / "msrv-source-seal.json")}

        with patch.object(Acceptance, "check_frame", side_effect=check), patch.object(Acceptance, "binding", side_effect=binding):
            yield

    def observations(self, f, frozen, plan):
        with self.unit_frame_boundary(f):
            return C.plan_source_observations(plan, frozen, frame=f.frame)

    def capture(self, f, frozen, plan):
        sources, ancillary, files, checksums = self.observations(f, frozen, plan)
        complete = {**frozen, **files}
        return {"sources": sources, "ancillary_sources": ancillary, "files_before": complete,
                "files_after": deepcopy(complete), "checksum_observations": checksums}

    def assert_source_observation_four_tuple_and_v2_git_variant(self):
        f, frozen, plan = self.fixture()
        result = self.observations(f, frozen, plan)
        self.assertIs(type(result), tuple)
        self.assertEqual(len(result), 4)
        sources, ancillary, files, checksums = result
        self.assertEqual((sources, checksums), ({}, {}))
        descriptor = ancillary[f.package["id"]]
        self.assertEqual(set(descriptor), set("schema root manifest_path targets checksum_file source_seal_sha256 files checkout_root revision package_path proof_sha256 admin_sha256".split()))
        self.assertEqual(descriptor["schema"], A.SOURCE)
        self.assertEqual(descriptor["proof_sha256"], F.sha(f.frame / "git-source-proof.json"))
        self.assertEqual(descriptor["admin_sha256"], F.sha(f.frame / "git-source-admin.json"))
        self.assertEqual(descriptor["targets"], [str(f.root / "src/lib.rs")])
        self.assertIn(str(f.checkout / "README.md"), files)
        self.assertNotIn(str(f.root / "README.md"), files)
        self.assertEqual(descriptor["files"], {Path(p).relative_to(f.root).as_posix(): h for p, h in files.items() if Path(p).is_relative_to(f.root)})
        capture = self.capture(f, frozen, plan)
        with self.unit_frame_boundary(f):
            J.ancillary_sources(plan, capture, frame=f.frame)

    def assert_package_root_is_not_checkout_and_external_files_have_no_parent_keys(self):
        f, frozen, plan = self.fixture()
        _, ancillary, files, _ = self.observations(f, frozen, plan)
        value = ancillary[f.package["id"]]
        self.assertNotEqual(value["root"], value["checkout_root"])
        self.assertEqual(value["package_path"], "winit")
        self.assertTrue(all(".." not in Path(p).parts and not Path(p).is_absolute() for p in value["files"]))
        self.assertIn(str(f.checkout / "LICENSE"), files)
        with self.unit_frame_boundary(f):
            with self.assertRaisesRegex(ValueError, "metadata/package root"):
                A.package_projection(f.frame, f.package["id"], f.checkout, frozen)

    def assert_frozen_files(self, manifest, source, frozen):
        plan = {"units": [], "ancillary_catalog": [{"package_id": "git-tiny", "source": "git+https://example.invalid/tiny#" + "a" * 40,
                "manifest_path": str(manifest), "target": {"src_path": str(source)}, "source_seal_sha256": "b" * 64}],
                "binding": {"source_seal_sha256": "b" * 64}}
        result = C.plan_source_observations(plan, frozen)
        self.assertEqual(len(result), 4)
        self.assertEqual(result[2], frozen)
        self.assertEqual(set(result[1]["git-tiny"]), set("root manifest_path targets checksum_file source_seal_sha256 files".split()))

    def assert_missing_artifact(self, missing):
        f, frozen, plan = self.fixture()
        if missing == "alias_record":
            f.change_json("git-source-admin.json", lambda r: r["aliases"].pop("winit/README.md"))
            frozen.update(F.inventory([f.frame / "git-source-admin.json", f.frame / "git-collector-receipt.json"]))
            pattern = "alias admin/source"
        else:
            filename = {"target": f.checkout / "README.md", "proof": f.frame / "git-source-proof.json", "admin": f.frame / "git-source-admin.json"}[missing]
            frozen.pop(str(filename))
            pattern = "missing from parent freeze"
        with self.assertRaisesRegex(ValueError, pattern):
            self.observations(f, frozen, plan)

    def assert_rederived_proof(self, case):
        f, frozen, plan = self.fixture()
        capture = self.capture(f, frozen, plan)
        if case == "target_and_seals":
            target = f.checkout / "README.md"
            target.write_bytes(b"changed yet fully resealed")
            checksum = F.sha(target)
            capture["files_before"][str(target)] = checksum
            capture["files_after"][str(target)] = checksum
            f.change_json("git-source-admin.json", lambda r: r["files"][str(target)].update(sha256=checksum, size=target.stat().st_size))
            for p in (f.frame / "git-source-admin.json", f.frame / "git-collector-receipt.json"):
                capture["files_before"][str(p)] = capture["files_after"][str(p)] = F.sha(p)
            capture["ancillary_sources"][f.package["id"]]["admin_sha256"] = F.sha(f.frame / "git-source-admin.json")
        else:
            capture["ancillary_sources"][f.package["id"]][case] = True
        with self.unit_frame_boundary(f):
            with self.assertRaisesRegex(ValueError, "blob/source|independent v2 Git descriptor"):
                J.ancillary_sources(plan, capture, frame=f.frame)

    def assert_rechecked(self, mutation, phase):
        f, frozen, plan = self.fixture()
        capture = self.capture(f, frozen, plan)
        if mutation == "raw":
            f.retire("winit/README.md")
            (f.root / "README.md").symlink_to("../LICENSE")
        else:
            (f.checkout / "README.md").write_bytes(b"changed")
        if phase in ("pre", "post"):
            with self.assertRaisesRegex(ValueError, "alias live|blob/source"):
                self.observations(f, frozen, plan)
        else:
            with self.unit_frame_boundary(f):
                with self.assertRaisesRegex(ValueError, "alias live|blob/source"):
                    J.ancillary_sources(plan, capture, frame=f.frame)
