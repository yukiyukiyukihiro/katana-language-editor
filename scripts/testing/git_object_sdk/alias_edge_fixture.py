from contextlib import contextmanager, ExitStack
import io
import json
import tarfile
from types import SimpleNamespace
from unittest.mock import patch
from . import acceptance as Acceptance, audit, contract
from . import acceptance_sources
from . import msrv_capture as Capture, msrv_capture_context as C
from . import msrv_files as F
from . import msrv_join as J
from .test_git_alias_proof import AliasFixture


class AliasEdgeFixture:
    @contextmanager
    def outer_unit(self):
        """SDK17/resource/consumer/compiler envelopeだけを小さくする。Gitとsealは実処理。"""
        f = AliasFixture(self.scratch())
        f.collect()
        F.dump(f.frame / "metadata.json", f.metadata)
        F.dump(f.frame / "generation.json", {"frame_id": "unit-frame", "run_id": "unit-run"})
        F.dump(f.frame / "freeze.json", {"controller_files": {}})
        F.dump(f.frame / "sdk-pin-selection.json", {})
        F.write(f.frame / "after.toml", ("version = 4\n[[package]]\nname = 'tiny'\nversion = '1.0.0'\nsource = '" + f.package["source"] + "'\n").encode())
        for name in ("generation-attempt-consumed.json", "metadata-generation-started.json", "outer-preflight.json"):
            F.dump(f.frame / name, {"unit": name})
        for name in ("source-paths.sorted.nul", "source.sha256"):
            F.write(f.path / name, b"unit outer source envelope\n")
        for name in ("generated-output-seal.json", "fresh-start.json", "edit-freeze-lease.json", "startup-ready-receipt.json"):
            F.dump(f.path / name, {"unit": name})
        f.rawdir = f.frame / "raw-audit"
        f.rawdir.mkdir()
        F.write(f.rawdir / "stdout", b"")
        F.write(f.rawdir / "stderr", b"")
        f.outer = F.inventory([f.frame / "outer-preflight.json"])
        f.inputs = F.inventory([f.frame / name for name in ("metadata.json", "after.toml")])
        f.guard = SimpleNamespace(expected_paths=lambda frame, root: {"outer-unit": f.frame / "outer-preflight.json"})
        deadline = F.load(f.frame / "git-collector-receipt.json")["deadline_ns"]

        def preflight(frame):
            self.assertEqual(frame, f.frame)
            self.assertEqual(F.inventory(f.outer), f.outer)
            return f.guard, dict(f.outer)

        def bootstrap_files(frame):
            self.assertEqual(frame, f.frame)
            self.assertEqual(F.inventory(f.outer), f.outer)
            return dict(f.outer)

        def input_map(frame, data):
            self.assertEqual(frame, f.frame)
            self.assertEqual(F.inventory(f.inputs), f.inputs)
            return dict(f.inputs)

        with ExitStack() as stack:
            stack.enter_context(patch.object(Acceptance, "check_preflight", side_effect=preflight))
            stack.enter_context(patch.object(Acceptance, "bootstrap_files", side_effect=bootstrap_files))
            stack.enter_context(patch.object(acceptance_sources, "bootstrap_deadline", return_value=deadline))
            stack.enter_context(patch.object(Acceptance, "input_map", side_effect=input_map))
            # 固定17/75/native guardの承認ではなく、名前を限定した外側unit境界。
            stack.enter_context(patch.object(contract, "load_contract", return_value={"id": "unit-contract", "manifest17_after": {}}))
            _, local = Acceptance.check_frame(f.frame)
            F.dump(f.frame / "msrv-source-seal.json", Acceptance.source_seal_value(f.frame, local))
            f.bound = Acceptance.binding(f.frame, local)
            f.plan = {"schema": "kle-sdk-msrv-plan-v1", "binding": f.bound, "units": [],
                      "ancillary_catalog": [{"package_id": f.package["id"], "source": f.package["source"],
                         "manifest_path": str(f.root / "Cargo.toml"), "target": {"src_path": str(f.root / "src/lib.rs")},
                         "source_seal_sha256": f.bound["source_seal_sha256"]}],
                      "host": C.HOST, "target": C.HOST, "contract_id": "unit-contract", "unknown_msrv": ["unit-unknown"],
                      "consumer": {"package_id": "unit-consumer", "workspace_root": str(f.path),
                         "root_manifest_path": str(f.root / "Cargo.toml"), "manifest_path": str(f.root / "Cargo.toml"),
                         "target": {"src_path": str(f.root / "src/lib.rs")}}}
            yield f

    def raw(self, f, *, accepted):
        report = {"schema": "kle-sdk-audit-result-v1", "errors": [], "input_sha256": dict(f.inputs),
                  "target": f.plan["target"], "contract_id": f.plan["contract_id"],
                  "status": "pass" if accepted else "pending", "ok": accepted,
                  "unknown_msrv": [] if accepted else f.plan["unknown_msrv"]}
        F.dump(f.rawdir / "report.json", report)
        raw = {"binding": f.bound, "completed": True, "exit_code": 0 if accepted else 1,
               "argv": ["unit-raw-audit"], "stdout": F.descriptor(f.rawdir / "stdout"),
               "stderr": F.descriptor(f.rawdir / "stderr"), "report": F.descriptor(f.rawdir / "report.json")}
        F.dump(f.rawdir / "receipt.json", raw)
        F.dump(f.frame / "audit.json", report)
        return raw

    def mutate(self, f, kind):
        if kind == "raw":
            f.retire("winit/README.md")
            (f.root / "README.md").symlink_to("../LICENSE")
            return "^alias live identity/raw Git blob mismatch$"
        (f.checkout / "README.md").write_bytes(b"different target bytes")
        return "^pinned Git blob/source or executable mode mismatch$"

    def registry_units(self, f):
        home = f.path / "unit-home"
        root = home / ".cargo/registry/src/unit/tiny-1.0.0"
        root.mkdir(parents=True)
        members = {"Cargo.toml": b"[package]\nname='tiny'\nversion='1.0.0'\n", "lib.rs": b"pub fn tiny() {}\n"}
        archive = home / ".cargo/registry/cache/unit/tiny-1.0.0.crate"
        archive.parent.mkdir(parents=True)
        with tarfile.open(archive, "w:gz") as stream:
            for name, raw in members.items():
                (root / name).write_bytes(raw)
                entry = tarfile.TarInfo("tiny-1.0.0/" + name)
                entry.size = len(raw)
                stream.addfile(entry, io.BytesIO(raw))
        units = [{"package_id": "unit-registry-" + str(i), "name": "tiny", "version": "1.0.0",
                  "source": J.E.REGISTRY, "manifest_path": str(root / "Cargo.toml"),
                  "target": {"src_path": str(root / "lib.rs")}, "checksum": F.sha(archive)} for i in range(75)]
        return home, units, F.inventory([archive, *(root / n for n in members)])

    def assert_capture_mutation(self, f, phase, kind):
        home, units, registry_files = self.registry_units(f)
        f.plan["units"] = units
        F.dump(f.frame / "msrv-plan.json", f.plan)
        self.raw(f, accepted=False)
        frozen = {**Acceptance.complete_freeze(f.frame, f.bound), **registry_files}
        tool_bin = f.path / "unit-toolchain"
        tool_bin.mkdir()
        for name in ("cargo", "rustc"):
            F.write(tool_bin / name, b"outer unit toolchain; never executed\n")
        tools = {name: F.descriptor(tool_bin / name) for name in ("cargo", "rustc")}
        child = f.path / "unit-child"
        child.mkdir()
        session = SimpleNamespace(identity={"unit": "outer guard only"},
            checkpoint=lambda phase: None, freeze=lambda: F.inventory(frozen),
            child_nonce=lambda: "unit-nonce", process_files={}, guard_files={})
        def toolchain(*args):
            if phase == "pre":
                self.mutate(f, kind)
            return tools, {}, {}
        def observe(*args):
            if phase == "post":
                self.mutate(f, kind)
            return {"stdout": F.descriptor(f.rawdir / "stdout")}
        with ExitStack() as stack:
            for owner, name, kwargs in (
                (C, "HOME", {"new": home}),
                (C, "TOOL_BIN", {"new": tool_bin}),
                (C, "consumer_paths", {"return_value": []}),
                (C, "reject_configs", {}),
                (C, "child_environment", {"return_value": ({}, {})}),
                (C, "create_child", {"return_value": {"path": str(child)}}),
                (Capture, "_GuardSession", {"return_value": session}),
                (Capture, "_toolchain", {"side_effect": toolchain}),
                (Capture, "_observe", {"side_effect": observe}),
                (Capture, "_artifact_observations", {"return_value": ({}, set())}),
            ):
                stack.enter_context(patch.object(owner, name, **kwargs))
            reason = ("^alias live identity/raw Git blob mismatch$" if kind == "raw" else
                      "^pinned Git blob/source or executable mode mismatch$")
            with self.assertRaisesRegex(ValueError, reason):
                Capture._capture(f.frame, object())
