from hashlib import sha256
import subprocess
from pathlib import Path

from parity_run_state import digest, source_identity, write_json
from parity_test_log import parse_listing
"""Replay the tracked Storybook KUC regressions; not native or release evidence."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from parity_run_state import digest, exclusive, source_identity, write_json
from parity_test_log import parse_listing


ROOT = Path(__file__).resolve().parents[2]
MANIFEST = "docs/v0-1-0-kuc-upgrade-replays.json"
SCOPES = {
    "host": ("kle-storybook-host", ("--lib",), "lib", "kle_storybook_host"),
    "app": ("kle-storybook", ("--bin", "kle-storybook"), "bin", "kle-storybook"),
    "editor": ("kle-storybook", ("--test", "functional_editor"), "test", "functional_editor"),
}
TEST_ID = re.compile(r"[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*", re.ASCII)


def unique_object(pairs: list[tuple[str, object]]) -> dict:
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate manifest key: {key}")
        result[key] = value
    return result


def parse_manifest(raw: bytes) -> dict[str, list[str]]:
    data = json.loads(raw, object_pairs_hook=unique_object)
    if (not isinstance(data, dict) or data.keys() != {"schema_version", *SCOPES}
            or type(data["schema_version"]) is not int or data["schema_version"] != 2):
        raise ValueError("invalid replay manifest schema")
    for scope in SCOPES:
        ids = data[scope]
        if (not isinstance(ids, list) or not ids
                or any(not isinstance(name, str) or not TEST_ID.fullmatch(name) for name in ids)
                or ids != sorted(set(ids))):
            raise ValueError(f"expected nonempty, sorted, unique exact IDs for {scope}")
    return {scope: data[scope] for scope in SCOPES}


def owned_target(root: Path) -> Path:
    scratch_value = os.environ.get("RUST_VERIFY_SCRATCH_DIR")
    target_value = os.environ.get("CARGO_TARGET_DIR")
    if not scratch_value or not target_value or os.environ.get("CARGO_BUILD_JOBS") != "1":
        raise ValueError("run inside the existing rust-verify wrapper with one build job")
    scratch = Path(scratch_value).resolve(strict=True)
    target = Path(target_value).resolve()
    if not scratch.is_dir() or scratch.is_relative_to(root) or target != scratch / "target":
        raise ValueError("expected the dedicated rust-verify target outside the checkout")
    return target


def fresh_output(root: Path, requested: Path) -> Path:
    base = root / "tmp/acceptance"
    output = requested.resolve()
    if base.resolve() != base or not output.is_relative_to(base) or output == base:
        raise ValueError(f"expected a fresh directory under {base}")
    output.mkdir(parents=True)
    return output


def select_executable(raw: bytes, root: Path, target: Path, scope: str) -> Path:
    package, _, kind, name = SCOPES[scope]
    manifest = str(root / "tools" / package / "Cargo.toml")
    matches = []
    for line in raw.splitlines():
        item = json.loads(line)
        if not isinstance(item, dict):
            raise ValueError("expected Cargo JSON messages")
        if item.get("reason") != "compiler-artifact" or item.get("manifest_path") != manifest:
            continue
        info, profile = item.get("target"), item.get("profile")
        if not isinstance(info, dict) or not isinstance(profile, dict):
            raise ValueError(f"invalid Cargo artifact for {scope}")
        if info.get("kind") == [kind] and info.get("name") == name and profile.get("test") is True:
            matches.append(item.get("executable"))
    if len(matches) != 1 or not isinstance(matches[0], str) or not Path(matches[0]).is_absolute():
        raise ValueError(f"expected one Cargo test executable for {scope}")
    binary = Path(matches[0]).resolve(strict=True)
    if not binary.is_relative_to(target) or not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError(f"test executable is not executable inside the owned target: {scope}")
    return binary


def passed_exact(raw: bytes, name: str, population: int, exit_code: int | None) -> bool:
    if exit_code != 0 or population < 1 or not raw.endswith(b"\n"):
        return False
    lines = [line for line in raw.splitlines() if line]
    test_id = name.encode("ascii")
    if len(lines) < 3 or lines[0] != b"running 1 test":
        return False
    prefix = b"test " + test_id + b" ... "
    if lines[1] == prefix + b"ok":
        end_of_row = 2
    elif lines[1].startswith(prefix):
        # Storybook の直接出力が libtest の結果行を分断することがある。
        diagnostic = lines[1][len(prefix):]
        end_of_row = 2
        if diagnostic:
            if not re.fullmatch(rb"DiagnosticSample \{ .* \}", diagnostic):
                return False
        while end_of_row < len(lines) and re.fullmatch(
                rb"DiagnosticSample \{ .* \}", lines[end_of_row]):
            end_of_row += 1
        if (not diagnostic and end_of_row == 2) or lines[end_of_row:end_of_row + 1] != [b"ok"]:
            return False
        end_of_row += 1
    else:
        return False
    summary = (f"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; "
               f"{population - 1} filtered out; finished in ").encode("ascii")
    if not re.fullmatch(re.escape(summary) + rb"[0-9]+\.[0-9]+s", lines[-1]):
        return False
    body = lines[end_of_row:-1]
    # 収録された診断本文ではなく、libtest の成功索引で実行 ID を照合する。
    index = [b"successes:", b"    " + test_id]
    return body == [b"successes:", *index] or (
        len(body) >= 5
        and body[:2] == [b"successes:", b"---- " + test_id + b" stdout ----"]
        and body[-2:] == index
    )


def capture(cwd: Path, output: Path, lease: int, stem: str, command: list[str]) -> dict:
    stdout, stderr = f"{stem}.stdout", f"{stem}.stderr"
    result = dict(command=command, stdout=stdout, stderr=stderr, exit_code=None)
    with (output / stdout).open("xb") as out, (output / stderr).open("xb") as err:
        try:
            result["exit_code"] = subprocess.run(
                command, cwd=cwd, stdout=out, stderr=err, pass_fds=(lease,), check=False,
            ).returncode
        except OSError as error:
            result["error"] = str(error)
    return result
