"""隔離Linux検証のキャッシュ境界と実装の行数を検査する。"""
import hashlib
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
LINUX = ROOT / "scripts/testing/isolated-linux"


def check_lengths(files):
    for path in files:
        if len(path.read_bytes().splitlines()) > 200:
            raise ValueError(f"{path}: over 200 lines")


class DependencyCacheTest(unittest.TestCase):
    def test_oracle_archive_is_bound_to_lock_and_architecture(self):
        module = runpy.run_path(str(LINUX / "oracle_v8.py"))
        artifact = module["artifact"]
        pins = set()
        for arch in ("aarch64", "x86_64"):
            url, pin = artifact(module["LOCK"], arch)
            self.assertTrue(url.endswith(f"/librusty_v8_release_{arch}-unknown-linux-gnu.a.gz"))
            self.assertRegex(pin, r"^[a-f0-9]{64}$")
            pins.add(pin)
        self.assertEqual(len(pins), 2)
        with self.assertRaises(ValueError):
            artifact(module["LOCK"], "other")
        with tempfile.TemporaryDirectory() as directory:
            lock = Path(directory) / "Cargo.lock"
            lock.write_text('[[package]]\nname="v8"\nversion="0.0.1"\n')
            with self.assertRaises(ValueError):
                artifact(lock, "aarch64")

    def test_oracle_archive_rechecked_before_offline_build(self):
        verify = runpy.run_path(str(LINUX / "oracle_v8.py"))["verify"]
        pin = hashlib.sha256(b"expected").hexdigest()
        with tempfile.TemporaryDirectory() as directory:
            archive = Path(directory) / "archive"
            with self.assertRaisesRegex(ValueError, "missing"):
                verify(archive, pin)
            archive.write_bytes(b"expected")
            verify(archive, pin)
            archive.write_bytes(b"replaced")
            with self.assertRaisesRegex(ValueError, "checksum"):
                verify(archive, pin)

    def test_length(self):
        check_lengths([Path(__file__), LINUX / "Dockerfile", *LINUX.glob("*.sh")])
        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / "Dockerfile"
            file.write_bytes(b"x\n" * 200)
            check_lengths([file])
            file.write_bytes(b"x\n" * 201)
            with self.assertRaisesRegex(ValueError, "200 lines"):
                check_lengths([file])

    @unittest.skipUnless(os.name == "posix" and shutil.which("bash"), "POSIX runner")
    def test_only_offline_local_test_mounts_cache(self):
        for stage, ci, enabled, expected in (
            ("prepare", "", "1", False),
            ("test", "true", "1", False),
            ("test", "", "0", False),
            ("test", "", "1", True),
        ):
            args = subprocess.check_output([
                "bash", "-ec", """
                set -u
                source "$1"
                docker_cli() { echo arm64; }
                run_owned_phase() { printf '%s\\n' "$@"; }
                finish_client() { return "$1"; }
                run_dir=/tmp/run mode=unit run_label=probe host_uid=501 host_gid=20
                docker_repo=/repo docker_reference=/reference docker_target=/target
                docker_evidence=/evidence docker_cache=/cache image_id=fixture
                run_container "$2" "$3"
                """, "test", str(LINUX / "runner-support.sh"), stage,
                "bridge" if stage == "prepare" else "none",
            ], text=True, env={**os.environ, "CI": ci, "KATANA_DOCKER_CACHE": enabled}).splitlines()
            mount = "type=volume,source=katana-rust-deps-v1-aarch64-501,target=/var/cache/katana-rust"
            self.assertEqual(mount in args, expected)
            self.assertEqual("KATANA_DOCKER_CACHE=1" in args, expected)
            self.assertIn("type=bind,source=/target,target=/workspace/target", args)
            self.assertIn("--read-only", args)
            self.assertIn("501:20", args)
            if stage == "test":
                self.assertIn("none", args)
                self.assertIn("CARGO_NET_OFFLINE=true", args)


if __name__ == "__main__":
    unittest.main()
