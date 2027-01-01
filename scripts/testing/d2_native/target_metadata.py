"""Fixed package/kind/source plus global target-stem uniqueness, not basename guesses."""

from pathlib import PurePosixPath
import re

from .contract import require, strict_json
from .native_cases import CASES
from .source import feature_policy

COMMAND = ["cargo", "metadata", "--no-deps", "--all-features", "--locked", "--format-version", "1"]


def path(value):
    require(type(value) is str and value, "invalid Cargo metadata path")
    text = value.replace("\\", "/")
    result = PurePosixPath(text)
    require((result.is_absolute() or re.match(r"^[A-Za-z]:/", text)) and
            ".." not in result.parts and str(result) == text, "noncanonical Cargo metadata path")
    return result


def parse(raw, code):
    require(type(code) is int and code == 0, "metadata process failed")
    value = strict_json(raw)
    require(type(value) is dict and type(value.get("version")) is int and value["version"] == 1,
            "Cargo metadata version required")
    root = path(value["workspace_root"])
    packages, members = value["packages"], value["workspace_members"]
    require(type(packages) is list and packages and type(members) is list and
            len(members) == len(set(members)), "invalid Cargo workspace metadata")
    ids = [p["id"] for p in packages]
    require(all(type(i) is str for i in ids) and len(ids) == len(set(ids)), "duplicate metadata package")
    owners = [p for p in packages if p["name"] == "kle-storybook"]
    require(len(owners) == 1 and owners[0]["id"] in members, "unique workspace app package required")
    owner = owners[0]
    require(path(owner["manifest_path"]) == root / "tools/kle-storybook/Cargo.toml", "wrong app manifest")
    feature_policy(dict(features=owner["features"]))
    for case in CASES:
        target(packages, owner, root, case)
    return value


def target(packages, owner, root, case):
    aliases, matches = [], []
    for package in packages:
        require(type(package["targets"]) is list, "invalid Cargo targets")
        for row in package["targets"]:
            require(type(row["name"]) is str, "invalid Cargo target name")
            if row["name"].replace("-", "_") == case["target"]:
                aliases.append((package["id"], row))
            if row["name"] == case.get("cargo_target", case["target"]):
                matches.append((package["id"], row))
    require(len(aliases) == len(matches) == 1 and matches[0][0] == owner["id"] and
            aliases[0] == matches[0], "native target basename collision or Cargo selector alias")
    row = matches[0][1]
    require(row["kind"] == [case["kind"]] and row["test"] is True and
            path(row["src_path"]) == root / "tools/kle-storybook" / case["source"],
            "native target kind/source mismatch")
