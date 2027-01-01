"""Bind observed Rust standard-library macro declarations to exact caller spans."""

from collections import defaultdict

from cursor_call_hierarchy_probe import _bounds


def authenticate_macro_call_sites(hierarchy):
    declarations = _declarations(hierarchy["boundaries"])
    direct_sources = _direct_sources(hierarchy["boundaries"])
    sites = defaultdict(list)
    for node in hierarchy["nodes"]:
        for call in node["outgoing"]["calls"]:
            target = call["to"]
            for excerpt in call["from_range_excerpts"]:
                key = (node["source"]["member"], _bounds(excerpt["range"], "macro caller"))
                sites[key].append((node, call, target, excerpt))
    hierarchy["authenticated_macro_call_sites"] = [
        proof
        for _, group in sorted(sites.items())
        if (proof := _call_site(group, declarations, direct_sources)) is not None
    ]


def _target_key(item):
    return (
        item["uri"], _bounds(item["selectionRange"], "macro call target"),
        _bounds(item["range"], "macro call target"), item["name"],
    )


def _declarations(boundaries):
    declarations = {}
    for boundary in boundaries:
        expansion = boundary.get("authenticated_macro_expansion")
        if expansion is None:
            continue
        names = {entry["name"]: entry for entry in expansion["declarations"]}
        for item in (boundary["item"], *boundary.get("alternatives", [])):
            name = item["name"]
            if name not in names:
                raise ValueError(f"missing authenticated declaration for macro call target: {name}")
            proof = dict(
                source=expansion["source"], expansion_sha256=expansion["expansion_sha256"],
                declaration=names[name],
            )
            key = _target_key(item)
            if declarations.setdefault(key, proof) != proof:
                raise ValueError(f"conflicting authenticated macro declaration: {name}")
    return declarations


def _direct_sources(boundaries):
    return {
        _target_key(boundary["item"]): boundary["authenticated_definition"]
        for boundary in boundaries
        if "authenticated_definition" in boundary
    }


def _call_site(group, declarations, direct_sources):
    if not any(_target_key(target) in declarations for _, _, target, _ in group):
        return None
    owner, _, first, first_excerpt = group[0]
    targets = {}
    for node, call, target, excerpt in group:
        if (node["item"] != owner["item"] or node["source"] != owner["source"]
                or target["name"] != first["name"] or excerpt["text"] != target["name"]
                or excerpt["range"] not in call["fromRanges"]):
            raise ValueError("authenticated macro call site differs from its observed identifier")
        key = _target_key(target)
        evidence = dict(item=target)
        if key in declarations:
            evidence["authenticated_macro_declaration"] = declarations[key]
        elif key in direct_sources:
            evidence["authenticated_definition"] = direct_sources[key]
        if targets.setdefault(key, evidence) != evidence:
            raise ValueError("conflicting targets at authenticated macro call site")
    return dict(
        caller=owner["item"]["name"], source=owner["source"], range=first_excerpt["range"],
        identifier=first["name"], observed_targets=[targets[key] for key in sorted(targets)],
    )
