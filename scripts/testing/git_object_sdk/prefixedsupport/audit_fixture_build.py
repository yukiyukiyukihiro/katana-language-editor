"""パッケージと依存グラフの入力を構築する。"""

import copy
from pathlib import Path
import shutil
import tempfile

from .. import audit as A
from .. import contract as C
from .. import evidence as E
from .. import generation as G
from .normal_entry_fixtures import authenticated_manifest17
from .msrv_fixtures import runtime_directory


def setUp(self):
    self.temp = tempfile.TemporaryDirectory(prefix="fixed-sdk-audit-", dir=runtime_directory(A.ROOT))
    self.addCleanup(self.temp.cleanup)
    self.work = Path(self.temp.name)
    self.root = self.work / "root"
    self.frame = self.root / G.FRESH_CONTROLLER_RELATIVE / "frame"
    self.frame.mkdir(parents=True)
    self.data = C.load_contract()
    package = A.ROOT / "scripts/testing/git_object_sdk"
    target = self.root / "scripts/testing/git_object_sdk"
    copy_audit_package(package, target)
    for relative, raw in authenticated_manifest17().items():
        destination = self.root / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(raw)
    (self.frame / "controller").mkdir()
    for name in A.CONTROLLERS:
        (self.frame / "controller" / name).write_text("synthetic unit only; never executed\n")
    pinned = {**self.data["sdk"], **self.data["runtime"]}
    versions = {name: item["version"] for name, item in pinned.items()}
    for item in pinned.values():
        for name, requirement in item["normal_requirements"].items():
            proposed = requirement.removeprefix("^")
            if proposed.count(".") == 1:
                proposed += ".0"
            if name not in pinned and (name not in versions or E.version(proposed) > E.version(versions[name])):
                versions[name] = proposed
    root_manifest = E.tomllib.loads((self.root / "tools/katana-parity-check/Cargo.toml").read_text())
    self.root_names = list(root_manifest["dependencies"])
    root_defaults = {"flate2": "1.1.10", "renamore": "0.3.2", "serde": "1.0.228", "serde_json": "1.0.149",
                     "proc-macro2": "1.0.106", "sha2": "0.11.0", "syn": "3.0.0", "tar": "0.4.46", "toml": "1.1.0"}
    versions.update({name: root_defaults[name] for name in self.root_names if name not in pinned})
    versions.update({name: ver for name, ver in self.data["protected_parent_versions"].items() if name != "toml"})
    versions.update({"egui": "0.36.2", "katana-markdown-linter": "0.19.5"})
    versions[self.data["backend"]["name"]] = self.data["backend"]["version"]
    specs = [(name, ver, E.REGISTRY) for name, ver in versions.items()]
    specs.append(("toml", "0.8.2", E.REGISTRY))
    specs.append(("katana-parity-check", "0.1.0", None))
    specs.extend((f"unit-only-{index}", "1.0.0", E.REGISTRY) for index in range(724 - len(specs)))
    self.after, self.metadata = [], {"packages": [], "resolve": {"nodes": []}, "workspace_root": str(self.root.resolve()),
                                    "target_directory": str(self.work / "unused-target")}
    self.names = {name: (name, ver, source) for name, ver, source in specs if not (name == "toml" and ver == "0.8.2")}
    for name, ver, source in specs:
        checksum = pinned[name]["checksum"] if name in pinned else self.data["backend"]["checksum"] if name == "zlib-rs" else "a" * 64
        record = {"name": name, "version": ver}
        if source:
            record.update(source=source, checksum=checksum)
        self.after.append(record)
        manifest_path = (self.root / "tools/katana-parity-check/Cargo.toml" if source is None
                         else self.work / "registry" / f"{name}-{ver}" / "Cargo.toml")
        pid = (f"{source}#{name}@{ver}" if source else f"path+{manifest_path.parent.as_uri()}#{name}@{ver}")
        package = {"id": pid, "name": name, "version": ver, "source": source, "manifest_path": str(manifest_path),
                   "rust_version": "1.88", "dependencies": [], "features": {},
                   "targets": [{"name": name.replace("-", "_"), "kind": ["lib"], "crate_types": ["lib"]}]}
        features = ["sha1"] if name in pinned and name != "gix-zlib" else []
        if name == "zlib-rs":
            features = self.data["backend"]["required_features"][:]
        package["features"] = {feature: [] for feature in self.data["allowed_features"].get(name, features)}
        self.metadata["packages"].append(package)
        self.metadata["resolve"]["nodes"].append({"id": pid, "features": features, "deps": []})
    for package in self.metadata["packages"]:
        name = package["name"]
        requirements = pinned[name]["normal_requirements"] if name in pinned else {}
        if name == "katana-parity-check":
            requirements = {dep: "=" + versions[dep] if dep in self.data["sdk"] else "^" + versions[dep] for dep in self.root_names}
        for dep, requirement in requirements.items():
            destination = self.package(dep)
            package["dependencies"].append({"name": dep, "req": requirement, "kind": None, "optional": False, "target": None,
                                            "uses_default_features": False, "features": ["sha1"] if dep in self.data["sdk"] else []})
            self.node(name)["deps"].append({"name": dep.replace("-", "_"), "pkg": destination["id"],
                                           "dep_kinds": [{"kind": None, "target": None}]})
        if requirements:
            record = next(item for item in self.after if E.identity(item) == E.identity(package))
            record["dependencies"] = [f"{dep} {self.package(dep)['version']}" for dep in requirements]
    self.before = copy.deepcopy(self.after)
    old_versions = {name: item["version"] for name, item in self.data["before_sdk"].items()}
    for record in self.before:
        if record["name"] in pinned:
            name = record["name"]
            record["version"] = old_versions[name]
            archive = C.DATA_DIR / "evidence" / f"{name}-{old_versions[name]}.crate"
            record["checksum"] = E.sha(archive)
        if "dependencies" in record:
            record["dependencies"] = [f"{dep.split()[0]} {old_versions.get(dep.split()[0], dep.split()[1])}" for dep in record["dependencies"]]
    self.seal()


def package(self, name):
    return next(p for p in self.metadata["packages"] if p["name"] == name and not (name == "toml" and p["version"] == "0.8.2"))


def node(self, name):
    pid = self.package(name)["id"]
    return next(n for n in self.metadata["resolve"]["nodes"] if n["id"] == pid)


def copy_audit_package(package, target):
    # テスト補助資料と直下のキャッシュだけを除く。監査対象の配下には同名でも適用しない。
    def support_only(directory, names):
        if Path(directory) == package:
            return {"prefixedsupport", "__pycache__"}.intersection(names)
        return set()

    shutil.copytree(package, target, copy_function=shutil.copyfile, ignore=support_only)
