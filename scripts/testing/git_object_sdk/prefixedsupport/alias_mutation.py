"""別名・原本・対象の改変拒否。"""

from copy import deepcopy
import json

from .. import msrv_files as F, msrv_git_collect as C


def alias_tamper(self, case):
    f = self.fixture()
    f.collect()
    if case in ("raw_bytes", "regular", "link_identity"):
        f.retire("winit/README.md")
        link = f.root / "README.md"
        if case == "regular":
            link.write_bytes(b"../README.md")
        else:
            link.symlink_to("../LICENSE" if case == "raw_bytes" else "../README.md")
    else:
        def change(r):
            alias = r["aliases"]["winit/README.md"]
            alias[case] = "00" if case == "raw_hex" else "0" * (40 if case == "blob_oid" else 64)
        f.change_json("git-source-admin.json", change)
    self.assert_rejected(f, "alias|tracked.*link")


def target_tamper(self, case):
    f = self.fixture(extra={"winit/shared": ("alias", b"../shared"), "shared/x": ("file", b"x")})
    f.collect()
    if case == "bytes":
        (f.checkout / "README.md").write_bytes(b"tamper")
    elif case == "execute":
        (f.checkout / "README.md").chmod(0o755)
    elif case == "missing_child":
        f.retire("shared/x")
    elif case == "extra_child":
        (f.checkout / "shared/extra").write_bytes(b"extra")
    elif case == "empty_directory":
        (f.checkout / "shared/empty").mkdir()
    else:
        raw = f.retire("README.md").read_bytes()
        (f.checkout / "README.md").write_bytes(raw)
    f.reseal()
    self.assert_rejected(f, "blob/source|mode|complete tree entries|identity|alias admin")


def lock_tamper(self, case):
    f = self.fixture()
    f.collect()
    if case == "metadata_revision":
        f.package["source"] = f.package["source"][:-40] + "0" * 40
    elif case == "lock_revision":
        f.lock = {}
    elif case == "package_path":
        f.change_json("git-source-proof.json", lambda r: r.update(package_path="."))
    elif case == "checkout_root":
        f.change_json("git-source-admin.json", lambda r: r["admin"].update(checkout_root=str(f.root)))
    elif case == "resolver_passed":
        f.change_json("git-source-proof.json", lambda r: r.update(resolver_passed=True))
    else:
        def change(r):
            oid = f.revision
            path = f.path / "other-frame/git-object-proof/objects" / oid
            path.parent.mkdir(parents=True)
            path.write_bytes(F.receipt(r["objects"][oid]))
            r["objects"][oid] = F.descriptor(path)
        f.change_json("git-source-proof.json", change)
    self.assert_rejected(f, "revision|checkout|path|schema|outside|alias admin")


def invalid_target(self, case, raw):
    extra = {"winit/a": ("alias", raw)}
    if case == "two_link_cycle":
        extra["winit/b"] = ("alias", b"a")
    f = self.fixture(extra=extra)
    if case == "untracked":
        (f.checkout / "untracked").write_bytes(b"untracked")
    if case == "special":
        f.retire("README.md")
        (f.checkout / "README.md").mkdir()
    with self.assertRaises(C.Pending) as raised:
        f.collect()
    self.assertRegex(str(raised.exception), "unsafe|escaped|chain|cycle|absent|untracked|regular")


def incomplete_records(self, case):
    f = self.fixture(extra={"winit/shared": ("alias", b"../shared"),
                            "shared/x": ("file", b"x"), "shared/link": ("alias", b"../LICENSE")})
    f.collect()
    if case == "untracked":
        (f.root / "extra").touch()
    elif case == "missing_file":
        f.retire("winit/build.rs")
    elif case == "missing_alias":
        f.retire("winit/README.md")
    elif case == "partial_target_tree":
        f.retire("shared/x")
    elif case == "target_alias_record":
        f.change_json("git-source-admin.json", lambda r: r["aliases"].pop("shared/link"))
    else:
        f.change_json("git-source-admin.json", lambda r: r["aliases"].update({"extra": deepcopy(r["aliases"]["winit/README.md"])}))
    self.assert_rejected(f, "complete tree entries|alias admin|No such file")
