"""初版の配布対象と開発用 Floem の依存境界を Cargo の解決結果で検査する。"""

import re

from kuc_release_policy import CRATES_IO_SOURCES


CORE = "katana-language-editor"
EGUI = CORE + "-egui"
ADAPTER = CORE + "-floem"
BLOCK_CHECKSUM = "0d8c1fef690941d3e7788d328517591fecc684c084084702d6ff1641e993699a"


def reachable(edges, roots, stop=None):
    seen = set()
    pending = list(roots)
    while pending:
        node = pending.pop()
        if node != stop and node not in seen:
            seen.add(node)
            pending.extend(edges[node])
    return seen


def release_roots(metadata, lock):
    # --filter-platform を指定せず、他 OS や dev/build だけで生じる経路も含める。
    packages = {p["id"]: p for p in metadata["packages"]}
    edges = {n["id"]: n["dependencies"] for n in metadata["resolve"]["nodes"]}
    members = {packages[i]["name"]: i for i in metadata["workspace_members"]}
    public = {name for name, i in members.items() if packages[i]["publish"] != []}
    if public != {CORE, EGUI} or ADAPTER not in members:
        raise ValueError(f"unexpected release inventory: {sorted(public)}")
    if any(packages[members[name]]["version"] != "0.1.0" for name in (CORE, EGUI, ADAPTER)):
        raise ValueError("reassess the Floem boundary before the next release")
    adapter = members.pop(ADAPTER)
    floem, = [i for i in edges[adapter] if packages[i]["name"] == "floem"]
    if not re.fullmatch(r"git\+https://github\.com/lapce/floem\?rev=([0-9a-f]{40})#\1",
                        packages[floem]["source"] or ""):
        raise ValueError("expected the pinned Floem Git revision")
    protected = reachable(edges, members.values())
    for i in protected:
        package = packages[i]
        if package["name"] in {ADAPTER, "floem"} or is_block(package):
            raise ValueError(f"non-Floem dependency reaches {i}")
    if not any(packages[i]["name"] == "katana-ui-core"
               for i in edges[members[EGUI]]):
        raise ValueError("egui binding lost its KUC dependency")

    legacy = [i for i, package in packages.items() if is_block(package)]
    if legacy:
        block, = legacy
        if block not in reachable(edges, [floem]) or block in reachable(edges, [adapter], stop=floem):
            raise ValueError("block 0.1.6 is not exclusive to the Floem dependency")
        source = packages[block]["source"]
        entry, = [p for p in lock["package"] if is_block(p)]
        if (source not in CRATES_IO_SOURCES or entry["source"] != source
                or entry["checksum"] != BLOCK_CHECKSUM):
            raise ValueError("unknown block 0.1.6 source or checksum")
    return sorted(members), bool(legacy)


def is_block(package):
    return (package["name"], package["version"]) == ("block", "0.1.6")
