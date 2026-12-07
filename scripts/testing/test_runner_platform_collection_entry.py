"""CLI redundancy, strict context binding, and real guarded main suites."""

from pathlib import Path
import sys
import time
import unittest

from workspace_content_oracle_process import run_leaf
from runner_platform import InventoryError
from runner_platform.collection_contract import ADMISSION, SENTINEL
from runner_platform.collection_test_support import CollectionFixture, MAIN, SAMPLE
from runner_platform.common import digest, packed


class CollectionEntryTests(CollectionFixture, unittest.TestCase):
    def test_ast_checks_digest_covered_bytes_after_path_changes(self):
        from runner_platform.collection_admission import _admission_snapshot, admission
        from runner_platform.collection_safety import case_boundaries

        relative = "scripts/testing/test_sample.py"
        unsafe = SAMPLE.replace(
            " def setUp", " def __init__(self, name):\n  super().__init__(name)\n def setUp")
        self.write("test_sample.py", unsafe)
        self.reviewed()
        manifest, sources = _admission_snapshot(self.root)
        self.assertEqual(sources[relative], unsafe.encode())
        self.assertEqual(
            next(item["sha256"] for item in manifest if item["path"] == relative),
            digest(sources[relative]))
        self.write("test_sample.py", SAMPLE)
        with self.assertRaisesRegex(InventoryError, "constructor/magic"):
            case_boundaries(sources)
        with self.assertRaisesRegex(InventoryError, "file-set/hash mismatch"):
            admission(self.root)
        self.assertFalse((self.root / "body-marker").exists())

    def test_missing_main_hook_refuses_before_any_child_or_output_directory(self):
        self.reviewed(main=True)
        self.write("test_workspace_content_oracle_controller_ipc.py", MAIN.replace(" run_main_suite()", " unittest.main()"))
        _, plan = self.reviewed()
        from runner_platform.collection_admission import require_hook
        from runner_platform.common import ALIASES
        checkout = Path(__file__).resolve().parents[2]
        for actual_script in ALIASES:
            require_hook(checkout, actual_script)
        script = "scripts/testing/test_workspace_content_oracle_controller_ipc.py"
        with self.assertRaisesRegex(InventoryError, "hook missing"):
            require_hook(self.root, script)
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory, "main_only", script)
        with self.assertRaisesRegex(InventoryError, "hook missing"):
            self.launch(path)
        self.assertFalse((path.parent / "invocation.json").exists())
        self.assertFalse((self.root / "body-marker").exists())
        self.write("test_workspace_content_oracle_controller_ipc.py", MAIN.replace(
            "MARKER =", "from missing_helper import run_main_suite\nMARKER ="))
        with self.assertRaisesRegex(InventoryError, "helper binding changed"):
            require_hook(self.root, script)

    def test_legacy_unittest_rejects_sentinel_before_constructor_and_body(self):
        script = self.write("legacy.py", SAMPLE.replace(" def setUp", " def __init__(self, name):\n  MARKER.touch()\n  super().__init__(name)\n def setUp") + "\nunittest.main()\n")
        result = run_leaf([sys.executable, "-I", "-S", "-B", str(script), SENTINEL + "/missing/context"],
                          b"", time.monotonic() + 5)
        self.assertEqual(result.returncode, 2)
        self.assertIn(b"unrecognized arguments", result.stderr)
        self.assertFalse((self.root / "body-marker").exists())

    def test_invalid_sentinel_cannot_fallback_and_no_flag_preserves_help_cli(self):
        script = self.write("main.py", SAMPLE + "\nfrom runner_platform.reporter import run_main_suite\nrun_main_suite()\n")
        code = "import sys;sys.path.append(sys.argv.pop(1));p=sys.argv[0]=sys.argv.pop(1);__file__=p;exec(compile(open(p,'rb').read(),p,'exec'))"
        prefix = [sys.executable, "-I", "-S", "-B", "-c", code, str(self.testing), str(script)]
        invalid = [[SENTINEL], ["--kle-collect-only"], [SENTINEL + "/absent"],
                   [SENTINEL + "/absent", "-h"], [SENTINEL + "/absent"] * 2,
                   ["--", SENTINEL + "/absent"]]
        for arguments in invalid:
            result = run_leaf(prefix + arguments, b"", time.monotonic() + 5)
            self.assertNotEqual(result.returncode, 0)
        result = run_leaf(prefix + ["-h"], b"", time.monotonic() + 5)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(b"usage:", result.stdout)
        self.assertFalse((self.root / "body-marker").exists())

    def test_context_os_source_unknown_field_and_existing_output_reject_before_launch(self):
        inventory, _ = self.reviewed()
        path, context = self.context(inventory)
        other_os = next(name for name in ("linux", "macos", "windows") if name != context["host_os"])
        for field, value in (("host_os", "wrong"), ("host_os", other_os), ("python", "foreign interpreter"),
                             ("source_digest", "0" * 64),
                             ("unknown", True), ("script", "../outside.py")):
            changed = dict(context)
            changed[field] = value
            path.write_bytes(packed(changed))
            with self.assertRaises(InventoryError):
                self.launch(path)
            self.assertFalse((path.parent / "invocation.json").exists())
        path.write_bytes(packed(context))
        Path(context["output"]).write_text("{}", encoding="utf-8")
        with self.assertRaisesRegex(InventoryError, "already exists"):
            self.launch(path)

    def test_source_drift_during_real_import_is_rejected_without_body(self):
        self.write("fixture_data.txt", "reviewed bytes\n")
        self.write("test_sample.py", SAMPLE + "\nPath(__file__).with_name('fixture_data.txt').write_text('drift')\n")
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "admission|drift"):
            self.collect(plan)
        self.assertFalse((self.root / "body-marker").exists())

    def test_nonce_context_change_during_import_is_rejected(self):
        self.write("test_sample.py", SAMPLE + "\nimport json, sys\np = Path(sys.argv[1].split('=', 1)[1])\nc = json.loads(p.read_bytes())\nc['nonce'] = '0' * 64\np.write_text(json.dumps(c))\n")
        _, plan = self.reviewed()
        with self.assertRaisesRegex(InventoryError, "child failed"):
            self.collect(plan)
        self.assertFalse((self.root / "body-marker").exists())

    def test_isolated_origins_support_deferred_stdlib_and_source_only_local_imports(self):
        self.write("support.py", "VALUE = 7\n")
        self.write("test_sample.py", SAMPLE + "\nimport fractions, subprocess, support\nassert fractions.Fraction(1, 2).numerator == 1\nassert callable(subprocess.Popen)\nassert support.VALUE == 7\n")
        inventory, plan = self.reviewed()
        original = (self.root / ADMISSION).read_bytes()
        result = self.collect(plan)
        self.assertEqual((self.root / ADMISSION).read_bytes(), original)
        self.assertEqual(result["source_after"], inventory["source_digest"])
        self.assertFalse((self.root / "body-marker").exists())
        self.assertEqual(list(self.root.rglob("*.pyc")), [])

    def test_symlink_output_and_root_resolution_cannot_escape(self):
        _, plan = self.reviewed()
        outside = self.root / "elsewhere"
        outside.mkdir()
        target = self.root / "tmp"
        target.symlink_to(outside, target_is_directory=True)
        with self.assertRaises(InventoryError):
            self.collect(plan)
        self.assertEqual(list(outside.iterdir()), [])

    def test_four_dynamic_loaders_ignore_valid_stale_pyc_and_preserve_old_cache(self):
        import json
        from runner_platform.collection_cache_fixture import cache_hashes, dynamic_cache_fixture
        caches = dynamic_cache_fixture(self.testing)
        before = cache_hashes(caches)
        _, plan = self.reviewed()
        result = self.collect(plan)
        self.assertEqual(len(result["candidates"]), 5)
        self.assertEqual(cache_hashes(caches), before)
        for index, cache in enumerate(caches):
            (self.root / "tmp/acceptance" / f"stale-cache-{index}.pyc.bin").write_bytes(cache.read_bytes())
        markers = list((self.root / "tmp/acceptance").glob("admitted-*.json"))
        self.assertEqual(len(markers), 4)
        prefix = self.root / "tmp/acceptance/result/child-0/pycache-prefix"
        for marker in markers:
            observed = json.loads(marker.read_bytes())
            self.assertEqual(observed, dict(value="admitted", prefix=str(prefix),
                                           dont_write_bytecode=True, loader="SourceFileLoader"))
        self.assertFalse(prefix.exists())
        for marker in ("pyc-constructor-marker", "pyc-body-marker", "dynamic-body-marker", "body-marker"):
            self.assertFalse((self.root / marker).exists())
        (self.root / "tmp/acceptance/cache-preservation.json").write_bytes(packed(dict(before=before, after=cache_hashes(caches))))

    def test_cache_prefix_precreation_symlink_and_wrong_bootstrap_value_are_rejected(self):
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        prefix = path.parent / "pycache-prefix"
        prefix.mkdir()
        with self.assertRaisesRegex(InventoryError, "cache prefix"):
            self.launch(path)
        prefix.rmdir()
        prefix.symlink_to(self.root / "absent-cache")
        with self.assertRaisesRegex(InventoryError, "cache prefix"):
            self.launch(path)
        prefix.unlink()
        self.assertFalse((path.parent / "invocation.json").exists())
        bootstrap = self.testing / "runner_platform/collection_bootstrap.py"
        command = [sys.executable, "-I", "-S", "-B", "-X", "pycache_prefix=" + str(path.parent / "wrong"),
                   str(bootstrap), SENTINEL + str(path)]
        result = run_leaf(command, b"", time.monotonic() + 5)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"fresh child-specific pycache prefix", result.stderr)
        self.assertFalse((self.root / "body-marker").exists())

    def test_ignore_literal_boundary_and_included_ignore_input_drift(self):
        from runner_platform.collection_contract import ignores_tmp, output_path
        current = Path(__file__).resolve().parents[2] / ".gitignore"
        self.assertTrue(ignores_tmp(current.read_text().splitlines()))
        for pattern in ("!openspec/", "!openspec/**", "!/.agents/skills/openspec*/**", "!/scripts/openspec"):
            self.assertTrue(ignores_tmp(["tmp", pattern]))
        for pattern in ("!/t*", "!/t*/**", "!/**", "!tmp", "!Tmp/**", "!./tmp", "!../tmp", "!\\tmp", "!",
                        "!/safe/../tmp", "!/safe/./tmp", "!safe//tmp"):
            (self.root / ".gitignore").write_text("tmp\n" + pattern + "\n")
            with self.assertRaisesRegex(InventoryError, "ignore rule"):
                output_path(self.root, self.root / "tmp/acceptance/ignored")
        (self.root / ".gitignore").write_text("tmp\n")
        self.write("test_sample.py", SAMPLE + "\n(MARKER.parent / '.gitignore').write_text('tmp\\n# import drift\\n')\n")
        inventory, plan = self.reviewed()
        self.assertIn(".gitignore", {item["path"] for item in inventory["source_manifest"]})
        with self.assertRaisesRegex(InventoryError, "admission|drift"):
            self.collect(plan)
        self.assertFalse((self.root / "body-marker").exists())
