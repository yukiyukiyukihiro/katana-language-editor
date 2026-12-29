"""付帯ソースと実ファイルの照合。"""

import copy
from unittest.mock import patch

from .. import msrv_capture_context as C
from .. import msrv_capture_io as IO


def ancillary_registry_separate_before_after_and_required_unchanged(self):
    _, _, required = self.registry("required")
    extra_root, _, extra = self.registry("ancillary")
    plan = {"units": [required], "consumer": {"package_id": "consumer"},
            "ancillary_catalog": [required, extra], "binding": {"source_seal_sha256": "a" * 64}}
    with patch.object(C, "HOME", self.root):
        first = C.plan_source_observations(plan, {})
        second = C.plan_source_observations(plan, {})
        self.assertEqual(first, second)
        self.assertEqual(set(first[0]), {required["package_id"]})
        self.assertEqual(set(first[1]), {extra["package_id"]})
        self.assertEqual(len(first[3]), 2)
        self.assertIn(str(extra_root / "src/lib.rs"), first[2])
        self.assertEqual(first[1][extra["package_id"]]["targets"], [extra["target"]["src_path"]])
        (extra_root / "src/lib.rs").write_bytes(b"mutation")
        with self.assertRaises(ValueError):
            C.plan_source_observations(plan, {})


def ancillary_local_requires_full_freeze_and_correct_seal(self):
    root = self.root / "workspace"
    root.mkdir()
    manifest, source = root / "Cargo.toml", root / "lib.rs"
    manifest.write_bytes(b"manifest")
    source.write_bytes(b"source")
    unit = {"package_id": "local", "source": None, "workspace_root": str(root),
            "source_seal_sha256": "a" * 64, "manifest_path": str(manifest),
            "target": {"src_path": str(source)}}
    plan = {"units": [], "consumer": {"package_id": "consumer"}, "ancillary_catalog": [unit],
            "binding": {"source_seal_sha256": "a" * 64}}
    frozen = {str(p): IO.sha(p) for p in (manifest, source)}
    with patch.object(C, "REPO", root):
        result = C.plan_source_observations(plan, frozen)
        self.assertEqual(result[0], {})
        self.assertEqual(result[1]["local"]["checksum_file"], None)
        self.assertNotIn("archive", result[1]["local"])
        self.assertEqual(result[2], frozen)
        with self.assertRaises(ValueError):
            C.plan_source_observations(plan, {})
        unit["source_seal_sha256"] = "b" * 64
        with self.assertRaises(ValueError):
            C.plan_source_observations(plan, frozen)


def git_inventory_walk_error_is_rejected(self):
    root = self.root / "git-package"
    root.mkdir()
    error = PermissionError("synthetic git walk denial")
    def failing_walk(*args, **kwargs):
        kwargs["onerror"](error)
        return iter(())
    with patch.object(C.os, "walk", side_effect=failing_walk):
        with self.assertRaisesRegex(PermissionError, "synthetic git walk denial"):
            C.git_inventory(root, {})


def git_catalog(self):
    root = self.root / "git-package"
    root.mkdir()
    for name in ("Cargo.toml", "lib.rs", "included.rs"):
        (root / name).write_text(name)
    (root / ".git").mkdir()
    (root / ".git" / "administration").write_bytes(b"not source")
    frozen = {str(p): IO.sha(p) for p in root.iterdir() if p.is_file()}
    unit = {"package_id": "git+https://example.invalid/repo#" + "a" * 40,
            "source": "git+https://example.invalid/repo?rev=abc#" + "a" * 40,
            "source_seal_sha256": "a" * 64, "manifest_path": str(root / "Cargo.toml"),
            "target": {"src_path": str(root / "lib.rs")}}
    plan = {"units": [], "consumer": {"package_id": "consumer"}, "ancillary_catalog": [unit],
            "binding": {"source_seal_sha256": "a" * 64}}
    result = C.plan_source_observations(plan, frozen)
    self.assertEqual(set(result[1]), {unit["package_id"]})
    descriptor = result[1][unit["package_id"]]
    self.assertEqual(set(descriptor["files"]), {"Cargo.toml", "lib.rs", "included.rs"})
    self.assertNotIn("archive", descriptor)
    self.assertEqual(result[3], {})
    self.assertEqual(result[2], frozen)
    self.assertEqual(C.plan_source_observations(plan, frozen), result)
    return root, frozen, plan


def changed_catalog(self, root, frozen, plan, change):
    bad = copy.deepcopy(plan)
    altered = dict(frozen)
    if change == "wrong_revision":
        bad["ancillary_catalog"][0]["source"] = "git+https://example.invalid/repo#short"
    elif change == "wrong_seal":
        bad["ancillary_catalog"][0]["source_seal_sha256"] = "b" * 64
    elif change == "missing_freeze":
        altered.pop(str(root / "included.rs"))
    elif change == "sourcehash":
        altered[str(root / "included.rs")] = "b" * 64
    elif change == "extra":
        (root / "extra").write_bytes(b"extra")
    elif change == "missing":
        (root / "included.rs").rename(self.root / "removed-source")
    else:
        (root / "link").symlink_to(self.root / "removed-source")
    return bad, altered


def catalog_additional_required_target_source_must_be_in_archive(self):
    root, _, unit = self.registry()
    bad = copy.deepcopy(unit)
    bad["target"]["src_path"] = str(self.root / "outside.rs")
    (self.root / "outside.rs").write_bytes(b"outside")
    plan = {"units": [unit], "consumer": {"package_id": "consumer"},
            "ancillary_catalog": [bad], "binding": {"source_seal_sha256": "a" * 64}}
    with patch.object(C, "HOME", self.root), self.assertRaises(ValueError):
        C.plan_source_observations(plan, {})
