import json
from pathlib import Path


def cargo_shell_quote(value):
    return "'" + value.replace("'", "'\\''") + "'"


def running_record(description):
    env = "CARGO_PKG_DESCRIPTION=" + cargo_shell_quote(description)
    return ("    Running `" + env + " /toolchain/bin/rustc --crate-name sample "
            "--out-dir /tmp/out --emit metadata -C extra-filename=-abc src/lib.rs`\n").encode()


def descriptions():
    metadata_path = Path(__file__).resolve().parent / "resources/metadata.json"
    packages = json.loads(metadata_path.read_text(encoding="utf-8"))["packages"]
    return [package["description"] for package in packages
            if isinstance(package.get("description"), str)
            and ("\n" in package["description"] or "`" in package["description"])]


METADATA_CASE_IDS = tuple(f"metadata-{index:02d}" for index in range(74))
