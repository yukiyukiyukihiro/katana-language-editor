"""The collection loader validates the bytes that actually reach compilation."""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from runner_platform.collection_bootstrap import Origins, sha
from runner_platform.collection_test_support import DeadlineCollectionFixture


class CollectionVerifiedSourceLoaderTests(unittest.TestCase):
    def test_deadline_fixture_imports_the_real_child_in_isolation(self):
        source = Path(__file__).resolve().parents[1] / "testing" / "runner_platform"
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / source.name
            target.mkdir()
            for path in DeadlineCollectionFixture().fixture_files(source):
                shutil.copyfile(path, target / path.name)
            # 接続待ちのタイムアウトと、子プロセスの依存欠落を分けて検出する。
            probe = (
                "import sys; sys.path.insert(0, sys.argv[1]); "
                "from runner_platform.collection_child import collect; "
                "from runner_platform.collection_bootstrap import Origins"
            )
            result = subprocess.run(
                [sys.executable, "-I", "-S", "-B", "-c", probe, directory],
                cwd=directory, capture_output=True, text=True, timeout=10,
            )
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_main_script_compiles_only_admitted_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            relative = "scripts/testing/kle_cold_main_fixture.py"
            script = root / relative
            script.parent.mkdir(parents=True)
            admitted = b"VALUE = 'admitted'\n"
            script.write_bytes(b"VALUE = 'changed'\n")
            origins = Origins(root, {relative: sha(admitted)}, root / "context.json")
            with self.assertRaisesRegex(ImportError, "unreviewed import bytes"):
                origins.main_code(script)
            script.write_bytes(admitted)
            namespace = {}
            exec(origins.main_code(script), namespace)
            self.assertEqual(namespace["VALUE"], "admitted")

    def test_discovery_does_not_authorize_changed_bytes_at_compilation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            relative = "scripts/testing/kle_cold_source_fixture.py"
            module = root / relative
            module.parent.mkdir(parents=True)
            admitted = b"VALUE = 'admitted'\n"
            module.write_bytes(admitted)
            origins = Origins(root, {relative: sha(admitted)}, root / "context.json")
            spec = origins.find_spec(module.stem, [str(module.parent)])
            self.assertIsNotNone(spec)
            module.write_bytes(b"VALUE = 'changed'\n")
            with self.assertRaisesRegex(ImportError, "unreviewed import bytes"):
                spec.loader.get_code(module.stem)
            module.write_bytes(admitted)
            namespace = {}
            exec(spec.loader.get_code(module.stem), namespace)
            self.assertEqual(namespace["VALUE"], "admitted")

    def test_unadmitted_module_cannot_get_a_loader(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            module = root / "scripts/testing/kle_cold_source_fixture.py"
            module.parent.mkdir(parents=True)
            module.write_bytes(b"VALUE = 'unregistered'\n")
            origins = Origins(root, {}, root / "context.json")
            with self.assertRaisesRegex(ImportError, "unreviewed import bytes"):
                origins.find_spec(module.stem, [str(module.parent)])


if __name__ == "__main__":
    unittest.main()
