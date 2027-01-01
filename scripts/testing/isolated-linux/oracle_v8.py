"""比較ツールがビルド時に使う、Cargo外のLinux配布物を検証する。"""

import hashlib
from pathlib import Path
import platform
import subprocess
import sys
from tempfile import TemporaryDirectory
import tomllib

LOCK = Path(__file__).resolve().parents[3] / "tools/katana-authoring-oracle/Cargo.lock"
VERSION = "152.2.0"
RELEASE = f"https://github.com/denoland/rusty_v8/releases/download/v{VERSION}"
ARCHIVES = {
    "aarch64": "c40196bbf182532e583f65b7daf0196fdbb3354e6fac59b31d0539c20f931f3d",
    "x86_64": "b6683e9afcb77fbd8cb2c3acf45d34d52029ab216b332522c95179c12f0fed3c",
}


def artifact(lock, arch):
    with lock.open("rb") as stream:
        packages = tomllib.load(stream)["package"]
    versions = [p["version"] for p in packages if p["name"] == "v8"]
    if versions != [VERSION] or arch not in ARCHIVES:
        raise ValueError(f"unreviewed V8 archive: {versions} on {arch}")
    return f"{RELEASE}/librusty_v8_release_{arch}-unknown-linux-gnu.a.gz", ARCHIVES[arch]


def verify(path, expected):
    if path.is_symlink() or not path.is_file():
        raise ValueError("missing or unsafe V8 archive")
    with path.open("rb") as stream:
        actual = hashlib.file_digest(stream, "sha256").hexdigest()
    if actual != expected:
        raise ValueError("V8 archive checksum mismatch")


def prepare(path, url, expected):
    # 検証済みのファイルだけを当該runのtargetへ渡し、共有Cargoキャッシュには書かない。
    with TemporaryDirectory(dir=path.parent) as temp:
        download = Path(temp) / "download.gz"
        subprocess.run(["curl", "--proto", "=https", "--proto-redir", "=https",
                        "-fsSL", "--retry", "3", "--max-time", "180", url,
                        "--output", str(download)], check=True)
        verify(download, expected)
        download.replace(path)


def archive_pin(stage, path):
    url, pin = artifact(LOCK, platform.machine())
    if stage == "prepare":
        prepare(path, url, pin)
    elif stage == "test":
        verify(path, pin)
    else:
        raise ValueError("invalid V8 stage")
    return pin


if __name__ == "__main__":
    print(archive_pin(sys.argv[1], Path(sys.argv[2])))
