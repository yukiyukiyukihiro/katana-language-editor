"""Finite Cargo JSONL and native verbose argv readers; no shell evaluation."""

import re
import shlex
import math

from . import evidence as E


def finite(value):
    work = [value]
    while work:
        item = work.pop()
        if isinstance(item, float) and not math.isfinite(item):
            raise ValueError("nonfinite JSON number")
        if isinstance(item, dict):
            work.extend(item.values())
        elif isinstance(item, list):
            work.extend(item)
    return value


def loads(raw):
    return finite(E.loads(raw))


def strings(value):
    return isinstance(value, list) and all(isinstance(s, str) for s in value)


def shape(record):
    reason = record["reason"]
    if reason in ("compiler-artifact", "build-script-executed") and not isinstance(record.get("package_id"), str):
        raise ValueError("missing Cargo package_id")
    if reason == "compiler-artifact":
        target, profile = record.get("target"), record.get("profile")
        if (not isinstance(target, dict) or not isinstance(profile, dict)
                or type(profile.get("test")) is not bool or type(record.get("fresh")) is not bool
                or not isinstance(target.get("name"), str) or not isinstance(target.get("src_path"), str)
                or not strings(target.get("kind")) or not target["kind"]
                or not strings(target.get("crate_types")) or not target["crate_types"]
                or not strings(record.get("features")) or not strings(record.get("filenames"))
                or not record["filenames"]
                or not (record.get("executable") is None or isinstance(record["executable"], str))):
            raise ValueError("malformed Cargo artifact shape")
        if len(set(record["features"])) != len(record["features"]):
            raise ValueError("duplicate Cargo artifact feature")
    elif reason == "build-script-executed":
        if (not isinstance(record.get("out_dir"), str)
                or any(not strings(record.get(f)) for f in ("linked_libs", "linked_paths", "cfgs"))
                or not isinstance(record.get("env"), list)
                or any(not strings(pair) or len(pair) != 2 for pair in record["env"])):
            raise ValueError("malformed Cargo build-script output")
    elif reason == "compiler-message":
        message = record.get("message")
        if not isinstance(message, dict) or not isinstance(message.get("level"), str):
            raise ValueError("malformed Cargo diagnostic")
        if message["level"] in ("error", "error: internal compiler error"):
            raise ValueError("Cargo compiler error")


def jsonl(raw):
    if not isinstance(raw, bytes) or not raw or not raw.endswith(b"\n"):
        raise ValueError("truncated/empty Cargo JSONL")
    records = []
    for line in raw.decode("utf-8", errors="strict").splitlines():
        record = loads(line)
        if not isinstance(record, dict):
            raise ValueError("Cargo JSONL record is not an object")
        reason = record.get("reason")
        if reason not in {"compiler-artifact", "compiler-message", "build-script-executed", "build-finished"}:
            raise ValueError("unsupported Cargo JSONL reason")
        shape(record)
        records.append(record)
    finished = [r for r in records if r["reason"] == "build-finished"]
    if len(finished) != 1 or records[-1] != finished[0] or finished[0].get("success") is not True:
        raise ValueError("missing/duplicate/nonfinal/unsuccessful build-finished")
    return records


def running(raw):
    if not isinstance(raw, bytes) or not raw or len(raw) > 16 * 1024 * 1024 or b"\x00" in raw:
        raise ValueError("invalid/oversized verbose output")
    raw.decode("utf-8", errors="strict")
    records = []
    cursor = 0
    while cursor < len(raw):
        line_end = raw.find(b"\n", cursor)
        if line_end < 0:
            line_end = len(raw)
        first = cursor
        while first < line_end:
            lead = raw[first]
            width = 1 if lead < 0x80 else 2 if lead < 0xE0 else 3 if lead < 0xF0 else 4
            if first + width > line_end or not raw[first:first + width].decode("utf-8").isspace():
                break
            first += width
        marker = b"Running `"
        if not raw.startswith(marker, first, line_end):
            if raw.startswith(b"Running", first, line_end):
                raise ValueError("unsupported Running marker")
            cursor = line_end + (line_end < len(raw))
            continue
        if len(records) >= 4096:
            raise ValueError("too many Running records")
        start = first + len(marker)
        index = start
        quote = None
        escaped = False
        while index < len(raw):
            char = raw[index]
            if char == 0x00:
                raise ValueError("NUL in Running record")
            if char == 0x0d:
                raise ValueError("CR in Running record")
            if escaped:
                if char == 0x0a:
                    raise ValueError("escaped newline outside Running record")
                if quote is None and char == 0x60:
                    raise ValueError("escaped backtick outside Running quotes")
                escaped = False
            elif quote == 0x27:
                if char == 0x27:
                    quote = None
            elif quote == 0x22:
                if char == 0x5c:
                    escaped = True
                elif char == 0x22:
                    quote = None
            elif char == 0x5c:
                escaped = True
            elif char in (0x27, 0x22):
                quote = char
            elif char == 0x60:
                break
            elif char == 0x0a:
                raise ValueError("newline outside Running quotes")
            index += 1
        if index == len(raw) or quote is not None or escaped:
            raise ValueError("unterminated Running record/quote/escape")
        if index - start > 1024 * 1024:
            raise ValueError("Running record too large")
        tail_end = raw.find(b"\n", index + 1)
        if index + 1 < len(raw) and raw[index + 1] != 0x0a:
            raise ValueError("trailing data after Running command")
        records.append(raw[start:index].decode("utf-8", errors="strict"))
        cursor = tail_end + 1 if tail_end >= 0 else len(raw)

    result = []
    for command in records:
        words = shlex.split(command, posix=True)
        env = {}
        while words and re.match(r"^[A-Za-z_][A-Za-z_0-9]*=", words[0]):
            field, value = words.pop(0).split("=", 1)
            if field in env:
                raise ValueError("duplicate Running env field")
            env[field] = value
        if not words or not words[0].startswith("/") or any("\x00" in word for word in words):
            raise ValueError("Running needs one absolute program")
        if (any(field in env for field in ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "RUSTFLAGS"))
                or env.get("CARGO_ENCODED_RUSTFLAGS", "") != ""):
            raise ValueError("alternate compiler/flags in Running env")
        result.append({"program": words[0], "args": words[1:], "env": env, "raw": command})
    if not result:
        raise ValueError("no verbose Running observations")
    return result


def compiler(invocation):
    args = invocation["args"]
    single = {"--crate-name", "--crate-type", "--out-dir", "--target", "--emit", "--edition",
              "--error-format", "--json", "--cap-lints", "--diagnostic-width"}
    repeat = {"--cfg", "--check-cfg", "--extern", "-L", "-l", "-C", "-A", "-W", "-D", "-F"}
    options, inputs, codegen = {}, [], {}
    index = 0
    while index < len(args):
        token = args[index]
        index += 1
        if token == "--test":
            if token in options:
                raise ValueError("duplicate rustc --test")
            options[token] = True
            continue
        if not token.startswith("-"):
            inputs.append(token)
            continue
        option, equals, value = token.partition("=")
        if option not in single | repeat:
            raise ValueError(f"unsupported rustc option: {option}")
        if not equals:
            if index == len(args):
                raise ValueError("missing rustc option argument")
            value = args[index]
            index += 1
        if not value or value.startswith("--"):
            raise ValueError("invalid rustc option argument")
        if option in single:
            if option in options:
                raise ValueError("duplicate rustc identity option")
            options[option] = value
        else:
            options.setdefault(option, []).append(value)
        if option == "-C":
            field, separator, item = value.partition("=")
            if field in codegen:
                raise ValueError("duplicate rustc codegen field")
            codegen[field] = item if separator else True
    required = {"--crate-name", "--out-dir", "--emit"}
    if "--test" not in options:
        required.add("--crate-type")
    if not required.issubset(options) or len(inputs) != 1 or not inputs[0]:
        raise ValueError("incomplete rustc identity/source")
    suffix = codegen.get("extra-filename")
    if not isinstance(suffix, str) or not re.fullmatch(r"-[a-zA-Z0-9]+", suffix):
        raise ValueError("missing/unsupported extra-filename")
    features = []
    for cfg in options.get("--cfg", []):
        if cfg.startswith("feature"):
            match = re.fullmatch(r'feature="([^"\r\n]+)"', cfg)
            if not match or match[1] in features:
                raise ValueError("invalid/duplicate rustc feature cfg")
            features.append(match[1])
    emits = options["--emit"].split(",")
    if not emits or len(set(emits)) != len(emits) or set(emits) - {"dep-info", "metadata", "link"}:
        raise ValueError("unsupported rustc emit mapping")
    return {**invocation, "options": options, "input": inputs[0], "features": sorted(features),
            "suffix": suffix, "emit": emits}
