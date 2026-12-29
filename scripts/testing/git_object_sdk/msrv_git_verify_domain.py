"""Reachability and artifact-layout domains used by Git receipt verification."""

import os
from pathlib import Path

from . import msrv_files as F, msrv_git as G, msrv_git_collect as C


def layout(area, files, directories):
    observed_files = set(F.tree_files(area))
    observed_directories = {area}
    for directory, children, _ in os.walk(area, followlinks=False, onerror=F.walk_error):
        for child in children:
            observed_directories.add(F.safe(Path(directory) / child, directory=True))
    if observed_files != files or observed_directories != directories:
        raise ValueError("complete collector artifact/layout domain differs")


def reachable(record):
    objects = record["objects"]
    needed = {record["revision"]}
    commit = G.object_bytes(record["revision"], objects, "commit")
    tree = commit.split(b"\n", 1)[0][5:].decode("ascii")
    for part in G.package_parts(record["package_path"]):
        needed.add(tree)
        mode, tree = G.tree_rows(tree, objects)[part.encode("utf-8")]
        if mode != b"40000":
            raise ValueError("package ancestor not tree")
    work, expanded = [(tree, 0)], 0
    while work:
        tree, depth = work.pop(); expanded += 1
        if depth > 128 or expanded > C.OBJECT_COUNT:
            raise ValueError("complete object traversal cap")
        needed.add(tree)
        work.extend((oid, depth + 1) for mode, oid in G.tree_rows(tree, objects).values() if mode == b"40000")
    if set(objects) != needed:
        raise ValueError("exact reachable object domain differs")
