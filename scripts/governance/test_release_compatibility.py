"""初版の公開範囲と Cargo 報告の判定を個別に固定する。"""

from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/release"))
from compatibility_graph import ADAPTER, CORE, EGUI, release_roots
from release_compatibility import known_warning, report_id


SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
KUC = "katana-ui-core"
HOST = "kle-storybook-host"
OUTPUT = """warning: the following packages contain code that will be rejected by a future version of Rust: block v0.1.6
note: this report can be shown with `cargo report future-incompatibilities --id 17`
"""
REPORT = """The package `block v0.1.6` currently triggers the following future incompatibility lints:
> warning: static of uninhabited type
> 64 |     static _NSConcreteStackBlock: Class;
>    = note: for more information, see issue #74840 <https://github.com/rust-lang/rust/issues/74840>
"""


class CompatibilityGraphTests(unittest.TestCase):
    def setUp(self):
        self.members = [CORE, EGUI, ADAPTER, HOST]
        self.edges = {
            CORE: [], EGUI: [CORE, KUC], HOST: [EGUI], KUC: [],
            ADAPTER: [CORE, "floem"], "floem": ["wgpu-hal"],
            "wgpu-hal": ["metal", "block"], "metal": ["block"], "block": [],
        }
        self.packages = {
            name: {"id": name, "name": name, "version": "0.1.0",
                   "publish": None if name in (CORE, EGUI) else []}
            for name in self.edges
        }
        sha = "b" * 40
        self.packages["floem"]["source"] = f"git+https://github.com/lapce/floem?rev={sha}#{sha}"
        self.packages["block"].update(version="0.1.6", source=SOURCE)
        self.entry = dict(self.packages["block"],
                          checksum="0d8c1fef690941d3e7788d328517591fecc684c084084702d6ff1641e993699a")

    def roots(self):
        nodes = [{"id": key, "dependencies": value} for key, value in self.edges.items()]
        return release_roots({"packages": list(self.packages.values()),
                              "workspace_members": self.members,
                              "resolve": {"nodes": nodes}}, {"package": [self.entry]})

    def test_private_adapter_only(self):
        self.assertEqual(self.roots(), (sorted([CORE, EGUI, HOST]), True))

    def test_upstream_removal_needs_no_warning_exception(self):
        self.edges["wgpu-hal"] = []
        del self.packages["metal"], self.packages["block"]
        self.assertFalse(self.roots()[1])

    def test_any_other_path_is_a_blocker(self):
        for parent in [CORE, EGUI, KUC, HOST, ADAPTER]:
            for dependency in ["block", "metal"]:
                with self.subTest(parent=parent, dependency=dependency):
                    self.edges[parent].append(dependency)
                    with self.assertRaises(ValueError):
                        self.roots()
                    self.edges[parent].pop()

    def test_accidental_floem_dependency_or_publication(self):
        for name in [ADAPTER, "floem"]:
            self.edges[HOST].append(name)
            with self.assertRaises(ValueError):
                self.roots()
            self.edges[HOST].pop()
        self.packages[ADAPTER]["publish"] = None
        with self.assertRaises(ValueError):
            self.roots()

    def test_reject_unreviewed_origin_bytes_and_release(self):
        for item, key in [(self.packages["block"], "source"), (self.entry, "checksum"),
                          (self.packages["floem"], "source"), (self.packages[CORE], "version")]:
            original = item[key]
            item[key] = "other"
            with self.assertRaises(ValueError):
                self.roots()
            item[key] = original


class CompatibilityReportTests(unittest.TestCase):
    def test_bind_only_current_report(self):
        clean = "note: 0 dependencies had future-incompatible warnings\n"
        self.assertIsNone(report_id(clean))
        self.assertEqual(report_id(OUTPUT), "17")
        for value in ["", clean + OUTPUT, OUTPUT + OUTPUT, OUTPUT.splitlines()[0], REPORT]:
            with self.assertRaises(ValueError):
                report_id(value)

    def test_only_the_known_diagnostic(self):
        self.assertTrue(known_warning(OUTPUT, REPORT))
        for report in ["", REPORT + REPORT, REPORT + "> warning: another warning",
                       REPORT.replace("Class", "Other"), REPORT.replace("74840", "1"),
                       REPORT.replace("block v", "other v")]:
            self.assertFalse(known_warning(OUTPUT, report))
        self.assertFalse(known_warning(OUTPUT.replace("0.1.6", "0.1.6, other v1"), REPORT))

    def test_gate_runs_once_in_every_quality_route(self):
        command = "python3 -B scripts/release/release_compatibility.py"
        for name in ["check-types", "pre-push-check", "release-preflight-check", "release-verify"]:
            result = subprocess.run(["just", "--dry-run", name], cwd=ROOT,
                                    check=True, capture_output=True, text=True, timeout=30)
            self.assertEqual(result.stderr.splitlines().count(command), 1, name)
