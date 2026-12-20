"""隔離Linux検証のキャッシュ境界と実装の行数を検査する。"""
import os
from pathlib import Path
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
