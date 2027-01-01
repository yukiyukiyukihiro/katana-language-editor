"""Exact supplemental Python ID union; synthetic units are not native proof."""

from pathlib import Path
import re

from .contract import keys, require, strict_json


def unit_ids():
    manifest = strict_json(Path(__file__).with_name("python-units.json").read_bytes())
    keys(manifest, ("schema", "module", "class", "methods"))
    require(manifest["schema"] == "kle.d2.python-units.v1" and
            manifest["module"] == "test_d2_native_acceptance" and
            manifest["class"] == "NativeContractTests", "invalid Python unit manifest")
    methods = manifest["methods"]
    require(type(methods) is list and methods and len(methods) == len(set(methods)) and
            all(type(name) is str and re.fullmatch(r"test_[a-z_]+", name) for name in methods),
            "invalid Python unit IDs")
    original = {manifest["module"] + "." + manifest["class"] + "." + name for name in methods}
    extra = strict_json(Path(__file__).with_name("extra-python-units.json").read_bytes())
    keys(extra, ("schema", "suites"))
    require(extra["schema"] == "kle.d2.extra-python-units.v1" and type(extra["suites"]) is list,
            "invalid supplemental Python schema")
    additional = extra_ids(extra["suites"])
    require(not original & additional, "Python unit domain collision")
    return with_app_ids(original | additional)


def with_app_ids(legacy):
    value = strict_json(Path(__file__).with_name("app-python-units.json").read_bytes())
    keys(value, ("schema", "suites"))
    require(value["schema"] == "kle.d3.app-python-units.v1", "invalid app unit inventory")
    current = extra_ids(value["suites"])
    require(current and not legacy & current, "empty/colliding app unit inventory")
    return legacy | current


def extra_ids(suites):
    result = []
    for suite in suites:
        keys(suite, ("module", "class", "methods"))
        d08_owner = (suite["module"], suite["class"]) == ("test_d2_native_vtwo_d08", "D08ReplayTests")
        require(d08_owner or (type(suite["module"]) is str and re.fullmatch(r"test_d2_native_vtwo_[a-z_]+", suite["module"])
                and type(suite["class"]) is str and re.fullmatch(r"[A-Z][A-Za-z]+Tests", suite["class"])),
                "invalid supplemental unit owner")
        methods = suite["methods"]
        require(type(methods) is list and methods and all(type(name) is str and
                re.fullmatch(r"test_[a-z_]+", name) for name in methods), "invalid supplemental methods")
        result.extend(suite["module"] + "." + suite["class"] + "." + method for method in methods)
    require(len(result) == len(set(result)), "duplicate supplemental Python ID")
    return set(result)


def unit_passed(raw, exit_code, expected):
    require(type(exit_code) is int and exit_code == 0, "Python unit process failed")
    lines = raw.decode("utf-8", errors="strict").splitlines()
    ids, counts, ok = [], [], 0
    for line in lines:
        item = re.fullmatch(r"(test_[a-z_]+) \(([^()]+)\) \.\.\. ok", line)
        if item:
            identity = item[2]
            # Python 3.13+は括弧内にmethodまで含め、旧版はclassまでを表示する。
            if not identity.endswith("." + item[1]):
                identity += "." + item[1]
            ids.append(identity)
        elif " ... " in line or line.startswith(("FAILED", "OK (", "ERROR:", "FAIL:")):
            raise ValueError("non-success Python unit output")
        count = re.fullmatch(r"Ran (\d+) tests? in [0-9.]+s", line)
        if count:
            counts.append(int(count[1]))
        if line == "OK":
            ok += 1
    require(ids and len(ids) == len(set(ids)) and set(ids) == expected and
            counts == [len(ids)] and ok == 1, "Python unit ID/summary mismatch")
    return set(ids)
