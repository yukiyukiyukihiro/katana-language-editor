"""各ケースの一時ファイルをモジュール専用領域に限定する。"""

from pathlib import Path
import tempfile


def scratch(self, run):
    return Path(tempfile.mkdtemp(prefix=self._testMethodName + "-", dir=run / "scratch"))


def create_file(self, name, raw=b"fixture\x00raw\xff"):
    path = self.path / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(raw)
    return path
