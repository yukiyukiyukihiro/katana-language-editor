"""CLI-only governance cases shared by the discovery-preserving test methods."""

import os
import pathlib
import subprocess
import sys
import tempfile


def assert_invalid_manifest_rejected(test_case, helper, expected_version):
    with tempfile.TemporaryDirectory() as directory:
        path = pathlib.Path(directory) / "Cargo.toml"
        path.write_text(
            '[workspace.dependencies]\nkatana-ui-core = { version = "=0.4.2", features = ["egui", "text-raster"] }\n',
            encoding="utf-8",
        )
        result = subprocess.run(
            [sys.executable, "-B", str(helper), "--manifest", str(path)],
            env={**os.environ, "PATH": "", "PYTHONDONTWRITEBYTECODE": "1"},
            capture_output=True, text=True, timeout=10, check=False,
        )
        test_case.assertEqual(result.returncode, 1)
        test_case.assertEqual(result.stdout, "")
        test_case.assertIn(f"approved exact pin ={expected_version}", result.stderr)


def assert_offline_path_patch_rejected(test_case, helper, expected_version):
    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)
        consumer = root / "consumer"
        kuc = root / "patched-kuc"
        cargo_home = root / "cargo-home"
        (consumer / "src").mkdir(parents=True)
        (kuc / "src").mkdir(parents=True)
        (consumer / "src/lib.rs").write_text("", encoding="utf-8")
        manifest_path = consumer / "Cargo.toml"
        manifest_path.write_text(
            '[package]\nname = "kle-consumer"\nversion = "1.0.0"\nedition = "2024"\n\n'
            '[workspace]\n\n[workspace.dependencies]\n'
            f'katana-ui-core = {{ version = "={expected_version}", features = ["egui", "text-raster"] }}\n\n'
            '[dependencies]\nkatana-ui-core.workspace = true\n\n'
            '[patch.crates-io]\nkatana-ui-core = { path = "../patched-kuc" }\n',
            encoding="utf-8",
        )
        (kuc / "Cargo.toml").write_text(
            f'[package]\nname = "katana-ui-core"\nversion = "{expected_version}"\nedition = "2024"\n'
            ' [features]\ndefault = []\negui = []\ntext-raster = []\n',
            encoding="utf-8",
        )
        (kuc / "src/lib.rs").write_text("", encoding="utf-8")
        environment = {
            **os.environ,
            "CARGO_HOME": str(cargo_home),
            "CARGO_NET_OFFLINE": "true",
            "CARGO_TARGET_DIR": str(root / "target"),
        }
        generated = subprocess.run(
            ["cargo", "generate-lockfile", "--offline", "--manifest-path", str(manifest_path)],
            cwd=consumer, env=environment, capture_output=True, text=True, timeout=30, check=False,
        )
        test_case.assertEqual(generated.returncode, 0, generated.stderr)
        import tomllib
        lock = tomllib.loads((consumer / "Cargo.lock").read_text(encoding="utf-8"))
        kuc_entries = [entry for entry in lock["package"] if entry["name"] == "katana-ui-core"]
        test_case.assertEqual(len(kuc_entries), 1)
        test_case.assertNotIn("source", kuc_entries[0])
        test_case.assertNotIn("checksum", kuc_entries[0])
        result = subprocess.run(
            [sys.executable, "-B", str(helper), "--manifest", str(manifest_path)],
            cwd=consumer, env={**environment, "PYTHONDONTWRITEBYTECODE": "1"},
            capture_output=True, text=True, timeout=30, check=False,
        )
        test_case.assertEqual(result.returncode, 1)
        test_case.assertEqual(result.stdout, "")
        test_case.assertIn(
            f"Cargo.lock does not contain the canonical katana-ui-core {expected_version} package and valid checksum.",
            result.stderr,
        )
