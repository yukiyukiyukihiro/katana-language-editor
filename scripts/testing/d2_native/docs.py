"""Original compile-fail fences mapped to actual listed and passed rustdoc IDs."""

from pathlib import Path
import re

from .contract import keys, require, strict_json
from .source import digest, regular

SOURCE = "tools/kle-storybook-host/src/workspace_owner/projection/types.rs"
OWNER = "workspace_owner::projection::types::WorkspaceEffectLog"
ORIGINAL_SOURCE = "de113787ca6049368292f8f6bf3df6d58116be5673084cba5dc310aaf8a4752f"
FINGERPRINTS = ("052deb3c4fc0c74e9889896909b532bdbe1f40d658691aca2996172111d4e13d",
                "1cd0a8f4df1c29b7217e89f3092a49e09f2d22e648d456f02a4d006875baeb92")


def manifest_policy(manifest):
    keys(manifest, ("schema", "source", "owner", "target", "original_source_sha256", "raw_mapping_status", "fences"))
    require(manifest["schema"] == "kle.d2.docs2.v1" and manifest["source"] == SOURCE and
            manifest["owner"] == OWNER and manifest["target"] == "doc:kle_storybook_host" and
            manifest["raw_mapping_status"] == "expected-unobserved" and
            manifest["original_source_sha256"] == ORIGINAL_SOURCE, "invalid docs2 contract")
    require(type(manifest["fences"]) is list and len(manifest["fences"]) == 2, "original docs2 required")


def fence_policy(fence, index):
    keys(fence, ("ordinal", "original_line", "sha256", "source_text"))
    require(type(fence["ordinal"]) is int and fence["ordinal"] == index and
            type(fence["original_line"]) is int and fence["original_line"] == (8, 15)[index - 1], "invalid fence index")
    literal = fence["source_text"]
    require(type(literal) is str and literal.startswith("/// ```compile_fail\n") and literal.endswith("/// ```\n")
            and digest(literal.encode()) == fence["sha256"] == FINGERPRINTS[index - 1], "fence fingerprint drift")
    return literal


def mapping(manifest, raw):
    manifest_policy(manifest)
    text = raw.decode("utf-8", errors="strict")
    result, ends = [], []
    for index, fence in enumerate(manifest["fences"], 1):
        literal = fence_policy(fence, index)
        require(text.count(literal) == 1, "compile_fail fence missing/duplicated/replaced")
        start = text.index(literal)
        ends.append(start + len(literal))
        line = text[:start].count("\n") + 1
        result.append((manifest["target"], f"{SOURCE} - {OWNER} (line {line})"))
    tail = text[max(ends):]
    require(re.match(r"(?:\s*#\[[^\n]+\]\n)*\s*pub struct WorkspaceEffectLog\b", tail), "fence owner changed")
    return set(result)


def load(root):
    path = root / "scripts/testing/d2_native/docs2.json"
    manifest = strict_json(path.read_bytes())
    return mapping(manifest, regular(root, Path(SOURCE)).read_bytes())


def observed(required, listed, passed):
    require(len(required) == 2 and required <= listed and required <= passed,
            "original compile_fail docs2 raw ID mapping missing")


def receipt_rows(required, listed, passed, executed):
    if not executed:
        return dict(executed=False, required_ids=sorted(required), listed_ids=[], passed_ids=[])
    observed(required, listed, passed)
    return dict(executed=True, required_ids=sorted(required), listed_ids=sorted(listed), passed_ids=sorted(passed))
