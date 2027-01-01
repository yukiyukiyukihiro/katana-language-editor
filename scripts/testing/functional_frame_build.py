"""Build diagnostic binaries under the caller's existing resource guard.

The trusted toolchain and actual Cargo subprocess are the trust boundary; these
checks do not attest the toolchain or replace the controller's source freeze.
"""

import json
import os
from pathlib import Path
import secrets
import stat
import subprocess

from workspace_content_oracle_receipts import _unique, digest


ROOT = Path(__file__).resolve().parents[2]
PACKAGES = {
    "kle-storybook": "tools/kle-storybook",
    "katana-parity-check": "tools/katana-parity-check",
}


def run_cargo(args, output, label):
    argv = ["cargo", *args]
    (output / f"{label}.argv.json").write_text(json.dumps(argv) + "\n", encoding="utf-8")
    result = subprocess.run(argv, cwd=ROOT, capture_output=True, check=False)
    (output / f"{label}.raw.stdout").write_bytes(result.stdout)
    (output / f"{label}.raw.stderr").write_bytes(result.stderr)
    (output / f"{label}.exit.txt").write_text(f"{result.returncode}\n", encoding="ascii")
    if result.returncode != 0:
        raise ValueError(f"{label} failed with exit {result.returncode}")
    return result.stdout


def package_ids(raw, root=ROOT):
    metadata = json.loads(raw, object_pairs_hook=_unique)
    if not isinstance(metadata, dict) or not isinstance(metadata.get("packages"), list):
        raise ValueError("invalid Cargo metadata packages")
    members = metadata.get("workspace_members")
    if not isinstance(members, list):
        raise ValueError("missing workspace membership")
    found = {}
    for package in metadata["packages"]:
        if not isinstance(package, dict) or package.get("name") not in PACKAGES:
            continue
        name = package["name"]
        manifest = root / PACKAGES[name] / "Cargo.toml"
        source = manifest.parent / "src/main.rs"
        identity = package.get("id")
        if (name in found or not isinstance(identity, str) or not identity
                or members.count(identity) != 1 or package.get("manifest_path") != str(manifest)):
            raise ValueError(f"invalid metadata package identity: {name}")
        targets = package.get("targets")
        if not isinstance(targets, list):
            raise ValueError(f"invalid metadata targets: {name}")
        matching = [target for target in targets if isinstance(target, dict)
                    and target.get("name") == name and target.get("kind") == ["bin"]]
        if len(matching) != 1 or matching[0].get("src_path") != str(source):
            raise ValueError(f"invalid metadata binary target: {name}")
        found[name] = identity
    if set(found) != set(PACKAGES) or len(set(found.values())) != len(PACKAGES):
        raise ValueError("metadata must identify both distinct workspace packages")
    return found


def identity(info):
    return (info.st_dev, info.st_ino, info.st_mode, info.st_size,
            info.st_mtime_ns, info.st_ctime_ns)


def binary_snapshot(path):
    path = Path(path)
    before = path.lstat()
    if (not path.is_absolute() or path.resolve(strict=True) != path
            or not stat.S_ISREG(before.st_mode) or not before.st_mode & 0o111):
        raise ValueError(f"binary is not a regular executable without symlinks: {path}")
    value = digest(path)
    after = path.lstat()
    if identity(before) != identity(after):
        raise ValueError(f"binary changed while hashing: {path}")
    return identity(before), value


def verify_snapshots(snapshots):
    for path, expected in snapshots.items():
        if binary_snapshot(path) != expected:
            raise ValueError(f"binary changed before or after execution: {path}")


def artifact_paths(raw, identities, target_dir, root=ROOT):
    found = {}
    finished = False
    for line in raw.decode("utf-8", "strict").splitlines():
        if finished:
            raise ValueError("Cargo output after build-finished")
        item = json.loads(line, object_pairs_hook=_unique)
        if not isinstance(item, dict):
            raise ValueError("invalid Cargo message")
        if item.get("reason") == "build-finished":
            if item.get("success") is not True:
                raise ValueError("Cargo reported build failure")
            finished = True
            continue
        if item.get("reason") != "compiler-artifact":
            continue
        name = next((name for name, identity in identities.items()
                     if identity == item.get("package_id")), None)
        if name is None:
            continue
        target = item.get("target")
        if not isinstance(target, dict) or target.get("name") != name:
            continue
        manifest = root / PACKAGES[name] / "Cargo.toml"
        expected = target_dir / "debug" / (name + (".exe" if os.name == "nt" else ""))
        if (name in found or target.get("kind") != ["bin"]
                or item.get("fresh") is not False
                or target.get("src_path") != str(manifest.parent / "src/main.rs")
                or item.get("manifest_path") != str(manifest)
                or not isinstance(item.get("profile"), dict)
                or item["profile"].get("test") is not False
                or item.get("executable") != str(expected)):
            raise ValueError(f"invalid or duplicate compiler artifact: {name}")
        found[name] = expected
    if not finished or set(found) != set(identities):
        raise ValueError("Cargo did not emit the expected binaries and successful build-finished")
    snapshots = {path: binary_snapshot(path) for path in found.values()}
    if len(snapshots) != len(found) or len({value[1] for value in snapshots.values()}) != len(found):
        raise ValueError("diagnostic binaries must be distinct")
    return found, snapshots


def build(target_dir, output):
    if (not target_dir.is_absolute() or not target_dir.is_dir()
            or target_dir.resolve(strict=True) != target_dir):
        raise ValueError("target directory must be an existing absolute directory without symlinks")
    if hasattr(os, "getuid") and target_dir.stat().st_uid != os.getuid():
        raise ValueError("target directory must be owned by the current user")
    metadata = run_cargo(["metadata", "--locked", "--offline", "--no-deps",
                          "--format-version", "1"], output, "cargo-metadata")
    identities = package_ids(metadata)
    binaries, snapshots = {}, {}
    for name, package_id in identities.items():
        label = f"cargo-rustc-{name}"
        nonce = secrets.token_hex(16)
        (output / f"{label}.nonce.txt").write_text(f"{nonce}\n", encoding="ascii")
        result = run_cargo(["rustc", "--locked", "--offline", "--message-format=json",
                            "--package", name, "--bin", name, "--target-dir", str(target_dir),
                            "-j1", "--", "-C", f"metadata={nonce}"], output, label)
        paths, observed = artifact_paths(result, {name: package_id}, target_dir)
        binaries.update(paths)
        snapshots.update(observed)
    verify_snapshots(snapshots)
    if len(snapshots) != 2 or len({value[1] for value in snapshots.values()}) != 2:
        raise ValueError("diagnostic binaries must be distinct")
    return binaries, snapshots
