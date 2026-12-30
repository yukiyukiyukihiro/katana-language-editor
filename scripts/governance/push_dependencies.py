"""Reuse validated Git dependency comparisons only for the lifetime of one push."""

import subprocess
from pathlib import Path

from dependency import dependency_changed, locked_katana_dependencies_changed, manifest_package_name
from git_io import blob, changed_manifests, run_git, tracked_manifests
from policy import OID_RE, PolicyError

Snapshot = tuple[bytes, ...]
_INPUT_NAMES = {b"Cargo.toml", b"Cargo.lock", b"pins.json"}


def commit_parents(root: Path, commit: str) -> list[str]:
    return run_git(root, "rev-list", "--parents", "-n", "1", commit).split()[1:]


def repository_package_names(root: Path, revision: str) -> set[str]:
    names = set()
    for path in sorted(tracked_manifests(root, revision)):
        raw = blob(root, revision, path)
        if raw is None:
            raise PolicyError(f"tracked package manifest is missing: {revision}:{path}")
        name = manifest_package_name(raw)
        if name is not None:
            names.add(name)
    return names


def dependency_changed_in_commit(root: Path, commit: str) -> bool:
    return _compare(root, commit, commit_parents(root, commit))


def _compare(root: Path, commit: str, parents: list[str]) -> bool:
    manifests_changed = changed_manifests(root, parents[0], commit) if parents else any(
        dependency_changed(None, blob(root, commit, path), after_workspace=blob(root, commit, "Cargo.toml"))
        for path in sorted(tracked_manifests(root, commit))
    )
    lockfile_changed = locked_katana_dependencies_changed(
        blob(root, parents[0], "Cargo.lock") if parents else None,
        blob(root, commit, "Cargo.lock"),
        before_local_packages=repository_package_names(root, parents[0]) if parents else set(),
        after_local_packages=repository_package_names(root, commit),
    )
    return manifests_changed or lockfile_changed


def cargo_inputs(root: Path, revision: str) -> Snapshot:
    # パス、モード、種類、完全なオブジェクトIDを保持し、改行や非UTF-8も区切りと混同しない。
    result = subprocess.run(
        ["git", "ls-tree", "-r", "-t", "-z", "--full-tree", revision],
        cwd=root, capture_output=True, check=False,
    )
    if result.returncode:
        raise PolicyError(f"cannot read dependency tree at {revision}: {result.stderr.decode(errors='replace')}")
    rows = []
    for entry in result.stdout.split(b"\0"):
        if not entry:
            continue
        path = entry.split(b"\t", 1)[1]
        if path.rsplit(b"/", 1)[-1] in _INPUT_NAMES:
            rows.append(entry)
    return tuple(rows)


class PushDependencies:
    def __init__(self, root: Path):
        self.root = root
        self._trees: dict[str, Snapshot] = {}
        self._decisions: dict[tuple[Snapshot | None, Snapshot], bool] = {}

    def _tree(self, oid: str) -> Snapshot:
        if not OID_RE.fullmatch(oid):
            raise PolicyError("push dependency comparison requires an immutable commit ID")
        if oid not in self._trees:
            self._trees[oid] = cargo_inputs(self.root, oid)
        return self._trees[oid]

    def changed(self, commit: str) -> bool:
        after = self._tree(commit)
        parents = commit_parents(self.root, commit)
        # 初回は同一内容でも検査し、不正なmanifestやlockを見逃さない。
        key = (self._tree(parents[0]) if parents else None, after)
        if key not in self._decisions:
            self._decisions[key] = _compare(self.root, commit, parents)
        return self._decisions[key]
