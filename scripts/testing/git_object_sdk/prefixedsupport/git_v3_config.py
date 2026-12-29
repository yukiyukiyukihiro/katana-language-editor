"""設定値が収集結果に漏れないことの検査。"""

from .. import msrv_files as F


SENTINEL = b"V3_NON_SECRET_CONFIG_SENTINEL"


def protected_config(self, include):
    f = self.fixture()
    config = f.gitdir / "config"
    if include:
        included = f.gitdir / "included-config"
        included.write_bytes(b"[core]\ncompression=" + SENTINEL + b"\n")
        config.write_text('[include]\npath="' + str(included) + '"\n')
        paths = [config, included]
    else:
        config.write_bytes(b"[core]\ncompression=" + SENTINEL + b"\n")
        paths = [config]
    return f, F.inventory(paths)


def no_leak(self, before):
    self.assertEqual(before, F.inventory(before))
    for path in F.tree_files(self.f.frame):
        self.assertNotIn(SENTINEL, F.read(path), str(path))
