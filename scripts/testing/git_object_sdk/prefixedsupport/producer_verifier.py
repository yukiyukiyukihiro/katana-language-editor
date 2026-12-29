"""検証側に渡す入力と期待値。"""

import importlib
import json
from unittest.mock import patch

from .. import msrv_capture_context as C
from .. import msrv_capture_io as IO


def verified_sources(self):
    verifier = importlib.import_module(C.__package__ + ".msrv_join")
    _, _, required = self.registry("required")
    _, _, registry = self.registry("ancillary")
    workspace = self.root / "workspace"
    workspace.mkdir()
    consumer_manifest, consumer_source = workspace / "Cargo.toml", workspace / "main.rs"
    consumer_manifest.write_bytes(b"consumer manifest")
    consumer_source.write_bytes(b"consumer source")
    frozen = {str(p): IO.sha(p) for p in (consumer_manifest, consumer_source)}
    units = []
    for name, source in (("local", None), ("git", "git+https://example.invalid/repo#" + "a" * 40)):
        root = workspace / name if source is None else self.root / name
        root.mkdir()
        for filename in ("Cargo.toml", "lib.rs", "include.rs"):
            path = root / filename
            path.write_bytes(filename.encode())
            frozen[str(path)] = IO.sha(path)
        unit = {"package_id": name, "source": source, "source_seal_sha256": "a" * 64,
                "manifest_path": str(root / "Cargo.toml"), "target": {"src_path": str(root / "lib.rs")}}
        if source is None:
            unit["workspace_root"] = str(workspace)
        units.append(unit)
    consumer = {"package_id": "consumer", "source": None, "workspace_root": str(workspace),
                "root_manifest_path": str(consumer_manifest), "manifest_path": str(consumer_manifest),
                "target": {"src_path": str(consumer_source)}, "source_seal_sha256": "a" * 64}
    plan = {"units": [required], "consumer": consumer,
            "ancillary_catalog": [required, registry, *units, consumer],
            "binding": {"source_seal_sha256": "a" * 64}}
    with patch.object(C, "HOME", self.root), patch.object(C, "REPO", workspace):
        sources, ancillary, observed, checksums = C.plan_source_observations(plan, frozen)
    capture = {"sources": sources, "ancillary_sources": ancillary, "cwd": str(workspace),
               "files_before": {**frozen, **observed}, "files_after": {**frozen, **observed},
               "checksum_observations": {p: {"before": s, "after": s} for p, s in checksums.items()}}
    verifier.sources(plan, capture)
    verifier.ancillary_sources(plan, capture)
    verifier.consumer_sources(plan, capture)
    self.assertEqual(set(sources), {required["package_id"]})
    self.assertEqual(set(ancillary), {registry["package_id"], "local", "git"})
    self.assertEqual(len(checksums), 2)
    return verifier, registry, plan, capture


def verified_checksum(self):
    verifier = importlib.import_module(C.__package__ + ".msrv_join")
    root, archive, unit = self.registry()
    inventory, _ = C.registry_inventory(root, archive, unit["checksum"])
    path = root / ".cargo-checksum.json"
    path.write_text(json.dumps({"package": unit["checksum"], "files": inventory}))
    observed = C.checksum_observation(root)
    files = {str(path): IO.sha(path)}
    capture = {"files_before": files, "files_after": dict(files),
               "checksum_observations": {str(path): {"before": observed, "after": observed}}}
    verifier.checksum_observation(capture, path, unit["checksum"], inventory)
    return verifier, observed, capture, path, unit, inventory
